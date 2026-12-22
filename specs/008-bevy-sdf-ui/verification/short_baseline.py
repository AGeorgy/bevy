"""One deadline for a reduced run against the frozen Mac control."""
import json
import os
from pathlib import Path
import subprocess
import sys
import time
from baseline import STRESS, digest, overlap, save

CASES = ("diag-sparse", "diag-dense", "1000-spread100-static",
         "1000-dense50-animated", "1000-dense100-animated",
         "10000-spread100-static", "100000-dense50-animated")


def main(root):
    budget = json.loads((root / "budget.json").read_text())
    remaining = min(600, budget["start"] + 600 - time.time())
    deadline = time.monotonic() + remaining
    info = json.loads((root / "identity.json").read_text())
    anchors = overlap()
    for case, profile in [(x, False) for x in CASES] + [("diag-sparse", True)]:
        if time.monotonic() >= deadline:
            break
        name = f"1920x1080-{case}-untuned-{'profile' if profile else 1}"
        path = root / (name + ".json")
        if path.exists():
            continue
        if digest(STRESS) != info["binaries"][str(STRESS)]:
            sys.exit("Control changed")
        meta = dict(source_sha256=info["source_sha256"], stock_revision=info["stock_revision"],
                    started=time.time(), budget=budget, display_hz=None, anchor_fps=60)
        if not case.startswith("diag"):
            count, distribution, motion = case.split("-")
            meta.update(distribution=distribution, motion=motion,
                        opacity=0.5 if distribution == "dense50" else 1,
                        spread_dense=anchors["1920x1080", count])
        env = dict(os.environ, WGPU_BACKEND="metal", RUST_LOG="warn", SDF_SESSION=json.dumps(meta))
        env.pop("SDF_O01", None)
        if profile:
            env["SDF_O01"] = "1"
        cmd = [STRESS, "--bench-v1", case, "--size", "1920x1080", "--repeat", "1", "--report", path]
        print("Starting", name, time.time(), flush=True)
        with path.with_suffix(".log").open("x") as log:
            try:
                code = subprocess.run(cmd, env=env, stdout=log, stderr=log,
                                      timeout=max(0, deadline - time.monotonic())).returncode
            except (subprocess.TimeoutExpired, KeyboardInterrupt):
                code = 130
        if not path.exists():
            save(path, dict(version=1, case=case, variant="untuned", repeat=1, session=meta,
                            diagnostic=profile, dimensions=[1920,1080], exit_code=code,
                            binary=info["binaries"][str(STRESS)], revision=info["revision"],
                            outcome="cancelled" if code == 130 else "failed", timing=None))
        row = json.loads(path.read_text())
        print(name, row["outcome"], row["timing"], time.time(), flush=True)
        if code == 130:
            break
        if code not in (0,124) or "ERROR" in path.with_suffix(".log").read_text():
            sys.exit("Investigate failed workload")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
