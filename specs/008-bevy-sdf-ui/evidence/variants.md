# O02 viewport experiments · macOS debug

T092–T094 cover the versioned A4 case map, selector and first spatial tests. The original failure kept all candidates during a pan. The test now compares both indices with direct inclusive overlap, including negative positions, exact edge contact, repeated layers, a long connector, an expanded outline and unknown support. A renderer test checks that a crossing stroke, effect-bearing leaf and operand survive, and restoring the control clears selection and rejection counters.

T095 has two selectable CPU implementations. `o02-grid` uses 128-pixel spatial hash cells, with a direct overlap test for large spans. `o02-tree` recursively partitions on the longer axis and rejects whole offscreen branches. Both compute a keep mask and preserve scene order. The ordinary path remains the default. Neither removes a Boolean operand, a nonlocal effect or unproven support. General deformations and anisotropic bounds remain for O03. A fresh extraction restores the full scene on each frame. Missing single-view support falls back to the control.

## Image checks

The [frozen controls](baseline.md) were used for frame 150. All 12 comparisons below were byte-identical to their reference, including explicit restoration of the untuned mode. Both selectors reported the requested implementation without fallback.

| Fixture | Dimensions | Grid rejected | Tree rejected | Untuned rejected |
|---|---|---:|---:|---:|
| Scroll | 800 × 420 | 6 | 6 | 0 |
| Zoom | 800 × 420 | 42 | 42 | 0 |
| Sparse | 480 × 320 | 0 | 0 | 0 |
| Dense | 480 × 320 | 0 | 0 | 0 |

Both strategies also matched the frozen scroll image at 1920 × 1080 and rejected six entries there. The sparse and dense inputs keep every shape on screen by design. No viewport rejection benefit is claimed on either. Local captures, logs, trial reports and identities are in `/private/tmp/sdf-baseline.OStCsA/viewport`. The two capture sizes above do not establish full-size equivalence across all phases.

## Initial scroll trials

