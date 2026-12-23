# Rendering evidence

Use an existing scene harness or a small adapter in a development checkout.
The helpers run commands supplied by the caller. They do not build binaries,
check out revisions or publish results. Confirm each binary's source revision,
adapter, backend and configuration independently. Record dirty experiments
separately. Keep evidence and any binaries needed for replay outside
[managed targets](rust-tools.md#managed-targets) and their cache. From the
repository root create a fresh local directory for each comparison.

```sh
tools=.agents/tools/render-verification
mkdir -p "$PWD/.cargo/bevy-evidence"
EVIDENCE=$(mktemp -d "$PWD/.cargo/bevy-evidence/render.XXXXXX")
```

Review paths and data before sharing evidence.

## Compare matched frames

Keep scene, inputs, frame order, dimensions, scale, color space and backend
fixed. Include those settings in the scene identifier or the accompanying
record. The executable must write tightly packed row-major RGBA8 frames
to the file named by `DUMP`. The wrapper sets `REVISION` and `WGPU_BACKEND`.
For example, with two prebuilt capture binaries and their corresponding refs,

```sh
python3 "$tools/capture.py" "$EVIDENCE/reference" --revision "$BASE" --backend metal \
  --scene resize --size 256 256 --frames 4 -- "$BASE_CAPTURE"
python3 "$tools/capture.py" "$EVIDENCE/candidate" --revision "$HEAD_REF" --backend metal \
  --scene resize --size 256 256 --frames 4 -- "$HEAD_CAPTURE"
python3 "$tools/compare_pixels.py" "$EVIDENCE/reference" "$EVIDENCE/candidate" "$EVIDENCE/diff" --tolerance 1
```

Use the agreed per-channel tolerance. The default is exact equality. The
comparator checks metadata, byte counts and hashes. Inspect `pixels.csv` for
counts, worst coordinates and fully opaque to transparent losses. Maps show
unchanged pixels in black, tolerated changes in gray, larger differences in
yellow through red and complete alpha losses in cyan. Any excess returns
a nonzero status. Inspect the raw frames as well. A difference needs an
explanation against the agreed behavior. Compare inherited issues against
the pre-change build before assigning ownership.

## Compare timings

Prebuild both revisions with matched toolchains, profiles, features and
workloads. Keep build time outside the measurement. Run one scene at a time.
The example assumes one executable per full Git SHA.

```sh
python3 "$tools/benchmark.py" "$EVIDENCE/timing" --baseline "$BASE" --candidate "$HEAD_REF" \
  --scene centered --rounds 6 -- "$BIN_DIR/{revision}/bench" centered
python3 "$tools/benchmark.py" "$EVIDENCE/timing" --summarize
```

The runner substitutes the full SHA for `{revision}` and sets `REVISION`.
Write `report.json` under the supplied `RESULT` directory for each invocation.
Use stable top-level settings and one run with positive post-warmup samples.

```json
{
  "adapter": "fixture", "backend": "test", "profile": "debug",
  "clock": "wall time per update including GPU wait", "dimensions": [512, 512],
  "warmup_frames": 120, "nodes": 64,
  "runs": [{"frames_ms": [11.5, 11.6, 11.7], "structure": {"phase_draws": 64}}]
}
```

A and X run the same baseline. B runs the candidate. Every six rounds use
all six orders once, shuffled by seed. Keep `plan.json`, raw reports,
`summary.csv` and `comparison.json`. The comparison reports the median of
the paired B minus mean(A, X) differences for frame medians and p95s in
milliseconds, the range, faster rounds and median absolute A/X gap.
Negative differences favor B. Inspect workload structure and compare the
effect with control noise and consistency across rounds before drawing
conclusions. Report uncertainty when the evidence is inconclusive. A replay
checks the analysis only. It adds no new measurements.
