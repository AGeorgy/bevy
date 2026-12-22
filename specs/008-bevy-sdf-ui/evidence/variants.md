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

These exploratory observations cannot establish a speedup or a winner. T095 remains open for later paired A4 measurements and full-size comparisons. The 1080p dense control timed out. The control and experimental binaries have different identities. No production default changed.
