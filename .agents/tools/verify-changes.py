#!/usr/bin/env python3
"""Run focused Rust checks in the current checkout, using Cargo's actual target names."""
import argparse
import json
import os
import shutil
from pathlib import Path
import re
import shlex
import subprocess
import sys

from checks import changed, git, internal, paths, revision, root


def affected(files, packages):
    """Use the nearest package and prefer an exact registered target over directory guesses."""
    owners = {Path(p["manifest_path"]).parent.relative_to(Path.cwd()): p for p in packages}
    selected = set()
    for path in sorted(files):
        if internal(path) or not path.endswith((".rs", ".wesl", ".wgsl", "Cargo.toml")):
            continue
        file = Path(path)
        directory = next((p for p in file.parents if p in owners), None)
        if directory is None:
            raise ValueError(f"No Cargo package for {path}")
        package = owners[directory]
        targets = package["targets"]
        exact = [t for t in targets if Path(t["src_path"]) == file.absolute()]
        relative = file.relative_to(directory)
        if exact and exact[0]["kind"][0] != "custom-build":
            matches = exact
        elif relative.parts[0] in ("examples", "tests", "benches"):
            # Support modules beside a directory's main.rs and tests/foo/*.rs.
            matches = [t for t in targets if t["kind"][0] in ("example", "test", "bench")
                       and (Path(t["src_path"]).with_suffix("") in file.absolute().parents
                            or (Path(t["src_path"]).name == "main.rs"
                                and Path(t["src_path"]).parent in file.absolute().parents))]
        elif relative.parts[0] == "src" or file.name in ("build.rs", "Cargo.toml"):
            matches = [t for t in targets if t["kind"][0] in ("lib", "proc-macro", "bin")]
        else:
            matches = []
        if not matches:
            raise ValueError(f"Unmapped change {path}. Select the affected entry points explicitly.")
        for t in matches:
            kind = t["kind"][0]
            if kind == "proc-macro":
                kind = "lib"
            if kind not in ("lib", "test", "example", "bin", "bench"):
                raise ValueError(f"Check {path} manually ({kind})")
            selected.add((package["name"], kind, t["name"], tuple(t.get("required-features", []))))
    return sorted(selected)


def run(cmd, dry=False):
    print("+", shlex.join(cmd), flush=True)
    if dry:
        return ""
    result = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if result.returncode:
        print(result.stdout)
        raise subprocess.CalledProcessError(result.returncode, cmd)
    for line in result.stdout.splitlines():
        if line.startswith(("test result:", "mbx[", "warning:")):
            print(line)
    return result.stdout


def results(log):
    passed = set(re.findall(r"^test (\S+) \.\.\. ok\s*$", log, re.M))
    ignored = re.findall(r"^test (\S+) \.\.\. ignored", log, re.M)
    return passed, ignored


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("files", nargs="*", help="Explicit paths instead of automatic discovery")
    parser.add_argument("--base", help="Defaults to speckit on feature branches and main elsewhere")
    parser.add_argument("--features", default="")
    parser.add_argument("--no-default-features", action="store_true")
    parser.add_argument("--filter", default="", help="libtest substring for every selected target")
    parser.add_argument("--expect", action="append", default=[], help="Required exact libtest name")
    parser.add_argument("--gpu-test", action="append", default=[], help="Run ignored tests in this integration target")
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--locked", action="store_true")
    args = parser.parse_args()
    root()
    if args.files:
        files = {str(Path(f).resolve().relative_to(Path.cwd())) for f in args.files}
    else:
        branch = git("branch", "--show-current").strip()
        base = args.base or ("speckit" if branch.startswith("feature/") else "main")
        start = git("merge-base", revision(base), "HEAD").strip()
        print(f"Comparing {base} ({start}) to working tree")
        files = changed(start) | paths("ls-files", "-z", "--others", "--exclude-standard")
    shim = Path.home() / ".local/share/bevy-tools/shims/cargo"
    if shim.is_file():
        os.environ["PATH"] = str(shim.parent) + os.pathsep + os.environ["PATH"]
        cargo = ["cargo"]
    elif shutil.which("mbx"):
        os.environ["MBX_TARGET_VIEWS"] = "0"
        cargo = ["mbx"]
    else:
        print("warning: mbx unavailable, using uncached Cargo", file=sys.stderr)
        cargo = ["cargo"]
    cargo += [flag for flag in ("--locked", "--offline")
                         if getattr(args, flag[2:])]
    metadata = json.loads(subprocess.check_output(cargo + ["metadata", "--no-deps", "--format-version", "1"]))
    targets = affected(files, metadata["packages"])
    missing = set(args.gpu_test) - {n for _, k, n, _ in targets if k == "test"}
    if missing:
        raise ValueError(f"Unselected GPU targets: {sorted(missing)}")
    if not targets:
        raise ValueError("No Rust or shader targets selected. No tests verified.")
    for path in sorted(files):
        if path.endswith(".rs") and not internal(path) and Path(path).is_file():
            run(["rustfmt", "--edition", "2024", "--config", "skip_children=true", "--check", path], args.dry_run)
    passed = set()
    for package, kind, name, features in targets:
        flags = ["-p", package, "--" + kind]
        if kind != "lib":
            flags.append(name)
        if args.no_default_features:
            flags.append("--no-default-features")
        if features or args.features:
            flags += ["--features", ",".join(filter(None, [*features, args.features]))]
        lint = flags + (["--tests"] if kind == "lib" else [])
        run(cargo + ["clippy", "--no-deps", *lint, "--", "-D", "warnings"], args.dry_run)
        test = cargo + ["test", *flags]
        if args.filter:
            test.append(args.filter)
        gpu = kind == "test" and name in args.gpu_test
        for ignored_only in ([False, True] if gpu else [False]):
            command = test + ["--", "--format", "pretty"]
            if ignored_only:
                command += ["--ignored", "--test-threads=1"]
            log = run(command, args.dry_run)
            if args.dry_run:
                continue
            ok, ignored = results(log)
            if ignored:
                print("Ignored in ordinary run:", ", ".join(ignored))
            if not ok and not (ignored and gpu and not ignored_only):
                raise ValueError(f"{package}/{name}: zero tests passed. Check filters, features and ignored tests.")
            passed.update(ok)
    if args.dry_run:
        print("Plan only. No tests executed.")
        return
    if missing := set(args.expect) - passed:
        raise ValueError(f"Expected tests did not pass: {sorted(missing)}")
    print(f"PASS — {len(passed)} distinct test names passed.")


if __name__ == "__main__":
    try:
        main()
    except (subprocess.CalledProcessError, ValueError, OSError) as exc:
        sys.exit(f"Verification incomplete: {exc}")
