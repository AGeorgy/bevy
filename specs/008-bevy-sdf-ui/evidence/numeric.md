# Numerical correctness · T080

Native Apple M1 Pro, macOS debug, Metal. The Rust [reference checks](../../../crates/bevy_sdf_ui_render/tests/reference.rs) and [effect probes](../../../crates/bevy_sdf_ui_render/tests/effects.rs) use the [blend contract](../contracts/blending.md) and [independent scalar drawings](../../../crates/bevy_sdf_ui_render/tests/support/oracle.rs). These comparisons do not measure performance.

## Geometry and paint

For inputs 0 and 1 at unit strength the reference values below are signed union distance and the second input’s linear premultiplied paint weight. The existing blend-table test checks both columns to 0.000001. The additional f64 evaluator uses the specified lowering functions and a numerical derivative. It checks all nine profiles, strengths 0, 0.0001, 1 and 2, 15 gaps including either side of the compact cutoffs, both orders and negative inputs. The 2,160 evaluations passed. Distance and paint errors were limited to 0.00001 here. The two derivative components and magnitude use 0.001. Hard ties have no unique derivative.

| Profile | Distance | Weight |
|---|---:|---:|
| Quadratic | −0.562500 | 0.281250 |
| Cubic | −0.578704 | 0.289352 |
| Quartic | −0.569901 | 0.284950 |
| Exponential | −0.584963 | 0.292481 |
| Root | −0.618034 | 0.309017 |
| Sigmoid | −0.581977 | 0.290988 |
| Circular | −0.552344 | 0.276172 |
| Circular approximation | −0.549175 | 0.274587 |
| Circular geometric | −0.767327 | 0.414214 |

The [independent nested evaluator](../verification/compare_nested.py) constructs all 1,600 two-level combinations from circle coordinates and the f64 rules. It applies the first-fill intersection, cutter-first subtraction, two-difference XOR and weighted union in authored order. Across 640,000 Metal pixels the largest difference from the rounded sRGB reference was one code. This check is separate from the fixture’s comparison with production CPU arithmetic.

## Direct cases

All entries have independently drawn image pairs at frames 0, 17 and 31. The table identifies the additional numerical or behavioral evidence. An image pair samples the specified scene, not all continuous variations of that scene.

| Case | Expected behavior and result |
|---|---|
| 01 | Equal perpendicular gradients give (0.5, 0.5), magnitude √0.5. The component and magnitude tests passed. |
| 02 | One unit beyond the face of a square gives maximum-axis distance 1 at zero rotation and 1/√2 at 45°. Both passed. |
| 03 | The quadratic arch spans [0,100] × [0,50]. Endpoint and extremum checks passed. |
| 04a | Distances at x = 4 are 3, 5 and 2. The nonadjacent owner wins, including the mirrored layout. |
| 04b | The displaced shell retains its hollow center and the crest. The period sweep checks 61 phase positions. |
| 05 | The overlapping disks give −4 at the center in exact mode and −2 in approximate mode. A 3-unit inset leaves the exact center clear. The fixed-width override and zero-width strokes are separate Metal checks. |
| 06 | Perpendicular XOR returns ±2 for all four sign pairs. Coincident subtraction and XOR have no exposed boundary. |
| 07 | At strength 2 the quadratic and cubic cutoffs are 8 and 12. At gap 9 the outputs are 0 and −0.03125. Both sides of each cutoff passed. |
| 08 | A two-pixel linear transition gives 0.75, 0.5 and 0.25 at −0.5, 0 and 0.5 screen pixels. The three zoom anchors passed. |
| 09 | Five red contributions of 0.2/255 preserve the one-code sum. The light fixture also checks the three accumulation modes. |
| 10 | At (11,0) lens coverage goes from zero to 0.375 at phase π/2. Additional triangle and checkerboard motion review remains separate. |
| 11 | A continuous crossing stays at 0.5 alpha. Two independent 0.5 coats give 0.75. |
| 12 | The chamfer at 30° agrees with the independent half-plane construction on a 24 × 24 grid. |
| 13 | With a remote blocker the sample changes from 0 to 32/56. The appearance fixture checks removal and restoration. |
| 14 | A 6-unit path with a 7-unit dash and 3-unit gap agrees with explicit clipped intervals at 41 phases. |
| 15 | The quadratic tie has distance √3/2 at (0,0) and zero at (0,1). Undefined directions and symmetric nearby gradients passed. |

The later atlas and optimized visibility comparisons are outside this run. No acceptance tolerance changed.
