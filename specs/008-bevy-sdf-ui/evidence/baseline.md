# Untuned Metal controls · T090 and T091

**Reduced gate B passed for optimization work only.** The exhaustive process and its active worker were stopped. Both disappeared from the process list before the short run. The later full [schedule](../verification/baseline.py) has 234 timed attempts and 66 separate O01 captures. Never count the profile, a startup smoke probe or a missing repeat as a timing.

## Identity and reproduction

[Run instructions](../quickstart.md#serial-mac-control-run) · [Gate C](correctness.md) · [Stock eligibility](stock.md) · [Overlap evidence](scene-manifest.md)

- MacBookPro18,3, Apple M1 Pro, macOS 27.3 (26C62), Metal, native arm64 debug via docs/agents/sdf-forge. One offscreen RGBA8 unorm texture, 1 physical pixel per unit, MSAA off and edge AA on. No window, refresh synchronization, presentation or readback. The main panel reports 3024 × 1964. The system display report gave no current refresh rate.
- Candidate source starts at **docs(sdf-ui): record macOS debug correctness gate approval** (`770f45f8fad28ed7ef8595a7bf8ad5cfc4e80136`) plus the local measurement changes. Stock uses the unchanged upstream export `addd6a4822e8ef2cb462c224a9007d3fd555cf95` with the external measurement adapter. The local `control` directory preserves both binaries, the showcase and an archive of changed source files with the dependency locks.
- Evidence directory on this Mac is `/private/tmp/sdf-baseline.OStCsA`. Keep the raw JSON and logs in `runs`, with SHA-256 identities in `runs/identity.json`. These local files can be reclaimed by macOS. Historical gate C hashes identify the archived controls, not the rebuilt binaries.
- Showcase SHA-256 `25e6db5fdefc1ee1c05875159450022d2278d2ce4f79e931e3fe4e6f4439051c`. Stress `9a6efabd2aabceca4e63e03fb21409fc60152b584d96c05561819cb2ec6a75f9`. Stock `941ed327015d3e1e8757cff08aeb8780d0496eb034ed53222d63ad82ccf24bbf`.

## Measurement boundaries

Each fresh process waits for the selected renderer’s pipelines and entries. It runs five seconds of warm-up and samples for 30 seconds from a fresh origin. Samples contain monotonic start seconds and elapsed milliseconds from scene update through completion of all GPU work. A frame started in the interval counts in full. An independent watchdog stops the process at 60 seconds without a complete frame. A timeout carries no timing claim. Failures require investigation. Startup, file writes, stage diagnostics, compilation and image checks are outside the timed interval.

Stress and diagnostic scenes with more than 300 million entry-pixel pairs use consecutive full-width row bands (minimum one row) with a wait between submissions to bound outstanding work. Each band executes all groups in order. The extra submits and waits count toward frame time. There is no spatial candidate filtering. The same path is selectable for replay via `SDF_BOUNDED_CAPTURE=1`. The unshared trial target is required. The showcase and matched fixtures retain the ordinary draw. Runtime entry counts use the SDF receipt, or distinct authored stock items in ready render phases. Stress containment uses the [continuous bound](scene-manifest.md#coverage-proof) and per-pose checks before occlusion.

O01 measures one separate ready frame per scene and size. Times in nanoseconds include input updates, the layout schedule window, extraction, preparation including uploads, command encoding, waits inside the scan and the final wait. These intervals overlap and must not be summed. CPU waits include synchronization and are not GPU timestamps. The direct scan covers the whole target. Its per-pixel input list is constant, so average and peak input candidates equal the recorded input count on a flat scan. Operand count differs from top-level entries for groups. Payload bytes cover storage writes only. Dirty regions, device traffic, executed distance evaluations and separate GPU evaluation and blending times are unavailable. The shader fuses evaluation and blending. This path has no binning.

Match 07 (conic center), 08 (shadow kernel), 09 and 10 (raster edges) are incomparable at both sizes. All other comparisons alternate stock then untuned three times. Report stock variation independently for median and p95. A thermal warning, missing data or unstable schedule prevents a reliable comparison. Other devices remain unverified.

## Reduced scope

The original 600-second budget starts at Unix time 1797971366 and ends at 1797971966. It includes setup and all stalls. The [short runner](../verification/short_baseline.py) uses the same fixed deadline, including after a retry. The native match-03 stock repeat 3 was interrupted and is marked cancelled. The subsequent SDF repeat is deferred. Prior complete trials remain recorded. The index lists all eligible cases against the later full schedule, with separate cancellations and deferrals. The sparse and dense diagnostics use one repeat each, alongside the three existing 1080p scroll controls. A single repeat cannot justify a speedup or a default.

The last profiling process exited at Unix time 1797971850.66, 484.66 seconds after the start. The short run added four complete trials, three timeouts and one profile. No crash, error log or incorrect frame was observed in the accepted run. No timing is assigned to the 5,000-shape dense diagnostic, 10,000-shape spread or 100,000-shape translucent workloads. In total 168 scheduled repeats and 51 profiles are deferred. Separate O01 captures include scroll and sparse. The latter spent 4,242 ms waiting for completion including the bounded scan, versus 7.82 ms in extraction and 3.07 ms in preparation. This supports investigating candidate rejection first. The waits cannot isolate GPU execution. All three archived binary hashes were rechecked. This closes T090 and T091 under the revised budget. Full verification and final default selection remain open.

## Session notes

The source fingerprint in the archived session manifest is `743ae4f05f16ff1247e0f25471ab3c23eb47892143ffe6a615e5873e2ac5688f`. The process was interrupted during stock repeat 2 of match-01 at 1920 × 1080. The log and cancellation record are preserved separately in `interrupted-1`. No timing was recovered for that attempt. All source and binary identities matched before restarting the interrupted repeat. The index counts the scheduled runs and excludes the cancelled attempt.

The first native smooth-edit repeat has an 11.67 ms gap between one completion and the next update, above the provisional 10 ms continuity check. Its raw timings remain visible. Neither thermal snapshot reported a warning. A gap does not identify a cause. No showcase interaction met the 60 Hz target in all three repeats.

Rebuild the table from the raw reports using `python3 -B specs/008-bevy-sdf-ui/verification/baseline_index.py /private/tmp/sdf-baseline.OStCsA/runs`. This checks source and executable identity, timestamps, completed counts and percentiles, then recomputes comparison decisions.

## Attempt index

Trials recorded 66 of 234. 62 complete, 1 cancelled, 3 timeout

Profiles recorded 15 of 66. 15 profiled

Ordered report SHA-256 `9edc159092d8f9ec58b9ca0bf25f43131284ffa2c0c951a41bc85f9251bf31a3`. Each entry contributes its filename and binary SHA-256 digest.

Each repeat shows median/p95 in milliseconds. A question mark flags uncertain stability. The 60 Hz check applies to all three repeats of each script separately.

| Case | Size | Path | Run 1 | Run 2 | Run 3 | Decision |
|---|---|---|---|---|---|---|
| scroll | 1920x1080 | untuned | 689.044/701.019 | 690.668/700.573 | 691.023/722.947 | miss |
| scroll | 3024x1964 | untuned | 1922.690/1946.931 | 1926.650/1947.941 | 1922.003/1934.960 | miss |
| zoom | 1920x1080 | untuned | 688.272/714.109 | 688.420/699.651 | 688.921/701.432 | miss |
| zoom | 3024x1964 | untuned | 1931.925/2044.969 | 1923.378/1947.102 | 1920.176/1945.945 | miss |
| radius | 1920x1080 | untuned | 689.321/703.855 | 689.424/701.730 | 688.426/702.393 | miss |
| radius | 3024x1964 | untuned | 1928.228/1960.618 | 1923.189/2012.421 | 1924.449/1955.127 | miss |
| smooth | 1920x1080 | untuned | 687.069/696.100 | 688.862/702.922 | 687.579/703.552 | miss |
| smooth | 3024x1964 | untuned | 1929.945/1992.191 ? | 1932.667/2015.135 | 1921.403/1962.221 | unverified |
| match-01 | 1920x1080 | stock | 5.476/6.691 | 5.493/7.632 | 5.407/6.606 |  |
| match-01 | 1920x1080 | untuned | 484.290/507.416 | 481.029/490.138 | 481.511/490.113 | median_ms Slower, p95_ms Inconclusive |
| match-01 | 3024x1964 | stock | 5.833/7.073 | 5.979/7.569 | 5.942/7.570 |  |
| match-01 | 3024x1964 | untuned | 1351.993/1368.326 | 1350.834/1364.428 | 1350.389/1355.985 | median_ms Slower, p95_ms Inconclusive |
| match-02 | 1920x1080 | stock | 5.438/6.186 | 5.482/7.117 | 5.425/6.300 |  |
| match-02 | 1920x1080 | untuned | 480.762/489.258 | 481.203/489.927 | 482.147/491.951 | median_ms Slower, p95_ms Inconclusive |
| match-02 | 3024x1964 | stock | 5.953/7.565 | 5.814/7.516 | 5.796/7.522 |  |
| match-02 | 3024x1964 | untuned | 1346.196/1353.567 | 1349.750/1355.871 | 1345.515/1357.880 | median_ms Slower, p95_ms Slower |
| match-03 | 1920x1080 | stock | 5.531/7.583 | 5.563/7.727 | 5.697/8.181 |  |
| match-03 | 1920x1080 | untuned | 400.943/420.481 | 399.335/411.055 | 401.464/422.689 | median_ms Slower, p95_ms Inconclusive |
| match-03 | 3024x1964 | stock | 5.865/7.558 | 6.079/8.313 | cancelled |  |
| match-03 | 3024x1964 | untuned | 1116.839/1128.213 | 1109.124/1121.327 | deferred |  |
| match-04 | 1920x1080 | stock | deferred | deferred | deferred |  |
| match-04 | 1920x1080 | untuned | deferred | deferred | deferred |  |
| match-04 | 3024x1964 | stock | deferred | deferred | deferred |  |
| match-04 | 3024x1964 | untuned | deferred | deferred | deferred |  |
| match-05 | 1920x1080 | stock | deferred | deferred | deferred |  |
| match-05 | 1920x1080 | untuned | deferred | deferred | deferred |  |
| match-05 | 3024x1964 | stock | deferred | deferred | deferred |  |
| match-05 | 3024x1964 | untuned | deferred | deferred | deferred |  |
| match-06 | 1920x1080 | stock | deferred | deferred | deferred |  |
| match-06 | 1920x1080 | untuned | deferred | deferred | deferred |  |
| match-06 | 3024x1964 | stock | deferred | deferred | deferred |  |
| match-06 | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 1000-spread100-static | 1920x1080 | untuned | 4589.978/4685.194 | deferred | deferred |  |
| 1000-spread100-static | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 1000-spread100-animated | 1920x1080 | untuned | deferred | deferred | deferred |  |
| 1000-spread100-animated | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 1000-dense100-static | 1920x1080 | untuned | deferred | deferred | deferred |  |
| 1000-dense100-static | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 1000-dense100-animated | 1920x1080 | untuned | 4620.227/4745.185 | deferred | deferred |  |
| 1000-dense100-animated | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 1000-dense50-static | 1920x1080 | untuned | deferred | deferred | deferred |  |
| 1000-dense50-static | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 1000-dense50-animated | 1920x1080 | untuned | 4698.862/4908.146 | deferred | deferred |  |
| 1000-dense50-animated | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 10000-spread100-static | 1920x1080 | untuned | timeout | deferred | deferred |  |
| 10000-spread100-static | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 10000-spread100-animated | 1920x1080 | untuned | deferred | deferred | deferred |  |
| 10000-spread100-animated | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 10000-dense100-static | 1920x1080 | untuned | deferred | deferred | deferred |  |
| 10000-dense100-static | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 10000-dense100-animated | 1920x1080 | untuned | deferred | deferred | deferred |  |
| 10000-dense100-animated | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 10000-dense50-static | 1920x1080 | untuned | deferred | deferred | deferred |  |
| 10000-dense50-static | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 10000-dense50-animated | 1920x1080 | untuned | deferred | deferred | deferred |  |
| 10000-dense50-animated | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 100000-spread100-static | 1920x1080 | untuned | deferred | deferred | deferred |  |
| 100000-spread100-static | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 100000-spread100-animated | 1920x1080 | untuned | deferred | deferred | deferred |  |
| 100000-spread100-animated | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 100000-dense100-static | 1920x1080 | untuned | deferred | deferred | deferred |  |
| 100000-dense100-static | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 100000-dense100-animated | 1920x1080 | untuned | deferred | deferred | deferred |  |
| 100000-dense100-animated | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 100000-dense50-static | 1920x1080 | untuned | deferred | deferred | deferred |  |
| 100000-dense50-static | 3024x1964 | untuned | deferred | deferred | deferred |  |
| 100000-dense50-animated | 1920x1080 | untuned | timeout | deferred | deferred |  |
| 100000-dense50-animated | 3024x1964 | untuned | deferred | deferred | deferred |  |
| diag-sparse | 1920x1080 | untuned | 4656.721/4838.561 | deferred | deferred |  |
| diag-sparse | 3024x1964 | untuned | deferred | deferred | deferred |  |
| diag-dense | 1920x1080 | untuned | timeout | deferred | deferred |  |
| diag-dense | 3024x1964 | untuned | deferred | deferred | deferred |  |
| diag-panels | 1920x1080 | untuned | deferred | deferred | deferred |  |
| diag-panels | 3024x1964 | untuned | deferred | deferred | deferred |  |
| diag-lines | 1920x1080 | untuned | deferred | deferred | deferred |  |
| diag-lines | 3024x1964 | untuned | deferred | deferred | deferred |  |
| diag-zoom | 1920x1080 | untuned | deferred | deferred | deferred |  |
| diag-zoom | 3024x1964 | untuned | deferred | deferred | deferred |  |

## Separate profiles

CPU and wait intervals in ms. Wait combines in-scan waits with final completion. Upload is included in preparation.

| Case | Size | Inputs | Passes | Bytes | Advance | Layout | Extract | Prepare | Upload | Encode | Wait |
|---|---|---|---|---|---|---|---|---|---|---|---|
| scroll | 1920x1080 | 170 | 1 | 94480 | 0.370 | 1.896 | 1.820 | 0.900 | 0.423 | 0.033 | 669.268 |
| scroll | 3024x1964 | 170 | 1 | 94480 | 0.287 | 2.028 | 1.463 | 0.669 | 0.309 | 0.027 | 1910.321 |
| zoom | 1920x1080 | 170 | 1 | 94480 | 0.282 | 1.323 | 1.429 | 0.836 | 0.414 | 0.029 | 682.266 |
| zoom | 3024x1964 | 170 | 1 | 94480 | 0.336 | 1.491 | 1.516 | 0.773 | 0.358 | 0.027 | 1914.741 |
| radius | 1920x1080 | 170 | 1 | 94480 | 0.215 | 0.697 | 1.576 | 0.687 | 0.298 | 0.030 | 678.003 |
| radius | 3024x1964 | 170 | 1 | 94480 | 0.229 | 0.907 | 1.454 | 0.626 | 0.275 | 0.047 | 1921.756 |
| smooth | 1920x1080 | 170 | 1 | 94480 | 0.212 | 0.618 | 1.439 | 0.652 | 0.294 | 0.026 | 682.058 |
| smooth | 3024x1964 | 170 | 1 | 94480 | 0.201 | 0.806 | 1.430 | 0.738 | 0.348 | 0.035 | 1908.956 |
| match-01 | 1920x1080 | 130 | 1 | 24976 | 0.002 | 1.061 | 1.071 | 0.369 | 0.185 | 0.035 | 463.114 |
| match-01 | 3024x1964 | 130 | 1 | 24976 | 0.004 | 0.661 | 0.903 | 0.366 | 0.187 | 0.032 | 1357.363 |
| match-02 | 1920x1080 | 130 | 1 | 24976 | 0.002 | 0.590 | 0.891 | 0.483 | 0.235 | 0.033 | 471.184 |
| match-02 | 3024x1964 | 130 | 1 | 24976 | 0.001 | 0.591 | 0.996 | 0.347 | 0.170 | 0.030 | 1339.232 |
| match-03 | 1920x1080 | 130 | 1 | 24976 | 0.001 | 0.602 | 0.927 | 0.368 | 0.183 | 0.042 | 390.247 |
| match-03 | 3024x1964 | 130 | 1 | 24976 | 0.006 | 0.587 | 0.877 | 0.358 | 0.175 | 0.048 | 1114.250 |
| diag-sparse | 1920x1080 | 1000 | 7 | 472912 | 0.003 | 1.692 | 7.821 | 3.067 | 2.111 | 5.154 | 4242.119 |
