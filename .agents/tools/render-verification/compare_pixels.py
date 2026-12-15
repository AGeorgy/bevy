#!/usr/bin/env python3
"""Compare matched RGBA8 captures, retaining per-frame counts and difference maps."""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import struct
import zlib


def png(path, width, height, rgb):
    def chunk(tag, data):
        return (struct.pack(">I", len(data)) + tag + data +
                struct.pack(">I", zlib.crc32(tag + data)))

    header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    stride = width * 3
    rows = b"".join(b"\0" + rgb[i:i+stride] for i in range(0, len(rgb), stride))
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) +
                     chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


def load(path):
    meta = json.loads((path / "capture.json").read_text())
    width, height = meta["size"]
    frames = meta["frames"]
    raw = (path / "frames.rgba").read_bytes()
    if (min(width, height, frames) < 1 or len(raw) != width * height * 4 * frames
            or hashlib.sha256(raw).hexdigest() != meta["sha256"]):
        raise SystemExit(f"Invalid or modified capture in {path}")
    return meta, raw


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--tolerance", type=int, default=0, help="Maximum allowed RGBA step (0–255)")
    args = parser.parse_args()
    if not 0 <= args.tolerance <= 255:
        parser.error("Tolerance must be in 0–255")
    a, left = load(args.baseline)
    b, right = load(args.candidate)
    for key in ("size", "frames", "scene", "backend"):
        if a[key] != b[key]:
            parser.error(f"Cannot compare different {key} values")
    width, height = a["size"]
    size = 4 * width * height
    args.output.mkdir(parents=True, exist_ok=False)
    failed = 0
    with (args.output / "pixels.csv").open("w", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(["frame", "changed", "over_tolerance", "alpha_loss", "max_step", "worst_x", "worst_y"])
        for frame in range(a["frames"]):
            start = frame * size
            lbuf, rbuf = left[start:start+size], right[start:start+size]
            changed = over = lost = peak = 0
            x = y = ""
            if lbuf != rbuf:
                heat = bytearray(width * height * 3)
                for i in range(0, size, 4):
                    if lbuf[i:i+4] == rbuf[i:i+4]:
                        continue
                    changed += 1
                    step = max(abs(lbuf[i+j] - rbuf[i+j]) for j in range(4))
                    if step > peak:
                        peak, x, y = step, i // 4 % width, i // 4 // width
                    loss = lbuf[i+3] == 255 and rbuf[i+3] == 0
                    lost += loss
                    over += step > args.tolerance
                    color = (0, 255, 255) if loss else (
                        (255, 255-step, 0) if step > args.tolerance else (60, 60, 60))
                    j = i // 4 * 3
                    heat[j:j+3] = bytes(color)
                png(args.output / f"diff-{frame:04}.png", width, height, heat)
            writer.writerow([frame, changed, over, lost, peak, x, y])
            failed += over
    report = dict(baseline=a, candidate=b, tolerance=args.tolerance, over_tolerance=failed)
    (args.output / "comparison.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"{failed} pixels over tolerance across {a['frames']} frames")
    if failed:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
