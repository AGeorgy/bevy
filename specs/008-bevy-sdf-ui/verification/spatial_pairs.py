"""Audit a single A4 comparison from the six alternating raw reports."""
import argparse
import json
from pathlib import Path
from statistics import median

from baseline_index import verify


def tile_counts(row):
    """Check each frame including partial tiles and mask or list storage."""
    data = row["tiles"]
    side = data["side"]
    width, height = row["dimensions"]
    cells = ((width + side - 1) // side) * ((height + side - 1) // side)
    frames = row["timing"]["frames"]
    lod = row["variant"].startswith("o11-")
    pan = row["variant"].startswith("o12-")
    patterns = row["variant"] == "o13-patterns"
    compact = patterns or pan or lod or row["variant"] in ("o05-serial", "o05-parallel", "o06-tiled", "o07-empty", "o08-dirty", "o09-layer", "o09-tiles", "o10-membership")
    storage = "list_bytes" if compact else "mask_bytes"
    fields = ["entries", "memberships", storage, "build_ns"]
    if compact:
        fields.extend(("unrestricted", "bands"))
    expected = side == 32 if compact else row["variant"] == f"o04-{side}"
    if (side not in (8, 16, 32, 64) or not expected
            or data["cells"] != cells or data["frames"] != frames
            or any(len(data[key]) != frames for key in fields)):
        raise ValueError("Invalid grid dimensions or incomplete samples")
    skipped = 0
    for i in range(frames):
        entries, links = data["entries"][i], data["memberships"][i]
        words = cells * ((entries + 63) // 64)
        if compact:
            implicit = data["unrestricted"][i]
            bands = data["bands"][i]
            if (not 0 <= implicit <= entries or links < implicit * cells
                    or not 1 <= bands <= (height + side - 1) // side
                    or (row["variant"] == "o05-serial" and bands != 1)):
                raise ValueError("Invalid implicit count or row partition")
            words = (cells + 1 + links - implicit * cells + 3) // 4
        if (entries <= 0 or not 0 <= links <= cells * entries or data["build_ns"][i] < 0
                or data[storage][i] != 16 * (1 + words)):
            raise ValueError("Invalid tile membership, storage or timing")
        skipped += cells * entries - links
    if patterns:
        counts = row["patterns"]
        if len(counts) != frames or any(len(c) != 6 or min(c) < 0 or sum(c) > n
                                       for c, n in zip(counts, data["entries"])):
            raise ValueError("Invalid O13 pattern counts")
        active = (frames > 0 and row["experiment"]["actual"] == row["variant"]
                  and not row["experiment"]["fallback"] and all(sum(c[:5]) > 0 for c in counts))
        if active != row["experiment"]["engaged"]:
            raise ValueError("Inconsistent O13 pattern activation")
        return sum(sum(c[:5]) for c in counts) if active else 0
    if pan:
        counts = row["pan_zoom"]["pixels"]
        if len(counts) != frames:
            raise ValueError("Missing O12 frames")
        for saved, fresh, shifted, temporary, settled, world in counts:
            if (saved + fresh != width * height or min(saved, fresh, shifted, temporary, settled, world) < 0
                    or shifted + temporary > saved or settled > fresh or world > saved):
                raise ValueError("Inconsistent O12 pixel accounting")
        used = [sum(column) for column in zip(*counts)]
        active = (used[2] > 0
                  and (row["variant"] == "o12-shift" or (used[3] > 0 and used[4] > 0))
                  and (row["variant"] != "o12-world" or used[5] > 0))
        if active != row["experiment"]["engaged"]:
            raise ValueError("Inconsistent O12 activation")
        return used[0] if active else 0
    if lod or row["variant"] in ("o07-empty", "o08-dirty", "o09-layer", "o09-tiles", "o10-membership"):
        stats = row["early_exit"]
        empty, pixels = stats["empty_cells"], stats["eligible_pixels"]
        if (len(empty) != frames or len(pixels) != frames
                or stats["avoided_fragment_launches"] != 0
                or stats["additional_field_evaluations_saved_vs_o06"] != 0):
            raise ValueError("Invalid fullscreen early-exit accounting")
        for count, area, links, entries in zip(empty, pixels, data["memberships"], data["entries"], strict=True):
            if (not 0 <= count <= cells or not count <= area <= width * height
                    or area > count * side * side or not cells-count <= links <= (cells-count)*entries):
                raise ValueError("Invalid empty tile count or area")
        if row["case"] == "lod-10000":
            if row["actual"] != 10000 or len(data["upload_bytes"]) != frames:
                raise ValueError("Incomplete 10k run")
            if lod and (len(row["detail_counts"]) != frames or any(sum(v) != 10000 for v in row["detail_counts"])):
                raise ValueError("Incorrect LOD totals")
            if row["variant"] == "o11-extended" and len(row["reductions"]) != frames:
                raise ValueError("Incomplete reduction counts")
            return skipped
        if row["variant"] != "o07-empty":
            updates = row["incremental"]
            dirty = updates["dirty_tiles"]
            changed = updates["changed_instructions"]
            if (len(dirty) != frames or len(changed) != frames or min(changed) < 0
                    or not all(0 <= n <= cells for n in dirty)):
                raise ValueError("Invalid change tracking counts")
            if row["variant"] == "o10-membership":
                edits = row["membership_edits"]
                kinds = row["change_kinds"]
                if len(edits) != frames or min(edits) < 0 or len(kinds) != frames or any(len(k) != 5 for k in kinds):
                    raise ValueError("Invalid membership diagnostics")
                if row["case"] == "recolor" and (any(edits) or not any(k[2] for k in kinds)):
                    raise ValueError("Recolor changed membership or never changed paint")
            reused = sum(cells - n for n in dirty)
            if row["variant"].startswith(("o09-", "o10-", "o11-")):
                cache = row["cache"]
                if cache["layer_bytes"] != width * height * 16:
                    raise ValueError("Invalid cache area")
                for i, (miss, invalid, saved) in enumerate(zip(
                        cache["misses"], cache["invalidated"], cache["saved_pixels"], strict=True)):
                    if (not 0 <= invalid <= miss <= cells or invalid > dirty[i]
                            or not 0 <= saved <= width * height
                            or (miss == cells) != (saved == 0)
                            or (miss == 0) != (saved == width * height)
                            or (row["variant"] == "o09-layer" and miss not in (0, cells))):
                        raise ValueError("Invalid cache refresh")
                if len(cache["misses"]) != frames:
                    raise ValueError("Missing cache samples")
                reused = sum(cache["saved_pixels"])
            if lod:
                levels = row["detail_counts"]
                if len(levels) != frames or any(len(v) != 5 or min(v) < 0 or sum(v) != row["actual"]
                                                or v[3] % 2 for v in levels):
                    raise ValueError("Invalid projected detail counts")
                reused = sum(sum(v[1:]) for v in levels)
            if bool(reused) != row["experiment"]["engaged"]:
                raise ValueError("Inconsistent incremental activation")
            return reused
        if bool(sum(pixels)) != row["experiment"]["engaged"]:
            raise ValueError("Inconsistent empty tile activation")
        return sum(pixels)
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
            if name.startswith(("o04-", "o05-", "o06-", "o07-", "o08-", "o09-", "o10-", "o11-")):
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
    parser.add_argument("--control", choices=("untuned", "o03-bounds", "o04-32", "o05-serial", "o06-tiled", "o07-empty", "o08-dirty", "o09-tiles", "o10-membership"), default="untuned")
    parser.add_argument("reports", type=Path, nargs=6)
    args = parser.parse_args()
    rows = audit(args.reports, args.case, args.variant, args.control)
    for metric in ("median_ms", "p95_ms"):
        print(metric, *decision(rows, metric))
