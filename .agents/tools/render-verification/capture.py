#!/usr/bin/env python3
"""Run a scene harness that writes consecutive row-major RGBA8 frames to DUMP."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--revision", required=True, help="Git ref of the build")
    parser.add_argument("--size", type=int, nargs=2, required=True, metavar=("WIDTH", "HEIGHT"))
    parser.add_argument("--frames", type=int, default=1)
    parser.add_argument("--backend", required=True)
    parser.add_argument("--scene", required=True, help="Matched workload and input settings")
    if "--" not in sys.argv:
        parser.error("Pass -- followed by the capture command")
    split = sys.argv.index("--")
    args = parser.parse_args(sys.argv[1:split])
    command = sys.argv[split+1:]
    if not command or min(*args.size, args.frames) < 1:
        parser.error("A capture command and positive dimensions and frame count are required")
    sha = subprocess.check_output(["git", "rev-parse", "--verify", "--end-of-options",
                                   args.revision + "^{commit}"], text=True).strip()
    args.output.mkdir(parents=True, exist_ok=False)
    raw = args.output.resolve() / "frames.rgba"
    subprocess.run(command, env=dict(os.environ, DUMP=str(raw), REVISION=sha, WGPU_BACKEND=args.backend), check=True)
    expected = 4 * args.size[0] * args.size[1] * args.frames
    if not raw.is_file() or raw.stat().st_size != expected:
        raise SystemExit(f"Incomplete capture, expected {expected} RGBA bytes")
    report = dict(revision=sha, size=args.size, frames=args.frames, backend=args.backend,
                  scene=args.scene, sha256=hashlib.sha256(raw.read_bytes()).hexdigest())
    (args.output / "capture.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
