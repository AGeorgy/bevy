"""Untimed O13 checks. Compare finite patterns to explicit copies at matched poses."""
import argparse
import math
import os
from pathlib import Path
import platform
import subprocess

from baseline import SHOWCASE, digest, save

FRAMES = (0, 1, 45, 90, 135, 179)


def check_control(data):
    def rgb(x, y):
        index = 4 * (1920 * y + x)
        return data[index:index+3]

    # Sample both grid axes, dots, indicators, dashes and the bounded disk.
    # In the last two samples a larger neighbor wins inside the small cell.
    for x, y in ((180, 170), (210, 130), (930, 130), (180, 510), (930, 510),
                 (1690, 320), (243, 790), (917, 790)):
        if max(rgb(x, y)) < 128:
            raise ValueError(f"Missing foreground at {x},{y}")
    # Missing cells before and after each finite row must stay clear.
    for x, y in ((75, 170), (705, 170), (836, 130), (1306, 130),
                 (75, 510), (705, 510), (836, 510), (1400, 510)):
        if rgb(x, y) != rgb(0, 0):
            raise ValueError(f"Unexpected copy at {x},{y}")
    # Independent nearest signed field, including the first seam and finite ends.
    for x in range(1100, 1720):
        u = (x + 0.5 - 1412) / 8
        d = min(math.hypot(u - i * 10, 0.5 / 8) - r for i, r in enumerate((1, 1, 14)))
        gray = round(255 * min(1, max(0, 0.5 + d / 32)))
        if any(abs(v - gray) > 1 for v in rgb(x, 790)):
            raise ValueError(f"Incorrect distance at {x},790")


def capture(root, mode, frame):
    image = root / f"{mode}-{frame}.rgba"
    log = image.with_suffix(".log")
    cmd = [SHOWCASE, "--capture-v1", "patterns", "--size", "1920x1080",
           "--frame", str(frame), "--variant", mode]
    env = dict(os.environ, WGPU_BACKEND="metal", RUST_LOG="warn",
               SDF_BOUNDED_CAPTURE="1", DUMP=str(image))
    with log.open("x") as stream:
        subprocess.run(cmd, check=True, stdout=stream, stderr=stream, env=env, timeout=90)
    message = log.read_text()
    receipts = [line for line in message.splitlines() if line.startswith("requested=")]
    last = receipts[-1] if receipts else ""
    if ("ERROR" in message or f"requested={mode} actual={mode} " not in last or "fallback=None" not in last
            or "Accounted for 9 entries" not in message
            or (mode == "o13-patterns" and "patterns: Some([2, 1, 1, 1, 3, 0])" not in last)):
        raise ValueError(f"Unexpected pattern execution in {log}")
    data = image.read_bytes()
    if len(data) != 1920 * 1080 * 4:
        raise ValueError(f"Incomplete capture {image}")
    return data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    root = parser.parse_args().directory.resolve()
    if platform.system() != "Darwin" or root.is_relative_to(Path("target").resolve()):
        parser.error("Use a fresh output directory outside target on macOS")
    root.mkdir(parents=True, exist_ok=False)
    binary = digest(SHOWCASE)
    hashes = []
    for frame in FRAMES:
        expected = capture(root, "o06-tiled", frame)
        if frame == 0:
            check_control(expected)
        actual = capture(root, "o13-patterns", frame)
        if expected != actual:
            i = next(i for i, (a, b) in enumerate(zip(expected, actual)) if a != b)
            raise ValueError(f"Frame {frame} differs at {i//4%1920},{i//7680}")
        hashes.append(digest(root / f"o06-tiled-{frame}.rgba"))
        print(frame, "exact", flush=True)
    if len(set(hashes)) != len(FRAMES) or digest(SHOWCASE) != binary:
        raise ValueError("Motion did not advance or executable changed")
    save(root / "images.json", dict(binary_sha256=binary, dimensions=[1920, 1080],
                                    control="o06-tiled", variant="o13-patterns",
                                    matching_sha256=dict(zip(FRAMES, hashes))))


if __name__ == "__main__":
    main()
