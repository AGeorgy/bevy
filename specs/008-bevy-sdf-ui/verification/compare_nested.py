"""Check the 40 nested Metal images using the blend contract, in float64."""
import argparse
from pathlib import Path
import numpy as np


def union(a, b, profile):
    m = np.minimum(a, b)
    if not profile:
        return m, (b < a).astype(float)
    k = 0.87
    r = np.sqrt(0.5)
    d = abs(a - b)
    if profile == 9:
        radius = k / (1 - r)
        x, y = np.maximum(radius - a, 0), np.maximum(radius - b, 0)
        fallback = np.where(a == b, 0.5, (b < a).astype(float))
        return np.maximum(radius, m) - np.hypot(x, y), np.divide(
            y, x + y, out=fallback, where=x + y > 0)
    if profile in (1, 2, 3):
        h = np.maximum(0, 1 - d / ([4, 6, 16 / 3][profile - 1] * k))
        loss = k * [h**2, h**3, h**3 * (4 - h) / 3][profile - 1]
    elif profile == 4:
        loss = k * np.log2(1 + np.exp2(-d/k))
    elif profile == 5:
        loss = (np.hypot(d, 2*k) - d) / 2
    elif profile == 6:
        loss = np.divide(d, np.expm1(d/k), out=np.full_like(d, k), where=d != 0)
    else:
        width = k / (1 - r)
        h = np.maximum(0, 1 - d / width)
        if profile == 7:
            loss = width * (1 + h - np.sqrt(1 + 2*h - h*h)) / 2
        else:
            loss = width * h*h * (13/4 - 4*r + (3/4-r)*h*(h-4))
    weight = loss / (2*k)
    return m - loss, np.where(a <= b, weight, 1-weight)


def combine(a, b, index):
    profile, op = divmod(index, 4)
    if op == 1:
        return -union(-a, -b, profile)[0], np.zeros_like(a)
    if op == 2:
        return -union(a, -b, profile)[0], np.ones_like(a)
    if op == 3:
        a, b = -union(b, -a, profile)[0], -union(a, -b, profile)[0]
    return union(a, b, profile)


def check(folder):
    y, x = np.indices((20, 20), dtype=float) - 9.5
    red = np.hypot(x + 3, y) - 6.37
    blue = np.hypot(x - 3, y) - 6.71
    green = np.hypot(x - 1, y - 2) - 5.19
    inner = [combine(red, blue, i) for i in range(40)]
    errors = peak = 0
    for outer in range(40):
        raw = np.fromfile(folder / f"nested-{outer:02}.rgba", np.uint8).reshape(100, 160, 4)
        if (raw[:, :, 3] != 255).any():
            raise ValueError("Unexpected transparency")
        for i, (distance, blue_weight) in enumerate(inner):
            d, w = combine(green, distance, outer)
            rgb = np.stack([w*(1-blue_weight), 1-w, w*blue_weight], axis=2)
            rgb[d > 0] = 0
            srgb = np.where(rgb <= 0.0031308, rgb*12.92, 1.055*rgb**(1/2.4)-0.055)
            u, v = i % 8 * 20, i // 8 * 20
            error = abs(np.rint(srgb*255) - raw[v:v+20, u:u+20, :3]).max(axis=2)
            peak = max(peak, int(error.max()))
            errors += int((error > 1).sum())
    print(f"640000 samples, peak {peak} sRGB codes, {errors} above one code")
    return int(errors > 0)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    raise SystemExit(check(parser.parse_args().folder))
