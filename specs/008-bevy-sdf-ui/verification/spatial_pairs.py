"""Audit a single A4 comparison from the six alternating raw reports."""
import argparse
import json
from pathlib import Path
from statistics import median

from baseline_index import verify


def tile_counts(row):
    """Check each frame including partial tiles and packed 16-bit lanes."""
    data = row["tiles"]
    side = data["side"]
    width, height = row["dimensions"]
    cells = ((width + side - 1) // side) * ((height + side - 1) // side)
    frames = row["timing"]["frames"]
    if (side not in (8, 16, 32, 64) or row["variant"] != f"o04-{side}"
            or data["cells"] != cells or data["frames"] != frames
            or any(len(data[key]) != frames for key in
                   ("entries", "memberships", "mask_bytes", "build_ns"))):
        raise ValueError("Invalid grid dimensions or incomplete samples")
    skipped = 0
    for entries, links, size, ns in zip(data["entries"], data["memberships"],
                                        data["mask_bytes"], data["build_ns"], strict=True):
        if (entries <= 0 or not 0 <= links <= cells * entries or ns < 0
                or size != 16 * (1 + cells * ((entries + 63) // 64))):
            raise ValueError("Invalid tile membership, storage or timing")
        skipped += cells * entries - links
    return skipped


def audit(paths, case, variant, control="untuned"):
    if len(paths) != 6:
        raise ValueError("Three control/variant pairs required")
    rows = []
    for i, path in enumerate(paths):
        row = json.loads(path.read_text())
        name = variant if i % 2 else control
        if (row["case"] != case or row["variant"] != name or row["repeat"] != i // 2 + 1
                or row["dimensions"] != [1920, 1080] or row["version"] != 1
                or row["outcome"] not in ("complete", "timeout") or row["diagnostic"]
                or not row["build"]["debug"] or row["device"]["backend"] != "Metal"
                or row["session"]["control"] != control or row["session"]["schedule"] != 1 or row["session"]["fixture"] != case or not row["session"]["source_sha256"]
                or "ERROR" in path.with_suffix(".log").read_text()):
            raise ValueError(f"Unmatched or incomplete trial {path}")
        if rows and any(row[key] != rows[0][key] for key in
                        ("device", "build", "revision", "binary", "requested", "scene", "phases")):
            raise ValueError(f"Different stimulus or binary {path}")
        if rows and row["session"]["source_sha256"] != rows[0]["session"]["source_sha256"]:
            raise ValueError(f"Different sources {path}")
        if name != "untuned" and row["outcome"] == "complete":
            evidence = row["experiment"]
            if evidence["actual"] != name or evidence["fallback"]:
                raise ValueError(f"Implementation fallback {path}")
            count = evidence["bounded_total"] if name == "o03-bounds" else evidence["rejected_total"]
            if name.startswith("o04-"):
                count = tile_counts(row)
            if (count > 0) != evidence["engaged"]:
                raise ValueError(f"Inconsistent activation {path}")
        verify(row)
        rows.append(row)
    return rows


def decision(rows, metric):
    if any(r["outcome"] == "timeout" for r in rows):
        return None, None, None, "timeout"
    times = [r["timing"][metric] for r in rows]
    control, candidate = median(times[::2]), median(times[1::2])
    noise = max(abs(t - control) for t in times[::2])
    if not all(r["experiment"]["engaged"] for r in rows[1::2]):
        result = "inactive"
    elif noise > 0.05 * control or not all(r["stable"] for r in rows):
        result = "inconclusive"
    elif abs(candidate - control) <= noise:
        result = "tie"
    else:
        result = "faster" if candidate < control else "slower"
    return control, candidate, noise, result


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Enable assertions for raw sample verification")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("case")
    parser.add_argument("variant")
    parser.add_argument("--control", choices=("untuned", "o03-bounds"), default="untuned")
    parser.add_argument("reports", type=Path, nargs=6)
    args = parser.parse_args()
    rows = audit(args.reports, args.case, args.variant, args.control)
    for metric in ("median_ms", "p95_ms"):
        print(metric, *decision(rows, metric))
