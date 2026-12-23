"""One bounded development screen for the O13 placement matrix."""
import time

START = time.monotonic()

import argparse
import json
import math
import os
from pathlib import Path
import platform
import subprocess

from baseline import SHOWCASE, digest, save
from screen import LIMIT, remaining

MODES = ("o06-tiled", "o13-patterns", "o13-compact")
SIZES = {10: (5, 2), 100: (10, 10), 1000: (40, 25), 10000: (125, 80)}
LEVELS = {"half": 0.5, "one": 1., "two": 2., "animated": None}
MATRIX = [f"repeat-{n}-{k}" for n in SIZES for k in LEVELS]
SUBSET = ("repeat-10-one", "repeat-100-one", "repeat-10-animated",
          "repeat-1000-one", "repeat-10000-one", "repeat-10-two")


def covers_cycle(times):
    return (all(any(abs(t - anchor) <= 0.15 for t in times) for anchor in (0., 1.5, 3.))
            and any(0.15 < t < 1.35 for t in times)
            and any(1.65 < t < 2.85 for t in times))


def crossover(axis, differences, noise):
    """Adjacent intervals only for a complete formal series of resolved differences."""
    signs = []
    for _, delta, allowance in zip(axis, differences, noise, strict=True):
        if (delta is None or allowance is None or not math.isfinite(delta)
                or not math.isfinite(allowance) or allowance < 0 or abs(delta) <= allowance):
            return None
        signs.append(delta > 0)
    return [(axis[i-1], axis[i]) for i in range(1, len(axis)) if signs[i-1] != signs[i]]


def receipt(mode, count, storage, fields):
    if mode == MODES[2]:
        packed = storage == [1, 0, 64, 0]
    else:
        packed = mode in MODES[:2] and storage == [0, 0, 0, count]
    return packed and fields == [0, int(mode != MODES[0]), 0, 0, 0, 0]


def scale_at(level, t):
    return LEVELS[level] or 1.25 - 0.75 * math.cos(math.tau * max(0., t) / 3.)


def validate(row, meta, mode, profile):
    case = meta["fixture"]
    _, number, level = case.split("-")
    n = int(number)
    if (row["session"] != meta or row["binary"].split()[0] != meta["binary_sha256"]
            or row["case"] != case or row["variant"] != mode or row["dimensions"] != [1920,1080]
            or row["device"]["backend"] != "Metal" or not row["build"]["debug"]
            or row["protocol"] != "screen-v1" or row["diagnostic"] != profile):
        raise ValueError(f"Unmatched trial {case} {mode}")
    if row["outcome"] == "timeout":
        return "timeout"
    info = row["array"]
    tiles = row["tiles"]
    experiment = row["experiment"]
    frames = 1 if profile else row["timing"]["frames"]
    if (row["outcome"] != ("profiled" if profile else "screened") or not frames
            or experiment["actual"] != mode or not experiment["engaged"] or experiment["fallback"]
            or info["authored"] != n or row["actual"] != 1 or info["fixed_scale"] != LEVELS[level]
            or tiles["side"] != 32 or tiles["cells"] != 2040 or tiles["frames"] != frames
            or info["selectors"] != [mode] * frames or tiles["memberships"] != [2040] * frames
            or tiles["entries"] != [1] * frames or tiles["bands"] != [1] * frames
            or len(tiles["upload_bytes"]) != frames):
        raise ValueError(f"Incomplete or inactive trial {case} {mode}")
    times = [row["profile"]["t"]] if profile else [t for t, _ in row["samples"]]
    if len(times) != frames:
        raise ValueError("Incomplete samples")
    for t, (authored, visible, scale), storage, fields in zip(
            times, info["placements"], info["storage"], row["patterns"], strict=True):
        if (authored != n or visible != n or abs(scale - scale_at(level, t)) > 1e-5
                or not receipt(mode, n, storage, fields)):
            raise ValueError(f"Invalid frame {case} {mode} at {t}")
    if not profile and (frames < 20 or (level == "animated" and not covers_cycle(times))):
        return "inconclusive"
    return row["outcome"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--images", type=Path, required=True)
    parser.add_argument("--cases", nargs="+", choices=MATRIX, default=SUBSET)
    parser.add_argument("--large-controls", action="store_true", help="Explicitly opt in to costly large-array controls")
    parser.add_argument("--spent", type=int, default=0)
    args = parser.parse_args()
    if len(set(args.cases)) != len(args.cases):
        parser.error("Use each cell once")
    root = args.directory.resolve()
    if (platform.system() != "Darwin" or root.is_relative_to(Path("target").resolve())
            or not 0 <= args.spent <= LIMIT):
        parser.error("Use a fresh output directory outside target on macOS and charge previous attempts")
    binary = digest(SHOWCASE)
    images = json.loads((args.images / "images.json").read_text())
    if images["binary_sha256"] != binary:
        parser.error("Run visual checks with this binary first")
    root.mkdir(parents=True, exist_ok=False)
    status = {case: {mode: {"trial": "deferred", "profile": "deferred"} for mode in MODES}
              for case in MATRIX}
    env = dict(os.environ, WGPU_BACKEND="metal", RUST_LOG="warn")
    for key in ("SDF_COVERAGE", "SDF_O01", "SDF_BOUNDED_CAPTURE", "DUMP"):
        env.pop(key, None)
    try:
        for case in args.cases:
            modes = MODES if args.large_controls or int(case.split("-")[1]) <= 100 else MODES[2:]
            visual = images["cases"].get(case)
            if not visual or visual["modes"] != list(modes) or not visual["passed"]:
                continue
            folder = root / case
            folder.mkdir()
            meta = dict(limit_s=LIMIT, spent_s=args.spent, fixture=case, modes=list(modes),
                        binary_sha256=binary, dimensions=[1920,1080])
            env["SDF_SESSION"] = json.dumps(meta)
            reference = None
            for profile in (False, True):
                for mode in modes:
                    label = "profile" if profile else "trial"
                    path = folder / f"{mode}-{label}.json"
                    cmd = [SHOWCASE, "--screen-v1", case, "--report", path, "--variant", mode]
                    with path.with_suffix(".log").open("x") as stream:
                        timeout = remaining(START, args.spent, time.monotonic())
                        if timeout <= 0:
                            return
                        try:
                            result = subprocess.run(cmd, env=dict(env, SDF_O01="1") if profile else env,
                                                    stdout=stream, stderr=stream, timeout=timeout)
                        except subprocess.TimeoutExpired:
                            status[case][mode][label] = "cancelled"
                            return
                    status[case][mode][label] = "failed"
                    row = json.loads(path.read_text())
                    if result.returncode not in (0,124) or "ERROR" in path.with_suffix(".log").read_text():
                        raise RuntimeError(f"Inspect {path}")
                    outcome = validate(row,meta,mode,profile)
                    if outcome != "timeout":
                        layout = [set(row["tiles"][k]) for k in ("unrestricted","list_bytes")]
                        if reference is not None and layout != reference:
                            raise ValueError("Mismatched tile lists")
                        reference = layout
                    status[case][mode][label] = outcome
                    print(case, mode, label, outcome, row["timing"], flush=True)
    finally:
        save(root / "status.json", dict(rows=status, elapsed_s=time.monotonic()-START,
                                        prior_s=args.spent, crossover="inconclusive"))


if __name__ == "__main__":
    main()
