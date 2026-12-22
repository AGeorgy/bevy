"""Audit preserved Mac reports and print a Markdown index. Never launch a trial."""
import collections
import hashlib
import json
import math
from pathlib import Path
import statistics
import sys

from baseline import PAIRS, SCRIPTS, STOCK, STRESS, output, schedule


def verify(record):
    status = record["outcome"]
    if status != "complete":
        assert record["timing"] is None
        assert status in ("timeout", "profiled", "cancelled", "failed", "unsupported")
        if status == "profiled":
            assert record["profile"]["renderer"]["entries"] == record["requested"]
        return status
    samples = record["samples"]
    assert record["independent"] and not record["diagnostic"] and samples
    assert record["requested"] == record["actual"]
    assert record["phases"] == dict(period_s=10, sample_s=30, stall_s=60, warmup_s=5)
    times = []
    end = 0
    for start, ms in samples:
        assert end - 1e-8 <= start < 30 and 0 < ms < 60000
        end = start + ms / 1000
        times.append(ms)
    stats = record["timing"]
    assert len(times) == stats["frames"]
    assert math.isclose(statistics.median(times), stats["median_ms"])
    assert sorted(times)[math.ceil(len(times)*0.95)-1] == stats["p95_ms"]
    assert sum(x <= 1000/60 for x in times) == stats["in_budget"]
    assert (stats["in_budget"] * 20 >= len(times) * 19) == stats["within_60hz"]
    if record["stable"]:
        assert end >= 29.99
    return f'{stats["median_ms"]:.3f}/{stats["p95_ms"]:.3f}' + ("" if record["stable"] else " ?")


def main(root):
    if not __debug__:
        sys.exit("Enable assertions for the baseline audit")
    identity = json.loads((root / "identity.json").read_text())
    rows = collections.defaultdict(list)
    paths = collections.defaultdict(list)
    outcomes = collections.Counter()
    profiles = []
    hashes = hashlib.sha256()
    for case, size, binary, repeat, diagnostic in schedule(identity["sizes"]):
        variant = "stock" if binary == STOCK else "untuned"
        path = root / f"{size}-{case}-{variant}-{'profile' if diagnostic else repeat}.json"
        key = (case, size, variant)
        label = "deferred"
        if path.exists():
            raw = path.read_bytes()
            hashes.update(path.name.encode() + hashlib.sha256(raw).digest())
            r = json.loads(raw)
            assert r["session"]["source_sha256"] == identity["source_sha256"]
            assert r["binary"].split()[0] == identity["binaries"][str(binary)]
            assert (r["case"], r["variant"], r["repeat"]) == (case, variant, repeat)
            assert r["dimensions"] == list(map(int, size.split("x")))
            assert r["diagnostic"] == diagnostic
            assert "ERROR" not in path.with_suffix(".log").read_text()
            label = verify(r)
            outcomes[diagnostic, r["outcome"]] += 1
            if diagnostic and label == "profiled":
                p = r["profile"]
                s = p["renderer"]
                intervals = (p["advance_ns"], p["layout_window_ns"], s["extract_ns"], s["prepare_ns"],
                             s["upload_ns"], s["encode_ns"], s["band_wait_ns"] + p["completion_wait_ns"])
                profiles.append((case, size, s["candidates"], s["passes"], s["bytes_uploaded"],
                                 *(f"{ns/1e6:.3f}" for ns in intervals)))
            if case in PAIRS and not diagnostic and label not in ("cancelled","failed","unsupported"):
                paths[case, size].append(path)
        if not diagnostic:
            rows[key].append(label)
    print("## Attempt index\n")
    for flag in (False, True):
        total = sum(v for (d, _), v in outcomes.items() if d == flag)
        print(f"{'Profiles' if flag else 'Trials'} recorded {total} of {(33 if flag else 117)*len(identity['sizes'])}.",
              ", ".join(f"{n} {k}" for (d,k),n in outcomes.items() if d == flag) + "\n")
    print(f"Ordered report SHA-256 `{hashes.hexdigest()}`. Each entry contributes its filename and binary SHA-256 digest.\n")
    print("Each repeat shows median/p95 in milliseconds. A question mark flags uncertain stability. The 60 Hz check applies to all three repeats of each script separately.\n")
    print("| Case | Size | Path | Run 1 | Run 2 | Run 3 | Decision |\n|---|---|---|---|---|---|---|")
    for (case, size, variant), values in rows.items():
        note = ""
        if case in SCRIPTS and "deferred" not in values:
            repeats = [json.loads((root / f"{size}-{case}-untuned-{n}.json").read_text()) for n in range(1,4)]
            note = "unverified"
            if all(r["timing"] and r["stable"] for r in repeats):
                note = "pass" if all(r["timing"]["within_60hz"] for r in repeats) else "miss"
        if case in PAIRS and variant != "stock" and len(paths[case,size]) == 6:
            note = output(STRESS, "--compare-v1", *paths[case,size]).replace("\n", ", ")
        print("|", " | ".join([case, size, variant, *values, note]), "|")
    print("\n## Separate profiles\n\nCPU and wait intervals in ms. Wait combines in-scan waits with final completion. Upload is included in preparation.\n")
    print("| Case | Size | Inputs | Passes | Bytes | Advance | Layout | Extract | Prepare | Upload | Encode | Wait |")
    print("|" + "---|" * 12)
    for row in profiles:
        print("|", " | ".join(map(str,row)), "|")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
