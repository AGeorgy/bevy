"""Untimed, paired Metal readbacks. Requires Python 3 and NumPy.

Use a fresh directory per phase. Never substitute final color for coverage.
A successful run records differences. Eligibility also requires manual review.
"""
import argparse
import json
import math
import os
from pathlib import Path
import subprocess
import numpy as np


def expected_mask(w, h, case, frame):
    """Independent Euclidean coverage, evaluated in physical target axes."""
    cell = np.array([w / 13, h / 12])
    d = 0.7 * min(cell)
    size = np.floor([d + 0.5, (d if case in (3, 4) else 0.75 * d) + 0.5])
    radius = d * 0.15 if case in (2, 8, 9, 10) else 0.0
    if case == 3:
        radius = size[0] / 2
    angle = math.tau * (frame % 600) / 600
    wave = math.sin(angle)
    rotation = angle if case == 9 else 0
    c, s = math.cos(rotation), math.sin(rotation)
    scale = 1 + 0.1 * wave if case == 9 else 1
    delta = (4 * wave, 3 * wave) if case == 9 else (0.25 * d * wave if case == 10 else 0, 0)
    mask = np.zeros((h, w), dtype=np.float32)
    band = np.zeros((h, w), dtype=bool)
    for i in range(130):
        center = np.array([((i % 13) * 2 + 1) * w / 26, ((i // 13) * 2 + 1) * h / 24])
        center = np.floor(center - size / 2 + 0.5) + size / 2
        extent = math.ceil(np.linalg.norm(size) * scale / 2 + 2)
        left, top = np.maximum(0, np.floor(center + delta - extent).astype(int))
        right, bottom = np.minimum([w, h], np.ceil(center + delta + extent).astype(int))
        y, x = np.ogrid[top:bottom, left:right]
        u = x + 0.5 - center[0] - delta[0]
        v = y + 0.5 - center[1] - delta[1]
        a = np.abs(c * u + s * v) / scale - size[0] / 2 + radius
        b = np.abs(c * v - s * u) / scale - size[1] / 2 + radius
        distance = np.hypot(a.clip(min=0), b.clip(min=0)) + np.maximum(a, b).clip(max=0) - radius
        coverage = (0.5 - scale * distance).clip(0, 1)
        near = abs(scale * distance) <= 1
        if case == 4:
            near |= abs(distance + 2) <= 1
            coverage -= (0.5 - (distance + 2)).clip(0, 1)
        if case == 10:
            clip = np.floor([0.7*d + 0.5, 0.6*d + 0.5])
            l, t = np.floor(center - clip/2 + 0.5)
            inside = (x >= l) & (x < l + clip[0]) & (y >= t) & (y < t + clip[1])
            near &= inside
            coverage *= inside
        band[top:bottom, left:right] |= near
        dst = mask[top:bottom, left:right]
        dst[:] = coverage + dst * (1 - coverage)
    return mask, band


def compare(folder, size, case, frame, capture):
    w, h = map(int, size.split("x"))
    images = {}
    root = Path(__file__).resolve().parents[3]
    for label, binary in (("stock", "sdf-stock-probe"), ("sdf", "examples/sdf_ui_stress")):
        for mode in ("mask", "paint"):
            path = folder / f"{label}-{size}-{case:02}-{mode}.rgba"
            if capture:
                env = dict(os.environ, WGPU_BACKEND="metal", DUMP=str(path))
                env.pop("SDF_COVERAGE", None)
                if mode == "mask":
                    env["SDF_COVERAGE"] = "1"
                subprocess.run([root / "target/debug" / binary, "--capture-v1", f"match-{case:02}",
                                "--size", size, "--frame", str(frame)], check=True, env=env, cwd=root)
            image = np.fromfile(path, dtype=np.uint8).reshape(h, w, 4)
            if np.any(image[:, :, 3] != 255):
                raise ValueError(f"{path} has non-opaque output over the background")
            if mode == "mask":
                if not np.all(image[:, :, :3] == image[:, :, :1]):
                    raise ValueError(f"{path} is not a white-on-black mask")
                image = image[:, :, 0]
            images[label, mode] = image
    a, b = images["sdf", "mask"], images["stock", "mask"]
    delta = np.abs(a.astype(np.int16) - b)
    expected, band = expected_mask(w, h, case, frame)
    solid = (a == 255) & (b == 255) & (expected == 1)
    if not solid.any():
        raise ValueError("No matching painted interior")
    paint = np.abs(images["sdf", "paint"].astype(np.int16) - images["stock", "paint"]).max(axis=2)
    return dict(case=case, size=size, frame=frame, coverage=int(delta.max()),
                outside_band=int(((delta != 0) & ~band).sum()),
                sdf_outside_band=int(((a != np.rint(255*expected)) & ~band).sum()),
                over_5pct=int((delta > 255 * 0.05).sum()),
                sdf_error=float(np.abs(a - 255*expected).max()),
                stock_error=float(np.abs(b - 255*expected).max()),
                interior=int(paint[solid].max()), rgba=int(paint.max()),
                exterior=int(paint[(a == 0) & (b == 0)].max()))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--capture", action="store_true")
    parser.add_argument("--size", nargs="+", default=["520x480", "1920x1080", "3024x1964"])
    parser.add_argument("--frame", type=int, default=150)
    parser.add_argument("--case", type=int, choices=range(1,11), nargs="+", default=range(1,11))
    args = parser.parse_args()
    folder = args.folder.resolve()
    if args.capture:
        folder.mkdir(parents=True, exist_ok=False)
    for size in args.size:
        for case in args.case:
            print(json.dumps(compare(folder, size, case, args.frame, args.capture)), flush=True)