One independent 1080p repeat per strategy. Both used the same version-one stimulus, Metal debug build and GPU completion policy. Both accounted for 146 entries and engaged without fallback. Rejections are summed over the measured frames. The archived [untuned scroll repeats](baseline.md#attempt-index) are historical controls. No extra baseline trials ran after the shared deadline.

| Strategy | Frames | Total rejections | Median ms | p95 ms | Within 16.67 ms |
|---|---:|---:|---:|---:|---:|
| o02-grid | 46 | 324 | 663.923 | 695.975 | 0 |
| o02-tree | 46 | 324 | 667.586 | 695.274 | 0 |

These exploratory observations cannot establish a speedup or a winner. The paired A4 measurements below supersede these initial timings. The 1080p dense control timed out. The control and experimental binaries have different identities. No production default changed.

## Paired A4 scroll checks · T095 and T097

The scene is version 1 scroll at 1920 × 1080 on the reference Apple M1 Pro, Metal, Forge macOS debug, RGBA8 unorm, MSAA off and independent completion waits. For each alternative the immediate control is the same executable with `--variant untuned`. There is no cumulative mode in this comparison. Each pair starts in a fresh process with five seconds of warm-up and 30 seconds sampled. The three pairs ran serially in control/variant order. The [pair audit](../verification/spatial_pairs.py) checks identities, mode, fallback, actual entry counts, sample timestamps and raw statistics. Only the same case and build may be compared within a row. Lower is better.

- **O02** used the preserved drawing build for **feat(sdf-ui): add profiling and viewport rejection experiments** (`80fb1e48f`). Source snapshot `d7f46ed1f3b0dd305c6c65df13df30534ea05bb0f133f2d44b8c7c23017c62c4`, showcase SHA-256 `38100e70d232e822b65f9def16f92d789fa1684169febf4517b1e5bc1cad9e8c`. Both strategies preserve the reference image at the selected scroll phase. All stress inputs stay inside the viewport. The sparse and dense image checks above found zero whole-entry rejections. Neither fixture can establish saved viewport work.
- **O03** used the same revision with the local transformed-bounds changes. Source snapshot `99fdd4af20af3205f8c1fc1893e99bba310e96cccc2fc1627f1d582b4f4cf6f0`, showcase SHA-256 `babf2c9086c23c7f2ddb7e4ae149bb14251bff41ce5024d334c6e9b9a1e985b9`. The new executable identities are recorded separately from gate B.
- Raw local reports and logs are in `/private/tmp/sdf-spatial.9rA2uh`. The `final` subdirectory records the O03 source inputs, binaries' hashes and captures. The output log lists capture IDs in order. All raw files are local temporary artifacts.

### O03 correctness

The guard projects finite contours into physical pixels. It includes stroke, a conservative upper bound on the pixel footprint under a nonuniform transform, supported wave displacement, glow and shadow reach. Clip bounds are intersected after paint. A second field-evaluation margin preserves neighboring derivatives. Exact inspection, Boolean operands, unknown support, repetition and unproven filter dependencies stay on full evaluation. In particular, a smooth Boolean operand can affect paint even outside its visible outline. No operand is discarded based on its isolated coverage.

The final 16 image comparisons were byte-identical. At 480 × 320, frame 150, scroll, zoom, radius, smooth, sparse and dense matched the untuned images. The shader received 130 independent shape guards per showcase frame, 1,000 for sparse and 5,000 for dense. Both current modes matched the earlier frozen 1080p scroll capture. At 256 × 256, frame 17, audits 03, 04b, 05, 08, 10, 12, 14 and 15 matched the independent scalar images. Guard counts describe eligible entries, not measured GPU invocation counts.

### O02 paired results

T095 attempted three pairs for each mode and fixture. The table shows the middle of the three per-repeat metrics in ms. The allowance is the maximum absolute difference between a control repeat and its middle value. Each control is specific to its paired mode. Inactive rows are descriptive only. Rejections across the three scroll runs were 329/328/329 for the grid and 330/326/333 for the tree. Each sparse repeat contained seven frames. The stress executable hash is `ed4fa018e65dd67f37020149e6db6ef602715344c18039a8fcd3ccf1b1c720d2`.

| Fixture | Mode | Median control / mode | Allowance | p95 control / mode | Allowance | Decision |
|---|---|---:|---:|---:|---:|---|
| Scroll | Grid | 682.697 / 664.580 | 1.429 | 697.935 / 695.001 | 1.988 | Faster on both metrics |
| Scroll | Tree | 684.776 / 667.094 | 2.768 | 700.316 / 694.431 | 1.752 | Faster on both metrics |
| Sparse | Grid | 4342.335 / 4289.673 | 55.952 | 4440.711 / 4379.454 | 66.595 | Inactive |
| Sparse | Tree | 4338.330 / 4303.715 | 33.869 | 4419.346 / 4399.203 | 49.961 | Inactive |
| Dense | Grid | — | — | — | — | All six attempts timed out |
| Dense | Tree | — | — | — | — | All six attempts timed out |

The two timed-out comparisons supply no valid timing or speedup. The dense and sparse image comparisons used 480 × 320. They establish sampled correctness only. Full-size timed trials intentionally do not capture images. Exhaustive verification and default selection remain deferred.

### O03 paired results

T097 ran three pairs per fixture at 1080p with the conservative bounds guard alone. The stress executable SHA-256 was `9c218026c381b4de2ceaa2690a201713344d74e9a6c753d2fa79966e0177ff32`. Times below are ms per completed frame. The control is the same executable with bounds disabled.

| Fixture | Median control / mode | Allowance | p95 control / mode | Allowance | Decision |
|---|---:|---:|---:|---:|---|
| Scroll | 688.351 / 457.618 | 2.005 | 703.257 / 465.460 | 1.458 | Faster on both metrics |
| Sparse | 4282.951 / 1294.251 | 40.782 | 4422.392 / 1332.451 | 244.325 | Median faster, p95 inconclusive |
| Dense | — / 9446.060 | — | — / 9604.171 | — | All controls timed out. No relative result. |

Median frame time fell by 33.5% for scroll and 69.8% for sparse. Sparse p95 control variation exceeded 5%. Each dense variant repeat had just four completed frames. These are exploratory debug results. None of the sampled frames reached 16.67 ms. The untuned default remains unchanged. The full sweeps, other resolutions for these timings and other platforms are deferred.

### Individual attempts

The [audit script](../verification/spatial_pairs.py) verified all 54 reports, including the 15 no-progress timeouts. SHA-256 of concatenated raw JSON in table order is `6fde8857c5cc3a7d906049c90ab561daf8b4e38e6ea3418226dfe1540c719516`. Use the evidence root for scroll, and its `diag-sparse` and `diag-dense` subdirectories for the other two cases. Each file is named `<comparison>-<repeat>-<mode>.json`.

| Comparison | Fixture | Repeat | Mode | Outcome | Frames | Median ms | p95 ms |
|---|---|---:|---|---|---:|---:|---:|
| o02-grid | scroll | 1 | untuned | complete | 44 | 684.126 | 698.722 |
| o02-grid | scroll | 1 | o02-grid | complete | 46 | 664.580 | 691.108 |
| o02-grid | scroll | 2 | untuned | complete | 44 | 682.697 | 697.935 |
| o02-grid | scroll | 2 | o02-grid | complete | 46 | 665.466 | 695.001 |
| o02-grid | scroll | 3 | untuned | complete | 44 | 682.227 | 695.947 |
| o02-grid | scroll | 3 | o02-grid | complete | 46 | 662.018 | 697.875 |
| o02-grid | diag-sparse | 1 | untuned | complete | 7 | 4342.335 | 4507.306 |
| o02-grid | diag-sparse | 1 | o02-grid | complete | 8 | 4281.059 | 4315.035 |
| o02-grid | diag-sparse | 2 | untuned | complete | 8 | 4286.383 | 4426.725 |
| o02-grid | diag-sparse | 2 | o02-grid | complete | 7 | 4289.673 | 4404.135 |
| o02-grid | diag-sparse | 3 | untuned | complete | 7 | 4372.233 | 4440.711 |
| o02-grid | diag-sparse | 3 | o02-grid | complete | 7 | 4305.211 | 4379.454 |
| o02-grid | diag-dense | 1 | untuned | timeout | — | — | — |
| o02-grid | diag-dense | 1 | o02-grid | timeout | — | — | — |
| o02-grid | diag-dense | 2 | untuned | timeout | — | — | — |
| o02-grid | diag-dense | 2 | o02-grid | timeout | — | — | — |
| o02-grid | diag-dense | 3 | untuned | timeout | — | — | — |
| o02-grid | diag-dense | 3 | o02-grid | timeout | — | — | — |
| o02-tree | scroll | 1 | untuned | complete | 44 | 684.776 | 698.564 |
| o02-tree | scroll | 1 | o02-tree | complete | 45 | 669.813 | 694.802 |
| o02-tree | scroll | 2 | untuned | complete | 44 | 687.543 | 700.791 |
| o02-tree | scroll | 2 | o02-tree | complete | 46 | 666.750 | 694.431 |
| o02-tree | scroll | 3 | untuned | complete | 44 | 683.513 | 700.316 |
| o02-tree | scroll | 3 | o02-tree | complete | 46 | 667.094 | 691.327 |
| o02-tree | diag-sparse | 1 | untuned | complete | 7 | 4315.598 | 4407.744 |
| o02-tree | diag-sparse | 1 | o02-tree | complete | 7 | 4261.288 | 4399.203 |
| o02-tree | diag-sparse | 2 | untuned | complete | 7 | 4372.200 | 4469.307 |
| o02-tree | diag-sparse | 2 | o02-tree | complete | 7 | 4303.715 | 4492.247 |
| o02-tree | diag-sparse | 3 | untuned | complete | 7 | 4338.330 | 4419.346 |
| o02-tree | diag-sparse | 3 | o02-tree | complete | 7 | 4334.697 | 4367.115 |
| o02-tree | diag-dense | 1 | untuned | timeout | — | — | — |
| o02-tree | diag-dense | 1 | o02-tree | timeout | — | — | — |
| o02-tree | diag-dense | 2 | untuned | timeout | — | — | — |
| o02-tree | diag-dense | 2 | o02-tree | timeout | — | — | — |
| o02-tree | diag-dense | 3 | untuned | timeout | — | — | — |
| o02-tree | diag-dense | 3 | o02-tree | timeout | — | — | — |
| o03-bounds | scroll | 1 | untuned | complete | 44 | 686.346 | 701.799 |
| o03-bounds | scroll | 1 | o03-bounds | complete | 66 | 457.926 | 466.414 |
| o03-bounds | scroll | 2 | untuned | complete | 44 | 688.747 | 703.628 |
| o03-bounds | scroll | 2 | o03-bounds | complete | 66 | 457.618 | 465.460 |
| o03-bounds | scroll | 3 | untuned | complete | 44 | 688.351 | 703.257 |
| o03-bounds | scroll | 3 | o03-bounds | complete | 66 | 454.223 | 465.057 |
| o03-bounds | diag-sparse | 1 | untuned | complete | 7 | 4323.732 | 4422.392 |
| o03-bounds | diag-sparse | 1 | o03-bounds | complete | 24 | 1300.855 | 1338.904 |
| o03-bounds | diag-sparse | 2 | untuned | complete | 7 | 4269.807 | 4364.184 |
| o03-bounds | diag-sparse | 2 | o03-bounds | complete | 24 | 1294.251 | 1332.451 |
| o03-bounds | diag-sparse | 3 | untuned | complete | 7 | 4282.951 | 4666.718 |
| o03-bounds | diag-sparse | 3 | o03-bounds | complete | 24 | 1270.367 | 1294.880 |
| o03-bounds | diag-dense | 1 | untuned | timeout | — | — | — |
| o03-bounds | diag-dense | 1 | o03-bounds | complete | 4 | 9286.349 | 9543.434 |
| o03-bounds | diag-dense | 2 | untuned | timeout | — | — | — |
| o03-bounds | diag-dense | 2 | o03-bounds | complete | 4 | 9567.086 | 9723.158 |
| o03-bounds | diag-dense | 3 | untuned | timeout | — | — | — |
| o03-bounds | diag-dense | 3 | o03-bounds | complete | 4 | 9446.060 | 9604.171 |

## O04 screen grid

T098–T099 ran on the Apple M1 Pro using the existing macOS debug target and Metal. Four selectors, `o04-8`, `o04-16`, `o04-32` and `o04-64`, build a viewport-relative membership mask during preparation. Each fullscreen fragment selects its tile and tests membership before loading the shape's O03 support box. The original ordered stream is preserved, including inside the existing bounded submission path. Shapes without proven support remain eligible everywhere. The grid includes the extra field-sampling lane at tile boundaries. The last row and column clip to the physical viewport. A capacity failure retains all O03 support data, reports fallback and disqualifies a tile-performance claim.

This first implementation stores 64 bits per 16-byte vector. Each tile holds a bit per expression step. This makes construction, storage and transfer costs visible. The shader still walks the stream. Compact ordered lists and direct candidate traversal belong to O05 and O06. No tile size is enabled by default.

### Metal checks

All four modes matched the untuned images byte for byte on scroll, zoom, diag-sparse and diag-dense at 481 × 323, frame 150. The dense fixture has 5,000 shapes and crosses buffer boundaries. Each mode also matched the frozen 1920 × 1080 scroll reference at frame 150. The earlier partial-edge captures and subsequent 1080p checks used the same rendering logic. The later development clock change affects timing only. Local evidence is in `/private/tmp/sdf-tiles.NsQotx`, with 1080p images in `final` and the short reports in `short`.

### Development comparison

One 481 × 323 scroll scene, with one second of warm-up and three seconds sampled per mode. Each run accounted for all 146 top-level entries. All four tile modes engaged without fallback. Times are milliseconds. CPU build includes membership classification and packing. End-to-end samples also include buffer upload and GPU completion. Bytes include the mask and its parameter vector. The short-run showcase SHA-256 is `99538e7a463edfd6cbdad2fd17859eac2710cd8cab9bfbf4ba0287b428a21c6c`.

| Mode | Cells | Mask bytes | Median build | Frames | Median frame | p95 frame |
|---|---:|---:|---:|---:|---:|---:|
| Bounds control | — | — | — | 58 | 53.964 | 58.026 |
| 8 px | 2,501 | 160,080 | 1.751 | 58 | 49.734 | 59.021 |
| 16 px | 651 | 41,680 | 0.476 | 60 | 48.541 | 57.294 |
| 32 px | 176 | 11,280 | 0.150 | 61 | 47.873 | 57.055 |
| 64 px | 48 | 3,088 | 0.059 | 58 | 52.053 | 59.159 |

The 32-pixel mode had the lowest median and p95 in this screen. The short interval and single run cannot establish a winner or certify the 60 Hz target. All results are ineligible for formal comparison.

An earlier 1080p pilot ended when the budget changed. It recorded one scroll repeat each at 8, 16 and 32 pixels (median/p95 489.570/507.689, 465.348/474.378 and 462.045/469.673 ms). The 64-pixel attempt was cancelled without a timing. The pilot did not reach sparse or dense. The new runner charged 130 seconds for this prior work and completed the short comparison in 31.96 seconds, using 161.96 of 180 seconds. The two resolutions are separate. Formal A4 pairs and full sweeps remain deferred.

## O05 compact per-tile lists

T100–T101 used the 32-pixel O04 mask as the immediate control. This size had the lowest median and p95 in the O04 development screen. It is an experiment setting only. The normal renderer remains untuned.

The CPU builds one contiguous array of tile offsets followed by original expression indices. Entries with unrestricted support still run in the interpreter and count toward every tile's logical membership. They need no repeated index in the array. The processor counts and then fills entries in authored order. The parallel option builds disjoint row bands on Bevy's compute pool. The GPU follows each tile's sorted indices while walking the original expression stream. A new ordered draw can seek past IDs from an earlier draw. Both modes retain the O03 guard and fall back to bounds if allocation, capacity or integer precision is insufficient.

### Image and membership checks

All three modes matched the archived untuned Metal image byte for byte on each 481 × 323 fixture at frame 150. Both list modes also matched the frozen 1920 × 1080 scroll reference at frame 150. That is 14 image comparisons. The dense scene crosses ordered draw boundaries. Each row below has identical membership counts in all three modes. Bytes include the index parameter vector. The serial and parallel lists had the same size at the same phase.

| Fixture | Logical memberships | Mask bytes | List bytes |
|---|---:|---:|---:|
| Scroll | 15,822 | 11,280 | 2,064 |
| Zoom | 15,653 | 11,280 | 1,392 |
| Sparse | 2,081 | 45,072 | 9,056 |
| Dense | 56,592 | 222,480 | 227,104 |

### Development screen

Apple M1 Pro, macOS debug, Forge and Metal. Scroll at 481 × 323, 146 top-level entries, one second of warm-up and three seconds sampled per mode. Total runner time was 16.95 of 180 seconds including startup. Each mode engaged without fallback. Build times include classification and packing. Frame times include upload, submission and completion. The parallel mode used four row bands. The table reports milliseconds.

| Mode | Frames | Median build | Median frame | p95 frame |
|---|---:|---:|---:|---:|
| o04-32 | 59 | 0.154 | 49.947 | 59.674 |
| o05-serial | 52 | 0.044 | 57.770 | 66.066 |
| o05-parallel | 51 | 0.080 | 59.285 | 69.459 |

The lists reduced CPU index construction time in this scene. Both had higher end-to-end frame times in this single screen. It does not isolate a GPU cause or certify a winner. Dense lists can also exceed mask storage. Direct traversal of tile candidates remains O06. No exhaustive comparison ran.

Local raw files are in `/private/tmp/sdf-lists.nsAI7b`, including `screen/session.json` and individual samples. Showcase SHA-256 `e111ff5ef045a7a629e93600b8521961519348fdc1ed63ca7b352d4d76fb8727`. Source is **perf(sdf-ui): add opt-in screen tiling and bounded benchmarks** (`2349d1c4c`) plus the local O05 changes.

### Full HD development screen

Routine timing now uses 1920 × 1080. The earlier 481 × 323 timings remain historical. Use the odd dimensions for untimed partial-tile checks. The new scroll screen ran once per mode on macOS debug Metal in 27.36 seconds total, including startup. All modes engaged and accounted for 146 entries. Values are milliseconds.

| Mode | Frames | Median CPU index build | Median frame | p95 frame |
|---|---:|---:|---:|---:|
| 32 px mask | 7 | 1.869 | 465.24 | 478.28 |
| Serial list | 6 | 0.121 | 591.68 | 602.72 |
| Parallel list | 6 | 0.138 | 587.17 | 599.79 |

Lists took less CPU time to build but had higher total frame times in this sample. With six or seven frames, nearest-rank p95 is the slowest observed frame. This screen cannot establish formal performance acceptance. Local reports are in `/private/tmp/sdf-fullhd.BqoSN6/hd`. Showcase SHA-256 `4e9d7eb7bd8d18141f43b4c637700d4629c84583aed7f23a93a2b18e30f837fc`.

### Full HD tile count comparison

On the same macOS debug Metal build, the 1920 × 1080 scroll screen compared the O03 bounds control with all four O04 mask sizes. Each mode accounted for 146 entries and sampled seven frames. Counts include partial bottom rows. CPU build is included in frame time. All times are milliseconds.

| Tile side | Columns × rows | Tiles | Mask bytes | Median CPU build | Median frame | p95 frame |
|---|---:|---:|---:|---:|---:|---:|
| Bounds only | — | — | — | — | 455.50 | 457.73 |
| 8 px | 240 × 135 | 32,400 | 2,073,616 | 29.862 | 496.52 | 512.49 |
| 16 px | 120 × 68 | 8,160 | 522,256 | 7.146 | 468.07 | 473.70 |
| 32 px | 60 × 34 | 2,040 | 130,576 | 1.841 | 463.91 | 470.12 |
| 64 px | 30 × 17 | 510 | 32,656 | 0.517 | 465.72 | 472.36 |

The 32 px mask had the lowest tiled median, 1.81 ms below 64 px. Bounds alone had the lowest overall median. With only seven frames per mode, p95 is the slowest sample. This single screen cannot establish a reliable winner. No default changed. Local reports are in `/private/tmp/sdf-fullhd.BqoSN6/tiles`. The comparison used 42 seconds plus 28 seconds charged for the preceding list comparison.

## O06 fullscreen tile evaluation

The opt-in `o06-tiled` mode uses 32 px tiles and serial preparation. Each tile lists global record addresses in paint order. The shader seeks into that list for the current ordered draw. Payloads stay attached to their instructions. A trailing metadata record supplies the global base. Offsets outside exact float storage, insufficient binding capacity and oversized tables fall back to bounds evaluation. The original source-effect path remains unchanged. The production default is still untuned.

**Correctness.** Fourteen final byte-for-byte comparisons passed. At 481 × 323 these covered scroll, zoom, radius, smooth, sparse and dense at frame 150 and the 1,000-shape translucent animation at frame 73. The 5,000-shape dense scene crosses multiple draw splits. At 193 × 165 the clipped nested-opacity fixture matched at frames 0, 150 and 450. At y = 64 on frame 0, both x = 95 and x = 96 read RGBA (4,4,131,255). The nested green layer read (6,70,6,255) at x = 175 and the backdrop read (8,8,8,255) at x = 176. At 1920 × 1080 scroll matched at frames 0, 73, 150 and 299. References came from the archived or current untuned renderer, including the frozen 1080p reference at frame 150. These are selected phases only.

**Full HD development comparison.** Metal, Apple M1 Pro, existing debug build. Each screen used one second of warm-up and three seconds sampled on scroll. Both modes accounted for 146 top-level entries, with no fallback. Times are milliseconds. Local raw reports and captures are in `/private/tmp/sdf-traverse.eXOCrY` and its `final` subdirectory. Both builds include the previously uncommitted Full HD changes on top of `0362ffa67`.

| Build | Mode | Frames | Median index build | Median frame | p95 frame |
|---|---|---:|---:|---:|---:|
| Initial | Serial control | 6 | 0.116 | 591.32 | 596.18 |
| Initial | Direct traversal | 5 | 9.678 | 711.10 | 716.15 |
| Revised | Serial control | 6 | 0.128 | 589.13 | 592.75 |
| Revised | Direct traversal | 124 | 0.209 | 23.81 | 35.38 |

The initial implementation copied all 88 Boolean steps to every tile. The revision bounds a complete eligible group as a unit and keeps unsupported programs unrestricted. At the same 1080p frame 150, the prepared table went from 180,463 memberships and 730,032 bytes to 1,743 memberships and 15,152 bytes. These counts describe the prepared data, not hardware fragment counters. The timing comparison includes the group-bound change and the traversal change. Neither effect is isolated by this screen.

The first attempt took 19.67 seconds. The runner charged 20 seconds to the next attempt, which used another 14.38 seconds. Total charged time was 34.38 of 180 seconds. The short unpaired comparison is exploratory, especially the six-frame control. No frame met the 16.67 ms target. Other hardware and formal sweeps remain unverified. Showcase SHA-256 values were `602726842e047c51e99c2ef35f7028cc50f58f8c082f060c043e497983f360b7` and `6a6a048a7fbf2ea3b0ecb013ac0c88f1ee97debe3cf8f06578c0509edfc57519`, respectively.

## O07 empty tile exits

The opt-in `o07-empty` shader reads the complete tile interval before loading the draw base, seeking within the list or setting up the interpreter. Equal offsets return premultiplied transparent black. The render pass still performs the current camera clear or load and preserves the backdrop through blending. A nonempty global interval stays on the O06 path even if a particular draw contributes nothing. Layer markers and unknown support conservatively retain work.

### Correctness

Twelve byte-for-byte checks passed on macOS debug Metal. At 481 × 323 the new mode matched untuned scroll, zoom, sparse and dense frames at phase 150. At 1920 × 1080 it matched untuned scroll frames 0, 73, 150 and 299. Both O06 and O07 also matched a second 1080p scroll check at frame 150 and the archived 193 × 165 nested-opacity fixture at frame 150. The latter had no empty cells. The separate same-target probe verified black, red, green and blue backgrounds in order with no stale disk pixels.

### Full HD development screen

One 1920 × 1080 scroll screen on the Apple M1 Pro. The elapsed time including startup was 12.01 of 180 seconds. Both modes accounted for 146 entries and engaged without fallback. Times are milliseconds. The local reports are in `/private/tmp/sdf-empty.NhwnRX/screen`. Showcase SHA-256 `383c1a54bc31c82bb7fc15a4f3ae74e8d10d31e53dbc89401cfd9f18f1f67598`.

| Mode | Frames | Median index build | Median frame | p95 frame | Within 16.67 ms |
|---|---:|---:|---:|---:|---:|
| O06 direct traversal | 119 | 0.211 | 25.30 | 34.58 | 0 |
| O07 empty tile exit | 128 | 0.281 | 23.15 | 32.97 | 4 |

The current-frame tables identified 837–1,080 empty cells out of 2,040. Accounting for the partial bottom row, an average of 943,328 pixels (45.5%) qualified for the shortcut. These are geometric counts, not measured GPU invocations. Both paths launch fullscreen fragments, so O07 avoids zero fragment launches. O06 already evaluates no distance fields for empty lists, so O07 saves zero additional field evaluations there. The change skips per-fragment setup for those pixels. Active-only dispatch remains O22.

Raw medians, p95, dimensions, activation and empty-area accounting were checked. This one screen does not certify a speedup or satisfy the 60 Hz target. The original default is unchanged. No exhaustive sweep or other device test ran.

## O08 incremental tile preparation

The opt-in `o08-dirty` mode compares each instruction and its trailing payload and style data with the previous frame. It marks both the old and new tile ranges for changed, removed or relocated commands. Each affected cell is repopulated in current paint order. Other cells keep their existing lists. Dependent Boolean instructions share the complete group bound. Unknown support, including lighting, conservatively refreshes the whole view when it changes. A different view, grid or origin invalidates history. An unsuccessful allocation or capacity check cannot publish a partially updated index.

The experiment still extracts and encodes the scene, checks the current spans, packs and uploads the complete table and redraws the view. List reuse does not imply pixel reuse or partial GPU uploads. O09 and O10 cover persistent output and more selective membership maintenance.

### Visual verification

One 193 × 129 target per mode, 32-pixel tiles, 35 cells. Both runs started from the same scene. Every O08 image matched O07 full reconstruction, including the idle frame and all edits. Counts below describe the first affected frame of each edit. Later unchanged frames refreshed zero tiles.

| Edit | Refreshed tiles |
|---|---:|
| Initial draw | 35 |
| Idle | 0 |
| Move disk | 6 |
| Recolor disk | 4 |
| Reparent into second panel | 8 |
| Narrow panel clip | 4 |
| Move Boolean operand | 8 |
| Add shadow | 14 |
| Move shadow | 6 |
| Add light | 35 |
| Change light intensity | 35 |
| Delete lit disk | 35 |

Full HD radius, smooth, scroll, zoom and tile-layers images also matched at frame 150. Raw images and logs are in `/private/tmp/sdf-dirty.FL8zoZ/verified` on the Mac.

### Full HD development screen

One 1920 × 1080 radius-edit run per mode, 32-pixel tiles, Apple M1 Pro Metal, macOS debug via SDF Forge. The scene updates ten rounded rectangles and keeps the remaining entries fixed. This isolates local edits better than moving the whole viewport. Both modes accounted for 146 top-level entries and 1,971 instruction-to-tile links per frame. All 149 incremental samples changed ten encoded instructions and refreshed 81 of 2,040 tiles. The remaining 1,959 lists (96.0%) were reused.

| Mode | Frames | Median index build (ms) | Median frame (ms) | p95 frame (ms) | Within 16.67 ms |
|---|---:|---:|---:|---:|---:|
| O07 full preparation | 120 | 0.289 | 24.89 | 32.91 | 4 |
| O08 incremental | 149 | 0.278 | 17.44 | 30.59 | 3 |

Index construction includes tile classification and packing. The separate snapshot comparison and copy are charged to total frame time. The measured index-build difference is small relative to the end-to-end difference. This single short comparison cannot attribute the latter to the optimization or establish a production default. The 60 Hz target remains unmet.

The runner took 11.99 of 180 seconds including startup, control and alternative. Raw reports in `/private/tmp/sdf-dirty.FL8zoZ/screen` use showcase SHA-256 `1f204dbb444e8d3aa533cc277d9a48e85995de46945acbd0c5f0d403676a6f4c`, built from **perf(sdf-ui): add opt-in early exits for empty tiles** (`fe63ffb8f`) plus local O08 changes. Raw sample statistics, counts, activation and report eligibility were rechecked. Formal pairs and full sweeps remain deferred.

## O09 persistent output

Both opt-in modes retain a transparent premultiplied RGBA32F layer for the whole SDF view. The camera background stays outside the layer. The renderer composites it with the current backdrop every frame. The whole-layer mode refreshes all pixels on any tile change. The tile mode replaces only the dirty scissor regions, merging adjacent tiles in the same row. Transparent replacement clears vacated pixels. Both skip the shape pass when the layer is valid and unchanged.

The retained image is keyed by camera entity, target identity, dimensions, format and presentation pipeline. A missing or unencoded prior layer forces a complete update. The paths currently support one unfiltered draw on a full target. Explicit viewports, split streams, isolated filter passes and stress cases needing bounded submissions retain the existing full redraw. The experiment is single-view and caches the combined UI output, not separate textures for every nested group. CPU extraction, tile preparation, uploads and final composition still run.

### Image checks

All 32 comparisons were byte-identical to O08. Two variants each replayed 13 live frames at 193 × 129 including movement, recoloring, reparenting, clipping, Boolean edits, lighting, shadow changes, removal and a new camera background. The last image changed despite zero UI invalidations. Both modes also matched radius, nested-opacity and scroll captures at 1920 × 1080, frame 150. The local archive is `/private/tmp/sdf-persistent.scQFVi/verified`.

### Full HD development screen

One 1920 × 1080 Metal debug screen on Apple M1 Pro used the same 146-entry scene for all modes. After warm-up, the first 1.5 seconds were idle. The second 1.5 seconds varied ten corner radii. Statistics below group samples by update start time. Each combination ran once. Times are milliseconds.

| Mode | Phase | Frames | Median | p95 | Within 16.67 ms | Invalidated / refreshed tiles per frame | Shape pixels reused per frame |
|---|---|---:|---:|---:|---:|---:|---:|
| O08 full redraw | Idle | 91 | 16.07 | 18.85 | 80 | 0 / 2,040 | 0 |
| O08 full redraw | Edit | 92 | 16.37 | 16.80 | 82 | 81 / 2,040 | 0 |
| O09 whole layer | Idle | 203 | 7.36 | 7.52 | 203 | 0 / 0 | 2,073,600 |
| O09 whole layer | Edit | 92 | 16.26 | 16.48 | 91 | 81 / 2,040 | 0 |
| O09 tiles | Idle | 204 | 7.35 | 7.48 | 204 | 0 / 0 | 2,073,600 |
| O09 tiles | Edit | 165 | 9.01 | 9.57 | 165 | 81 / 81 | 1,990,656 |

Each retained mode requires one 33,177,600-byte layer (31.64 MiB) at Full HD, excluding allocation overhead and existing scene buffers. A cold layer refreshes all 2,040 tiles. Warm-up excludes that cost from the sampled frame times. Saved pixels count the area where the SDF interpreter was skipped, not the final compositing pass or measured GPU instructions. The tile mode reused 1,959 tiles on every edit frame. All 369 tile frames met the budget in this short screen. It does not certify performance on other interactions, platforms or repeated runs. No production default changed.

Elapsed runner time was 17.73 of 180 seconds including startup and all three modes. Raw reports are in `/private/tmp/sdf-persistent.scQFVi/screen`. Showcase SHA-256 `ee57e00fdc1d680b9f303d3cd99e0aecf7b997ce7c39950645d8efbdf3d9a8af` was built from **perf(sdf-ui): add opt-in incremental tile list updates** (`3e5023538`) plus the local O09 changes.

## O10 selective membership

The opt-in `o10-membership` mode uses the O09 retained tile layer and keeps pixel invalidation separate from changes to ordered tile lists. It merges the old and current record addresses. For each address, it removes links to tiles the command left and inserts links to tiles it entered. Retained links keep their sorted positions. Address shifts from payload edits participate in the comparison. The first draw and changes to the view grid require full initialization. Capacity errors discard the incomplete cache. Current scene data and the packed index are still prepared and uploaded each frame.

### Image and edit checks

The reference was the O07 full redraw. Both O09 tiles and O10 matched all 17 frames at 193 × 129. At Full HD, O10 also matched O09 on radius, smooth, scroll, zoom and nested opacity at frame 150. The raw images and logs are in `/private/tmp/sdf-membership.lIhryW/verified`.

| Live edit | Tiles repainted | O10 address insertions and removals |
|---|---:|---:|
| Move disk | 6 | 6 |
| Recolor disk | 4 | 0 |
| Reparent | 8 | 8 |
| Narrow clip | 4 | 0 |
| Move Boolean operand | 8 | 8 |
| Change light intensity | 35 | 0 |
| Reorder overlapping disks | 4 | 0 |
| Enlarge disk | 6 | 2 |
| Recolor enlarged disk | 6 | 0 |

The overlapping disks exchanged paint order without changing the address sets of the affected tiles. Their colors changed on screen. Lighting with unproven influence still invalidated every tile.

### Full HD recolor screen

One 1920 × 1080 scroll-free scene on Apple M1 Pro Metal, debug via SDF Forge. Ten rectangles changed color per frame among 146 top-level entries. All 292 O10 frames reported material-only changes. Both modes had 1,971 memberships and repainted 81 of 2,040 tiles per frame. The edit count includes each removal and insertion. O09 cleared 81 links and reinserted them each frame. Times are milliseconds.

| Mode | Frames | Membership edits per frame | Median index build | Median frame | p95 frame | Within 16.67 ms |
|---|---:|---:|---:|---:|---:|---:|
| O09 tiles | 294 | 162 | 0.274 | 10.066 | 12.420 | 294 |
| O10 membership | 292 | 0 | 0.223 | 10.182 | 12.192 | 292 |

The index timer covers tile preparation and packing. End-to-end timing also includes extraction, classification, uploads and rendering. The lower index cost did not produce a lower median frame time. This is a single exploratory comparison with no default change.

The complete screen took 11.89 of 180 seconds including startup. Reports are in `/private/tmp/sdf-membership.lIhryW/screen`. Showcase SHA-256 `8e400e9365beb937cb6aea758c88a37343de084f7297ff7000bd878f3d77479a` was built from **perf(sdf-ui): add opt-in persistent tile and layer reuse** (`1b9380574`) plus local O10 changes. Dimensions, counters, activation, median and nearest-rank p95 were rechecked. Formal verification remains deferred.

## O11 projected detail

The control is O10 with full detail. This experiment uses physical diameter for circles and the projected enclosing-circle diameter for rectangles. The following provisional entry thresholds use 25% larger exit thresholds. The previous classification follows the entity across frames. Eligibility and sample safety override hysteresis immediately.

| Selector | Enter at or below | Exit above | Work |
|---|---:|---:|---|
| o11-simple | 32 px | 40 px | Evaluate the primitive directly and use its known pixel slope |
| o11-silhouette | 12 px | 15 px | Apply flat silhouette coverage without the general coat pipeline |
| o11-aggregate | 4 px | 5 px | Evaluate coincident adjacent shapes once and composite the two colors in order |
| o11-negligible | 0.25 px | 0.3125 px | Skip paint only when the AA footprint provably misses every sample center |
| o11-auto | All four | Per level | Use the most reduced eligible path, otherwise full detail |

The shortcuts currently require independent flat disks or rectangles under a similarity transform. Strokes, nonuniform transforms, complex paint, clipping, Boolean operands, effects, layers and inspection keep the existing evaluator. Coincident pairs require matching geometry, placement and AA. A draw split keeps the two paints independent. Small size alone never removes a mark.

### Correctness

At 481 × 323, all five modes matched the full-detail images at frames 0, 140 and 300. At 1920 × 1080 all five matched at frame 140. The quarter-pixel line and sample-centered disk remained visible in the reduced fixtures. Ten additional live zoom frames matched O10 under automatic selection. The threshold sequence exercised both directions and held levels through small reversals. The cache and tile machinery remained active. These 30 byte-identical comparisons cover the sampled cases only.

### Full HD development screen

One 1920 × 1080 macOS debug Metal screen on Apple M1 Pro used the same 96 entries for all six modes. The projection scale changes continuously. Automatic selection held 24 full, 12 simple, 24 silhouette, 24 aggregated and 12 negligible entries throughout this short sample. Threshold crossings were tested separately by the live probe. All modes engaged without fallback.

| Mode | Frames | Median ms | p95 ms |
|---|---:|---:|---:|
| Full detail | 367 | 8.084 | 9.055 |
| Simple | 371 | 8.053 | 8.493 |
| Silhouette | 372 | 8.017 | 8.709 |
| Aggregate | 358 | 8.181 | 9.885 |
| Negligible | 368 | 8.145 | 8.625 |
| Automatic | 371 | 8.086 | 8.487 |

All sampled frames met 16.67 ms on this fixture. The automatic median was essentially unchanged. The lower observed p95 does not establish a reliable benefit from one short comparison. No default changed. The runner used 34.95 of 180 seconds including startup, control and all alternatives. Raw samples, level totals, activation and the frame metrics were rechecked. Formal pairs, exhaustive sweeps and other devices remain unverified.

Local reports and captures are in `/private/tmp/sdf-lod.jQmUnl`. Showcase SHA-256 `31d5a683adcb008f91f986659cf86b3e234f1fa599dfb0b0ed68db723aa823ea` was built from **perf(sdf-ui): update tile membership selectively** (`bc91339a8`) plus the local O11 changes.

## Reopened O11 · Complex geometry and display scale

The preceding 96-entry result covers flat shapes only. The new `o11-extended` selector includes those shortcuts and adds three guarded reductions. Selection is opt-in. The production default is unchanged.

- For small polygons and polylines, remove only exactly collinear forward subdivisions on a bounded dyadic coordinate grid. Reversals and bends remain. This is a zero-displacement simplification and can leave an arbitrary polygon unchanged.
- For eligible open quadratic strokes, reject samples beyond the chord capsule including the maximum control-point deviation, half the scaled stroke and an AA margin. Refine possible hits with the existing nearest-point solver. No lower-iteration approximation is applied at the contour.
- For a small hard difference, remove a complete trailing two-disk union cutter only when conservative influence proves separation. The center hole survives. Overlap, smooth outer cuts, group strokes, effects or missing bounds keep the program. Other nested programs retain the O06 whole-group guard. General field, expression and curve comparisons remain O14–O18.

The provisional complex entry threshold is 8 reference units with a 10-unit exit threshold, based on the projected primitive extent or subtraction base. Shape history follows entity identity. Selection can use physical pixels, explicit logical scale or equal visual angle relative to a 96 ppi display at 600 mm. The reference is a normalization convention, not a measurement of the Mac. Real density and viewing distance were unavailable. Zero-coverage and AA decisions always use the physical sample lattice.

### Display simulation and image evidence

The motion probe kept the same entities alive through ten steps per profile, including threshold reversals, a sample-centered dot, a subdivided contour, a curved stroke, a polyline and a nested hole. The following are simulations rendered by the same Mac, not measurements on other devices.

| Profile | Complex geometry scale | Selection | Observed reductions |
|---|---:|---|---|
| Reference | 1× | Physical pixels | Entered and exited all four complex cases |
| pixels2 | 2× | Physical pixels | Stayed at full complex detail |
| logical2 | 2× | Two pixels per UI unit | Reproduced reference complex transitions |
| angular2 | 2× | 144 ppi at 800 mm | Matched logical2 decisions |
| unknown | 1× | Invalid density and distance | Matched reference physical policy |

All 50 live frame pairs matched O10 exactly. The hole remained clear, its surrounding ring stayed visible and the dot appeared at step 8. The 10,000-result screen also matched O10 byte for byte for both O11 modes at phases 0, 30 and 90 (0.75×, 0.975× and 1.65×). The maximum observed RGBA code difference was zero across the six Full HD comparisons. This is sampled equivalence against full detail, not a proof for every input or a separate hardware test.

### 10,000-result Full HD screen

The [fixture](../contracts/benchmarks.md#extended-lod) contains 2,000 results per category, 8,000 Boolean primitive operands and 16,000 input primitives total. The three modes used identical deterministic three-second zoom functions at 1920 × 1080 on Apple M1 Pro Metal, native debug via SDF Forge. All used ordered draw splitting without retained output. The workload zooms each item about its own center and does not model a whiteboard pan.

| Mode | Frame starts in seconds | Frame times in ms | Median ms | p95 ms |
|---|---|---|---:|---:|
| O10 full | 0.000, 1.148, 2.406 | 1148.36, 1257.40, 1092.65 | 1148.36 | 1257.40 |
| Original O11 auto | 0.000, 1.045, 2.295 | 1044.92, 1249.69, 1189.36 | 1189.36 | 1249.69 |
| Extended O11 | 0.000, 0.903, 2.109 | 903.23, 1205.27, 1226.80 | 1205.27 | 1226.80 |

Only three frames completed per mode. The p95 is the slowest sample. Different completion speeds yield different sampled zoom positions. Extended LOD had the highest observed median. These data do not establish a speedup or a reliable ranking. No sample met 16.67 ms.

At the first sampled zoom, original O11 used 2,000 silhouettes and kept 8,000 full results. Extended O11 used the same silhouettes, simplified 2,000 polygon/star and 1,000 polyline results, enabled the adaptive guard on 1,000 Béziers and rejected 1,600 separated cutter subtrees. It removed 17,000 redundant vertices. All 400 intersecting cutter groups and 2,000 glow results retained full detail. The other two extended samples switched the complex reductions off, retaining 8,000 full results. All 10,000 results were accounted for on every frame.

| Metric at first sample | Full | Original O11 | Extended O11 |
|---|---:|---:|---:|
| Encoded instructions | 26,000 | 26,000 | 18,000 |
| Tile memberships | 66,530 | 66,530 | 43,170 |
| Uploaded storage bytes | 15,932,176 | 15,932,176 | 10,243,984 |

The smaller upload reflects the first zoom only. Extended uploads were 16,045,648 bytes on each later sample. GPU field evaluation counts, solver iterations and device memory traffic were unavailable. The curve count records eligibility, not measured solver calls. The benchmark consumed 34.87 seconds plus 35 seconds charged for the flat screen, totaling 69.87 of 180 seconds. No timeout or exhaustive run occurred.

Local evidence root on the Mac is `/private/tmp/sdf-lod.jQmUnl`. Final images and reports are under `verified`. Earlier `large-*` files in the parent directory used only separated secondary cutters and are excluded from the final comparison. Final showcase SHA-256 `3375b749cd4571a27942855c6de6780453813502311841cd8f5da16b64b0c7e3`, from **perf(sdf-ui): update tile membership selectively** (`bc91339a8`) plus the local O11 changes.

## Fixed-zoom compounds

T114a–b, macOS debug Metal, 1920 × 1080 offscreen, one UI unit per pixel, physical-pixel fallback. [Reproduction](../quickstart.md#fixed-zoom-compound-screen). The timed showcase SHA-256 was `a755c769024cee961a9d7211c47b933a340abee7c70a5d86b560f85ce455caf9`. Local raw reports are under `/private/tmp/sdf-lod.jQmUnl/fixed`. The shared clock recorded 42.194 seconds including four separate profiles.

All four paths drew the same static grid of 100 clipped results and 400 primitive operands. Each smooth polygon/circle base has two overlapping circular cutters, a gradient, a thin border, lighting, shadow, glow and blur. The 56 × 32 UI node at half zoom occupies 28 × 16 physical pixels before paint overflow. No retained layers or cache changes. Each mode uses 100 padded 128 × 128 RGBA16F surfaces (13,107,200 bytes before overhead), 101 passes and the same 32-pixel tile policy.

| Mode | Frames | Median ms | p95 ms | Geometry / blur reductions per frame | Upload bytes |
|---|---:|---:|---:|---:|---:|
| Full | 12 | 265.56 | 283.04 | 0 / 0 | 1,930,192 |
| Geometry | 14 | 226.39 | 229.76 | 100 / 0 | 936,400 |
| Effects | 16 | 194.66 | 198.83 | 0 / 100 | 1,930,192 |
| Both | 19 | 160.24 | 161.75 | 100 / 100 | 936,400 |

**Inconclusive.** All four modes had fewer than 20 samples and zero frames within 16.67 ms. Observed median/p95 differences in milliseconds relative to full were −39.17/−53.28 for geometry, −70.90/−84.21 for effects and −105.33/−121.29 for both. Both relative to geometry was −66.15/−68.01 and relative to effects was −34.43/−37.08. No default selection or speedup claim.

| Separate one-frame profile, ms | Extract | Prepare | Upload | Encode | App update | Completion wait | Draws |
|---|---:|---:|---:|---:|---:|---:|---:|
| Full | 7.71 | 17.67 | 8.92 | 0.32 | 47.42 | 217.49 | 102 |
| Geometry | 8.25 | 13.70 | 6.22 | 0.28 | 42.90 | 183.36 | 101 |
| Effects | 7.58 | 17.91 | 9.10 | 0.35 | 45.97 | 153.39 | 102 |
| Both | 8.14 | 13.24 | 6.00 | 0.29 | 41.45 | 117.97 | 101 |

Stages overlap. Geometry removed 2,300 redundant collinear vertices per frame and changed the draw count. At half scale the 4.25-unit blur samples every quarter texel. Folding bilinear weights gives 25 texel loads in place of 289 filtered samples per kernel invocation. These are algorithm counts. GPU timestamps, actual memory traffic and fragment counts were unavailable. No unexpected fallback occurred.

At half zoom geometry matched the complete full-detail RGBA8 image exactly. Effects and both differed in 432 channels each by at most 1/255. At full zoom all four images matched exactly and all 100 results retained full detail. Full zoom is an inactive control. These checks use the same cropped reference and cannot independently validate the crop. T114c retains full-size timing, animated and larger cells, display simulations, independent visual review and transition checks. Larger cells require bounded batching or packing before execution.

## O12 pan and zoom

[Reproduction](../quickstart.md#o12-motion-checks) · [Test record](tests.md#o12-pan-and-zoom) · [Rationale](../research.md#o12--pan-and-zoom)

The O06 control redraws from current tile lists. All three opt-in modes retain premultiplied UI color separately from the backdrop. The prototype admits flat, unmodified circles on a half-pixel lattice at uniform scales 0.5, 1 and 2, with default AA and no active clips. Unsupported scenes use analytic rendering. The normal renderer and defaults stay unchanged.

- `o12-shift` maps an integer translation to overlapping source pixels and redraws disjoint exposed strips. The first 24-pixel right, 16-pixel upward movement reused 2,017,344 pixels and redrew 56,256.
- `o12-resample` also permits temporary bilinear reuse on safe flat regions. Tiles close to boundaries or outside the source footprint use analytic fields. The half-pixel step reused 1,649,664 pixels and redrew 423,936. The next settled frame regenerated all 2,073,600 pixels.
- `o12-world` also retains one previous scale with its world placement. Returning to 1× at step 8 used 1,712,128 pixels from the earlier level. Revisiting 2× at step 10 used 2,056,320. A changed scene cannot reuse an incompatible level.

At 1920 × 1080 the two RGBA32F layer capacity bound is 66,355,200 bytes. World reuse allows three layers or 99,532,800 bytes. These figures exclude other resources. Reuse counts describe avoided analytic reconstruction. A reprojection pass can still touch the whole texture before strip redraws and final composition.

### Matched movement screen

Apple M1 Pro, MacBookPro18,3, macOS 27.3, SDF Forge debug, Metal offscreen, RGBA8, 24 overlapping and partially visible circles. The 15 live poses contain seven distinct images. Each of the 45 candidate images matched the corresponding O06 frame byte for byte, including the first frame after movement and the settled poses. This checks the sampled trajectory only.

The development screen took 26.215 of 180 seconds including startup and warm-up. All modes sampled all 15 steps, accounted for 24 shapes and reported activation without fallback. Each process used the same three-second elapsed-time trajectory. For movement, select the first sample in steps 1, 2, 3, 5, 7, 8, 10, 12 and 14 (zero-based, step = floor(5t)). These are the nine changes of transform. A hold excludes those nine frames and any subsequent analytic regeneration flagged by the renderer. All times are milliseconds.

| Mode | Frames | Overall median | Overall p95 | Hold median | Movement median | Movement maximum | Frames over 16.67 ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| O06 redraw | 367 | 7.229 | 11.606 | 7.227 | 7.353 | 15.191 | 0 |
| O12 shift | 593 | 4.767 | 5.686 | 4.766 | 12.029 | 25.021 | 2 |
| O12 resample | 607 | 4.749 | 5.011 | 4.745 | 11.242 | 19.501 | 2 |
| O12 world | 614 | 4.737 | 5.003 | 4.732 | 9.203 | 19.293 | 1 |

Shift reused three integer translations. Resample took three shifts and six temporary frames followed by six regenerations (12.725 ms median). World took four shifts and five temporary frames followed by five regenerations (13.055 ms median). Two world frames reused a previous level, including the second 2× visit at 5.91 ms compared with 19.29 ms on the first 2× visit. The counts overlap when a previous level also needs shifting or filtering.

Stationary frames dominate the whole-run distribution. Every candidate showed a higher median on the nine changes of transform than O06. The scene includes substantial blank space and discrete jumps. A single short screen cannot establish continuous-motion performance, statistical significance or production defaults. Keep O12 opt-in. Formal runs of `panels`, `scroll`, `zoom` and `reduced` remain deferred.

Local evidence root `/private/tmp/sdf-pan.N8iPS7` contains `final` for live captures and `screen` for timing. Showcase SHA-256 `7548c8f724727b8e4279918f9af3a0e56700039a562456833fee6759f4cf331a`.

After tightening directory checks, the final capture-only rerun under `recheck` matched all 45 candidate images again. Probe SHA-256 `c21c916188f92ea646f67ee1fa0cd734595c1f7ce731b24cfe5cdb32df7c8d34`. The timing binary was unchanged.

## O13 procedural backgrounds

[Reproduction](../quickstart.md#o13-procedural-backgrounds) · [Test record](tests.md#o13-procedural-backgrounds) · [Rationale](../research.md#o13--procedural-backgrounds)

Compare `o06-tiled` with `o13-patterns` on identical authored placements. O13 recognizes complete, finite, row-major translation grids of solid circles or axis-aligned boxes and rows of horizontal, centered, nonoverlapping round-ended dashes. The regular copies require unit scale and integral local centers within ±65,536. Recognition accepts 2 to 65,536 placements. A circle array can have one differently scaled first or last copy if the remaining placements form a regular lattice of at least two cells. Unsupported layouts keep the explicit loop. These restrictions apply only to the optimization.

The probe contains two crossing grid fields, dots, indicators, dashes and three rows with exceptional endpoints, including one distance inspection. The eight fields contain 40 explicit placements. One independent circle brings the total to nine top-level entries. The common parent scrolls and zooms over three seconds. At each field query, regular copies need one primitive distance and an exceptional endpoint needs one additional distance. Evaluating all eight fields once therefore takes 11 primitive distances instead of 40. These are algorithm counts. The explicit transform payload remains available for derivatives and fallback. The probe does not measure isolated GPU costs.

### Matched pattern screen

The final Full HD RGBA8 captures at frames 0, 1, 45, 90, 135 and 179 (60 Hz replay clock) were distinct across phases and byte-identical across implementations. The control passed foreground and finite-end probes, including both orientations of the larger endpoint. An independent calculation of the nearest signed distance agreed within one grayscale level on all 620 sampled pixels of the control at frame zero.

Apple M1 Pro, macOS 27.3, Metal, SDF Forge debug, 1920 × 1080 offscreen. The one-second warm-up and three-second measurement per mode took 13.002 seconds total including launches and waits, within the shared 180-second ceiling.

| Mode | Frames | Median ms | p95 ms | Frames within 16.67 ms |
|---|---:|---:|---:|---:|
| O06 explicit | 34 | 86.89 | 97.57 | 0 |
| O13 procedural | 34 | 79.15 | 144.97 | 0 |

All 34 O13 frames reported `[2, 1, 1, 1, 3, 0]` and neither mode fell back. Both reported 16,329–16,336 memberships, 73,504–73,536 list bytes and 76,816–76,848 upload bytes. The smaller observed median accompanied a higher p95. This single short run does not establish a speedup or a regression. Keep O13 opt-in and defer formal verification.

Local evidence under `/private/tmp/sdf-patterns.xGo4fk` includes `final/images.json`, `screen` and `final-check0` through `final-check3`. Both captures and timing used showcase SHA-256 `131da238fcc7618d5730d31304e5b18256edae6f608197aa7445092fb6caf2bd`.

## Compact domain repetition

[Reproduction](../quickstart.md#compact-repetition-and-three-way-zoom-comparison) · [Verification](tests.md#compact-o13-verification) · [Contract](../contracts/benchmarks.md#repetition-by-count-and-zoom)

The mixed [40-placement experiment](#o13-procedural-backgrounds) remains historical hybrid evidence. In this extension the explicit path evaluates authored placements, the hybrid folds a regular lattice while retaining the same placement table, and the compact path receives only a description of the lattice. Both controls use their own explicit source data. The GPU representation is four vectors for a compact lattice, plus three vectors per replacement. Explicit and hybrid placement uploads use two vectors per copy. At 10,000 copies the explicit format would require 320,000 placement bytes, a format calculation only.

Regular distance queries use nearest-cell folding for supported symmetric geometry. Sparse edits, more general finite shapes and tied-gradient queries can require traversing a full finite domain on demand. Unlimited queries use a repeating local frame with an extent based on shape support, mirror parity and the number of replacements. Evaluate replacements independently. The storage guarantee does not bound evaluation time.

### Images

The final Metal probe captured 44 Full HD RGBA8 images. The three representations were byte-identical across 12 matched poses, including the nine animated phases and loop closure. Explicit and compact results also matched exactly for three additional comparisons covering a one-sided row, an unlimited lattice, mirrored perimeter, radial copies, gradient inspection and sparse changes. The five-field case used four replacements and 512 placement bytes. At 1× the independent full-image dot reference had a maximum channel error of one level out of 255 for 10, 1,000 and 10,000 dots, and zero for 100. Only the compact path was captured at 1,000 and 10,000. These checks do not establish three-way parity at the large counts.

### Timing and storage

One shared development screen took 110.051 seconds out of 180 on Apple M1 Pro, macOS 27.3, Metal, SDF Forge debug at 1920 × 1080. Each timed path has a separate O01 profile. Prepare is one CPU sample in milliseconds from that diagnostic process. Median and p95 are end-to-end milliseconds from the unprofiled process. Bytes are the encoded upload payload per frame, including a common 16,352-byte tile list. Hardware traffic and isolated GPU cost were unavailable. In every timed frame the authored count equalled the visible count, the requested path was active and no fallback occurred.

| Dots | Zoom | Path | Frames | Median | p95 | Prepare | Upload bytes |
|---:|---|---|---:|---:|---:|---:|---:|
| 10 | 1× | Explicit | 123 | 23.969 | 26.816 | 0.496 | 17,072 |
| 10 | 1× | Hybrid | 127 | 23.265 | 29.733 | 0.475 | 17,072 |
| 10 | 1× | Compact | 125 | 23.690 | 27.730 | 0.437 | 16,816 |
| 10 | 2× | Explicit | 126 | 23.628 | 25.832 | 0.503 | 17,072 |
| 10 | 2× | Hybrid | 187 | 15.394 | 21.602 | 0.438 | 17,072 |
| 10 | 2× | Compact | 168 | 17.443 | 20.533 | 0.408 | 16,816 |
| 10 | Animated | Explicit | 125 | 23.921 | 26.265 | 0.620 | 17,072 |
| 10 | Animated | Hybrid | 160 | 17.004 | 25.436 | 0.643 | 17,072 |
| 10 | Animated | Compact | 134 | 22.398 | 27.491 | 0.462 | 16,816 |
| 100 | 1× | Explicit | 32 | 93.602 | 98.480 | 0.521 | 19,952 |
| 100 | 1× | Hybrid | 139 | 22.106 | 28.975 | 0.561 | 19,952 |
| 100 | 1× | Compact | 136 | 22.657 | 26.153 | 0.470 | 16,816 |
| 1,000 | 1× | Compact | 165 | 17.440 | 22.437 | 0.507 | 16,816 |
| 10,000 | 1× | Compact | 136 | 19.814 | 28.132 | 0.464 | 16,816 |

The compact placement payload remained 64 bytes across every sampled count and scale. The total upload remained 16,816 bytes. At 100 dots and 1×, both folding paths had much lower observed frame times than explicit evaluation. The compact path had a slightly higher median and lower p95 than the hybrid. At 10 dots under animation, the hybrid recorded the lowest median and p95. **Crossover is inconclusive** for all comparisons. There are no independent paired repeats or measured noise margins. These observations cannot select a production default.

### Deferred comparisons

All three paths completed at 10 dots for 1×, 2× and animated zoom, and at 100 dots for 1×. Explicit and hybrid controls remain deferred at 1,000 and 10,000 dots for 1× because the full-screen explicit loop risks long GPU stalls. Only compact data is available there. All three paths remain deferred for 10 dots at 0.5× and for 100, 1,000 and 10,000 dots at 0.5×, 2× and animated zoom. No attempt was cancelled. The exhaustive matrix and formal repeats await an explicit request.

Local evidence root `/private/tmp/sdf-repeat.Fi6HjK` contains `images/images.json`, `screen/status.json` and per-case timing and profile reports. The shared showcase SHA-256 was `e8797c42e075cf34b1c59365de34e58208468f70bafa855e88fe0481308491ea`.

## Source audit record

[Coverage and source comparisons](../coverage.md#optimization-source-audit) · [Open work](../tasks.md#source-audit-follow-ups)

The independent reviewer checked the completed experiments against revision `311b67bc1`, including the linked local reports. For 168 JSON records containing samples and timing from 14 experiment roots, the recomputed frame count, median and nearest-rank p95 agreed with the reports within 0.0001 ms. The set included 106 complete and 62 screened records, including pilots. These are arithmetic checks of existing data. They are not 168 independent acceptance runs or new benchmarks.

| Finding | Scope and severity | Evidence and disposition |
|---|---|---|
| AUD-01 | Required telemetry, medium | [Baseline](baseline.md#measurement-boundaries) explains the flat-scan count. [Tile statistics](../../../crates/bevy_sdf_ui_render/src/variants/mod.rs) expose total memberships and cells but no peak. [Trial reports](../../../examples/shared/sdf_ui/trial.rs) can still declare binning and dirty regions unavailable alongside measured values. T118e remains open. |
| AUD-02 | Required visual evidence, medium | [Original images](visual-audit.md), [cold checks](../verification/compare_audits.py) and [live edits](../verification/features/src/dirty_tiles.rs) cover different conditions. The live light intensity edit does not establish restoration after an off-tile caster moves clear. No visual defect inferred. T118f remains open. |
| AUD-03 | Required isolation, medium | [O06](#o06-fullscreen-tile-evaluation) changed the eligible compound program guard as well as traversal. [The direct-only condition](../../../crates/bevy_sdf_ui_render/src/variants/mod.rs) accounts for different lists. Keep the combined comparison, withhold attribution to traversal alone and track T118g. |

This audit authorized no timing. Continue with the existing macOS debug build via SDF Forge. Use one representative Full HD screen per optimization step within the shared 180-second ceiling, including launch, warm-up, profiles, stalls and retries. Exhaustive runs stay deferred.
