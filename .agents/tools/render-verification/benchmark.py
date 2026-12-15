#!/usr/bin/env python3
"""Run prebuilt harnesses in balanced order or summarize their saved reports."""
import argparse
import csv
import io
import itertools
import json
import math
import os
from pathlib import Path
import random
from statistics import median
import subprocess
import sys


def measurement(path):
    report = json.loads(path.read_text())
    run, = report.pop("runs")
    samples = run["frames_ms"]
    if not samples or not all(math.isfinite(x) and x > 0 for x in samples):
        raise ValueError(f"{path}: expected positive finite frame times")
    for key in ("adapter", "backend", "profile", "dimensions", "warmup_frames", "clock"):
        if report.get(key) in (None, "", []):
            raise ValueError(f"{path}: missing {key}")
    return report, samples, run.get("structure")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--baseline", metavar="REF")
    parser.add_argument("--candidate", metavar="REF")
    parser.add_argument("--scene", help="Matched workload and input settings")
    parser.add_argument("--rounds", default=6, type=int)
    parser.add_argument("--seed", type=int, default=451)
    parser.add_argument("--summarize", action="store_true", help="Recompute from saved reports")
    split = sys.argv.index("--") if "--" in sys.argv else len(sys.argv)
    args = parser.parse_args(sys.argv[1:split])
    command = sys.argv[split+1:]
    out = args.output.resolve()
    plan = out / "plan.json"
    if args.summarize:
        if command:
            parser.error("Do not specify a command when summarizing")
        info = json.loads(plan.read_text())
    else:
        if not (args.baseline and args.candidate and args.scene and command):
            parser.error("Provide both revisions, a scene and a harness command after --")
        if args.rounds <= 0 or args.rounds % 6:
            parser.error("Choose a positive multiple of six rounds")
        refs = {k: subprocess.check_output(
            ["git", "rev-parse", "--verify", "--end-of-options", ref + "^{commit}"],
            text=True).strip() for k, ref in [("A", args.baseline), ("B", args.candidate)]}
        orders = list(itertools.permutations("AXB")) * (args.rounds // 6)
        random.Random(args.seed).shuffle(orders)
        info = dict(revisions=refs, scene=args.scene, seed=args.seed, orders=orders)
        out.mkdir(parents=True, exist_ok=False)
        plan.write_text(json.dumps(info, indent=2) + "\n")
    if not info["orders"] or sorted(map(tuple, info["orders"])) != sorted(
            list(itertools.permutations("AXB")) * (len(info["orders"]) // 6)):
        parser.error("Incomplete or unbalanced run plan")
    expected = None
    pairs = []
    structures = {}
    with io.StringIO(newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(["round", "order", "case", "frames", "median_ms", "p95_ms"])
        for i, order in enumerate(info["orders"], 1):
            values = {}
            for position, case in enumerate(order, 1):
                run = out / f"{i:03}-{case}"
                revision = info["revisions"]["A" if case == "X" else case]
                if not args.summarize:
                    run.mkdir()
                    argv = [arg.replace("{revision}", revision) for arg in command]
                    env = dict(os.environ, RESULT=str(run), REVISION=revision)
                    subprocess.run(argv, env=env, check=True)
                meta, samples, structure = measurement(run / "report.json")
                settings = meta, len(samples)
                if expected is None:
                    expected = settings
                if settings != expected:
                    raise ValueError(f"{run}: mismatched environment, workload or frame count")
                p95 = sorted(samples)[math.ceil(.95 * len(samples)) - 1]
                values[case] = median(samples), p95
                writer.writerow([i, position, case, len(samples), *values[case]])
                if structure != structures.setdefault(revision, structure):
                    raise ValueError(f"{run}: inconsistent structure for the same revision")
            pairs.append(values)
        (out / "summary.csv").write_text(stream.getvalue())
    result = {"structure_changed": structures[info["revisions"]["A"]] != structures[info["revisions"]["B"]]}
    for j, field in enumerate(("median_ms", "p95_ms")):
        deltas = [v["B"][j] - (v["A"][j] + v["X"][j]) / 2 for v in pairs]
        result[field] = dict(paired_change=median(deltas), faster_rounds=sum(x < 0 for x in deltas),
                             rounds=len(pairs), range=[min(deltas), max(deltas)],
                             control_absolute_gap=median(abs(v["A"][j]-v["X"][j]) for v in pairs))
    (out / "comparison.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
