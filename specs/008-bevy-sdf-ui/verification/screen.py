"""One bounded development comparison. No acceptance or speedup claims."""
import time

START = time.monotonic()

import argparse
import json
import os
from pathlib import Path
import platform
import subprocess

from baseline import SHOWCASE, STRESS, SCRIPTS, digest, save
from spatial_pairs import tile_counts

LIMIT = 180


def remaining(start, prior, now):
    return max(0, LIMIT - prior - (now - start))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--case", default="scroll")
    parser.add_argument("--control", default="o03-bounds")
    parser.add_argument("--variants", nargs="+", default=[f"o04-{n}" for n in (8, 16, 32, 64)])
    parser.add_argument("--spent", type=int, default=0, help="Seconds already used on this step")
    args = parser.parse_args()
    modes = [args.control, *args.variants]
    if len(set(modes)) != len(modes) or any(not v.replace("-", "").isalnum() for v in modes):
        parser.error("Provide distinct control and variant names")
    if not 0 <= args.spent <= LIMIT:
        parser.error("Invalid previously spent time")
    root = args.directory.resolve()
    if platform.system() != "Darwin" or root.is_relative_to(Path("target").resolve()):
        parser.error("Use a fresh output directory outside target on macOS")
    root.mkdir(parents=True, exist_ok=False)
    fixed = args.case in ("cards-half", "cards-full")
    if fixed and modes != ["fx-full", "fx-geometry", "fx-effects", "fx-both"]:
        parser.error("Use fx-full followed by fx-geometry, fx-effects and fx-both")
    if args.case == "pan-zoom" and modes != ["o06-tiled", "o12-shift", "o12-resample", "o12-world"]:
        parser.error("Use o06-tiled followed by o12-shift, o12-resample and o12-world")
    if args.case == "patterns" and modes != ["o06-tiled", "o13-patterns"]:
        parser.error("Use o06-tiled followed by o13-patterns")
    binary = SHOWCASE if fixed or args.case in SCRIPTS or args.case in ("reuse", "recolor", "lod", "lod-10000", "pan-zoom", "patterns") else STRESS
    meta = dict(limit_s=LIMIT, spent_s=args.spent, fixture=args.case, modes=modes,
                control=args.control, binary_sha256=digest(binary), dimensions=[1920, 1080])
    save(root / "session.json", meta)
    env = dict(os.environ, WGPU_BACKEND="metal", RUST_LOG="warn", SDF_SESSION=json.dumps(meta))
    for flag in ("SDF_COVERAGE", "SDF_O01", "SDF_BOUNDED_CAPTURE", "DUMP"):
        env.pop(flag, None)
    attempts = [(mode, False) for mode in modes]
    if fixed:
        attempts.extend((mode, True) for mode in modes)
    for mode, profile in attempts:
        if profile:
            env["SDF_O01"] = "1"
        suffix = "-profile" if profile else ""
        path = root / f"{mode}{suffix}.json"
        if remaining(START, args.spent, time.monotonic()) <= 0:
            print(mode, "deferred")
            continue
        cmd = [binary, "--screen-v1", args.case, "--report", path, "--variant", mode]
        with path.with_suffix(".log").open("x") as log:
            try:
                result = subprocess.run(cmd, env=env, stdout=log, stderr=log,
                                        timeout=remaining(START, args.spent, time.monotonic()))
            except subprocess.TimeoutExpired:
                print(mode, "cancelled at step deadline")
                save(root / "cancelled.json", dict(mode=mode, timing=None))
                break
        row = json.loads(path.read_text())
        if (result.returncode not in (0, 124) or row["protocol"] != "screen-v1"
                or row["dimensions"] != meta["dimensions"] or row["case"] != args.case
                or row["variant"] != mode or row["session"] != meta
                or row["binary"].split()[0] != meta["binary_sha256"]
                or "ERROR" in path.with_suffix(".log").read_text()):
            raise RuntimeError(f"Check {path}")
        if row["outcome"] == "screened" and mode.startswith(("o04-", "o05-", "o06-", "o07-", "o08-", "o09-", "o10-", "o11-", "o12-", "o13-")):
            if not row["experiment"]["fallback"]:
                tile_counts(row)
        if args.case == "patterns" and row["outcome"] == "screened":
            if (row["actual"] != 9 or not row["experiment"]["engaged"] or row["experiment"]["fallback"]
                    or (mode == "o13-patterns" and any(v != [2, 1, 1, 1, 3, 0] for v in row["patterns"]))):
                print(mode, "inconclusive pattern coverage")
        if args.case == "pan-zoom" and row["outcome"] == "screened":
            steps = {int(t * 5) for t, _ in row["samples"]}
            if (steps != set(range(15)) or not row["experiment"]["engaged"]
                    or row["experiment"]["fallback"] or row["actual"] != 24):
                print(mode, "inconclusive", "sampled poses", sorted(steps))
        print(mode, row["outcome"], row["timing"], row.get("experiment"), flush=True)
    save(root / "elapsed.json", dict(prior_s=args.spent, elapsed_s=time.monotonic()-START))


if __name__ == "__main__":
    main()
