"""Serial, resumable macOS debug controls. Run from the repository root."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
DEBUG = Path("target/debug")
STOCK = DEBUG / "sdf-stock-probe"
STRESS = DEBUG / "examples/sdf_ui_stress"
SHOWCASE = DEBUG / "examples/sdf_ui_showcase"
SCRIPTS = ("scroll", "zoom", "radius", "smooth")
SUPPLEMENTS = ("diag-sparse", "diag-dense", "diag-panels", "diag-lines", "diag-zoom")
PAIRS = tuple(f"match-{n:02}" for n in range(1, 7))
PRIMARY = tuple(f"{n}-{kind}-{motion}" for n in (1000, 10000, 100000)
                for kind in ("spread100", "dense100", "dense50")
                for motion in ("static", "animated"))
STOCK_REV = "addd6a4822e8ef2cb462c224a9007d3fd555cf95"


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def output(*args):
    return subprocess.check_output(args, text=True).strip()


def save(path, data):
    with path.open("x") as stream:
        json.dump(data, stream, indent=2)
        stream.write("\n")


def identity():
    files = [Path(p) for p in output("git", "ls-files", "-mo", "--exclude-standard").splitlines()
             if p.endswith((".rs", ".wesl", "Cargo.toml"))]
    files += [HERE / name / "Cargo.lock" for name in ("features", "stock")]
    files += [Path("Cargo.lock"), Path(__file__).resolve(), HERE.parent / "evidence/scene-manifest.md"]
    sources = {str(p): digest(p) for p in files}
    revision = output("git", "rev-parse", "HEAD")
    fingerprint = hashlib.sha256((revision + json.dumps(sources, sort_keys=True)).encode()).hexdigest()
    return dict(revision=revision, stock_revision=STOCK_REV, changes=sources,
                source_sha256=fingerprint, binaries={str(p): digest(p) for p in (SHOWCASE, STRESS, STOCK)})


def overlap():
    rows = {}
    manifest = (HERE.parent / "evidence/scene-manifest.md").read_text()
    for line in manifest.splitlines():
        if re.match(r"^\| \d+ × \d+ \| \d+ \| \d+ \|", line):
            size, count, phase, spread, dense = (v.strip() for v in line.strip("|").split("|"))
            rows.setdefault((size.replace(" × ", "x"), count), {})[phase] = [spread, dense]
    return rows


def schedule(sizes):
    for case in SCRIPTS + PAIRS + PRIMARY + SUPPLEMENTS:
        for size in sizes:
            binary = SHOWCASE if case in SCRIPTS else STRESS
            pair = case in PAIRS
            # One independent stage capture for each untuned scene.
            yield case, size, binary, 1, True
            for repeat in range(1, 4):
                if pair:
                    yield case, size, STOCK, repeat, False
                yield case, size, binary, repeat, False


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    out = args.directory.resolve()
    if platform.system() != "Darwin" or out.is_relative_to(Path("target").resolve()):
        sys.exit("Use macOS and an evidence directory outside target")
    out.mkdir(parents=True, exist_ok=True)
    displays = output("system_profiler", "SPDisplaysDataType")
    main_display = displays.split("Main Display: Yes")[0]
    native = re.findall(r"Resolution: (\d+) x (\d+)", main_display)
    if "Main Display: Yes" not in displays or not native:
        sys.exit("Missing main display dimensions")
    sizes = list(dict.fromkeys(["1920x1080", "x".join(native[-1])]))
    info = identity()
    info["sizes"] = sizes
    manifest = out / "identity.json"
    if manifest.exists():
        if json.loads(manifest.read_text()) != info:
            sys.exit("New source, binary or display. Use a fresh directory")
    else:
        save(manifest, info)
    anchors = overlap()
    env = dict(os.environ, WGPU_BACKEND="metal", RUST_LOG="warn")
    for flag in ("SDF_COVERAGE", "SDF_O01", "SDF_BOUNDED_CAPTURE", "DUMP"):
        env.pop(flag, None)
    pairs = {}
    for case, size, binary, repeat, profile in schedule(sizes):
        variant = "stock" if binary == STOCK else "untuned"
        name = f"{size}-{case}-{variant}-{'profile' if profile else repeat}"
        path = out / (name + ".json")
        if not path.exists():
            if digest(binary) != info["binaries"][str(binary)]:
                sys.exit("Binary changed during session")
            meta = dict(source_sha256=info["source_sha256"], stock_revision=STOCK_REV,
                        started=datetime.datetime.now().astimezone().isoformat(),
                        display_hz=None, scene_manifest="scene-manifest.md", anchor_fps=60)
            if case in PRIMARY:
                count, distribution, motion = case.split("-")
                phases = anchors[size, count]
                if len(phases) != 4:
                    sys.exit("Missing overlap evidence")
                meta.update(distribution=distribution, motion=motion,
                            opacity=0.5 if distribution == "dense50" else 1,
                            spread_dense=phases if motion == "animated" else {"0": phases["0"]})
            options = dict(env, SDF_SESSION=json.dumps(meta))
            if profile:
                options["SDF_O01"] = "1"
            print("Starting", name, flush=True)
            cmd = [binary, "--bench-v1", case, "--size", size, "--repeat", str(repeat), "--report", path]
            with (out / (name + ".log")).open("x") as log:
                try:
                    code = subprocess.run(cmd, env=options, stdout=log, stderr=log).returncode
                except KeyboardInterrupt:
                    code = 130
                if not path.exists():
                    save(path, dict(version=1, case=case, variant=variant, repeat=repeat, session=meta,
                                    dimensions=list(map(int, size.split("x"))), exit_code=code,
                                    binary=info["binaries"][str(binary)], revision=info["revision"],
                                    outcome="cancelled" if code in (-2, 130) else "failed", timing=None))
            if code not in (0, 124) or "ERROR" in log_path_text(out, name):
                sys.exit(f"Review {name} before continuing")
        row = json.loads(path.read_text())
        if (row["case"] != case or row["variant"] != variant or row["repeat"] != repeat
                or row["dimensions"] != list(map(int, size.split("x")))
                or row["session"]["source_sha256"] != info["source_sha256"]
                or row["binary"].split()[0] != info["binaries"][str(binary)]
                or row["diagnostic"] != profile or "ERROR" in log_path_text(out, name)
                or row["outcome"] not in ("timeout", "profiled" if profile else "complete")):
            sys.exit(f"Invalid or failed attempt {name}")
        print(name, row["outcome"], row["timing"], flush=True)
        if case in PAIRS and not profile:
            group = pairs.setdefault((case, size), [])
            group.append(path)
            if len(group) == 6:
                print(case, size, output(STRESS, "--compare-v1", *group), flush=True)


def log_path_text(out, name):
    return (out / (name + ".log")).read_text(errors="replace")


if __name__ == "__main__":
    main()
