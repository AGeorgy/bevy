# Tasks: Independent focal points for Bevy UI radial gradients

**Input** — [Spec](spec.md), [plan](plan.md), [research](research.md), [data model](data-model.md), [public contract](contracts/radial-gradient.md) and [validation guide](quickstart.md).

**Tests** — TDD is required for every behavior change. Record the failing assertion or diagnostic, the change and the passing rerun against the corresponding task IDs here. Keep existing passing controls. If a case already passes, record that evidence and avoid redundant changes. A compilation result alone cannot close a visual check.

**Current status** — See [focal-only verification](#focal-point-only-scope). All 41 tasks are complete. See the [final checks](#final-checks) for the public example on both web backends and the scope of verification.

## Rebase onto upstream `2dd36e64b`

Upstream moved node geometry into `ExtractedUiLayout` in `37a48e309`.
The original focal-offset patch conflicted in `gradient.rs`. Preparation now
resolves the offset using the current layout. Extraction and queueing match
upstream. The focal shader and regression tests are unchanged.

On macOS debug, the [focused checks](quickstart.md#automated-checks) passed
at feature revision `728649f7f` with the same submitted files as `bc18e4fec`.
Nine renderer tests, four UI tests with serialization, two example tests and
six serial Metal regressions passed. The latter include two resize cycles per
shape and the hidden border edit. Changed Rust files passed rustfmt and the
renderer library and tests passed Clippy with warnings denied. Web and
performance results below apply to earlier revisions.

## Delivery record

Task IDs preserve the original development sequence. The investigation tooling at `0f77240cc` is historical. The public example, [compatibility tests](../../crates/bevy_ui/src/gradients.rs) and [GPU tests](../../tests/radial_gradient.rs) are the supported entry points.

### Baseline

- [X] T001 Record the pre-feature revision, toolchain and display setup.
- [X] T002 Capture the two original examples and centered performance baseline.
- [X] T003 Use a temporary native harness for fixed-frame comparisons.
- [X] T004 Verify the comparison logic with synthetic passing and failing samples.
- [X] T005 Confirm repeated captures and transparent controls agree.

### Circle

- [X] T006 Test the public offset field, constructor and defaults.
- [X] T007 Check focal payloads, layout and ray distances.
- [X] T008 Establish a centered reference before displacing the focus.
- [X] T009 Add `RadialGradient::focal_offset` with its zero default.
- [X] T010 Resolve the offset relative to the center using full element dimensions.
- [X] T011 Reuse the UV slot and preserve the vertex layout.
- [X] T012 Confirm the old distance calculation fails with the displaced payload.
- [X] T013 Implement the focal distance and rerun the failing samples.
- [X] T014 Verify opacity, hints, extended stops and underlying layers.

### Ellipse and border

- [X] T015 Test unequal radii, automatic shape rules and all 22 shader combinations.
- [X] T016 Capture the ellipse, near-rim focus and clipped border controls.
- [X] T017 Normalize ellipse distances while preserving the original stop units.
- [X] T018 Resolve focal geometry before ordinary polygon clipping.
- [X] T019 Verify lighting direction, unchanged opaque coverage under identical crops and the first visible frame after a hidden edit.

### Compatibility

- [X] T020 Check pre-feature RON and reflected values.
- [X] T021 Verify automatic centering, reset, percentages and anchors.
- [X] T022 Exercise changes in position and size.
- [X] T023 Default missing named fields to zero displacement.
- [X] T024 Check responsive offsets when layout alone changes.
- [X] T025 Document migration for exhaustive literals and patterns.
- [X] T026 Compare original and candidate example captures.

### Resize

- [X] T027 Test exact contact, adjacent interior values, exterior points and degenerate cases.
- [X] T028 Exercise layout-only shrink and growth cycles.
- [X] T029 Constrain the displayed focus while preserving the request.
- [X] T030 Check numerical precision and finite vertex payloads.
- [X] T031 Verify two recovery cycles on Metal.

### Verification and examples

- [X] T032 Run native checks and formatting.
- [X] T033 Verify the public example on [WebGL2 and WebGPU](quickstart.md#web-compatibility), including pointer movement and reset. Both passed on 2026-12-13.
- [X] T034 Check public documentation and migration guidance.
- [X] T035 Compare the centered and displaced workloads on macOS debug.
- [X] T036 Complete independent reviews during development.
- [X] T037 Complete the scoped standards and spec review, document manual SC-002 verification and reconcile the [final checks](#final-checks).
- [X] T038 Keep one public interactive example with pointer and reset tests.
- [X] T039 Compare the MDN reference geometry during development.
- [X] T040 Verify separate center and focus controls in the temporary editor, then remove the editor.
- [X] T041 Record the [geometric references](research.md#reference-geometry-and-interactive-controls).

## Focal point only scope

The requester limited this feature to performant focal-point support. FR-006 and SC-005 require compatibility with the same clip in pre-feature Bevy. The baseline is the implementation before focal support, not an idealized unclipped border. No changes to the common clipper, border antialiasing, single-stop rendering or centered stop ownership are required.

- Removed the radial edge-list module, GPU edge texture, fragment clipping loop, scissor handling and related testbed infrastructure. The ordinary polygon path handles every gradient. The existing shader layout still uses 148 bytes and 15 attributes.
- Rebuilt the original UI and renderer from `0a077b635` and the focal-only renderer with the same centered probe. The [comparison](research.md#scope-decision) found identical results under matching clips.
- In the development fixture the hidden offset changed 1,175 opaque pixels at 1× and 4,853 at 2× without changing alpha. Restoring the offset while fully hidden gave the expected artwork on the first revealed frame at both scales.
- Removing the entire endpoint guard made a displaced half-opacity sample read 191 while its centered control read 128. Restricting the guard to nonzero focal displacement produced alpha 128 at and immediately past the displaced stop. The centered path retains Bevy’s original blending rules.

### Focused verification

The final cleanup restored the UI testbed and both existing gradient examples to their `speckit` versions. The comparison and benchmarking tools are absent from the shipped source. The renderer implementation and shader did not change in this cleanup.

- [Native GPU regressions](../../tests/radial_gradient.rs) passed on macOS debug Metal. The tests cover the ellipse over a visible linear layer, four ray midpoints, responsive sizing, reset, near-rim placement, a clipped border, exact stop opacity and fractional rim contact.
- The archived development harness reproduced all 16 earlier story files byte for byte and validated 22 pipeline combinations. Ten comparisons against the original examples and controls had zero RGBA differences across 9,216,000 pixels. Local evidence is under `target/focal/focused/` and `target/focal/after/alpha-15/`.
- Fourteen renderer tests, the authoring test, both public example tests, all three serialization-enabled compatibility tests, example checks and nightly formatting passed. Browser checks and performance measurements were not repeated during test cleanup. The existing timing results below are from the focal-only implementation.

### Final review cleanup (2026-12-14)

- S1–S3 resolved. Pair local and transformed corners in one pass, use `Vec2::lerp`, and simplify the example’s marker and pointer handling. Focused Clippy passed with warnings denied. The centered, displaced and reset captures matched the previous BSN example byte for byte.
- S4 resolved. Derived defaults preserve the centered position and offset and the closest-corner shape. The authoring and compatibility tests passed with and without serialization enabled.
- S5 resolved. The unit test covers each distinct scale once. The new Metal regression resizes the same node twice per shape without reassigning the focus, checking contact, further shrinkage, recovery and opaque coverage. All six offscreen tests passed, along with nine renderer unit tests, four UI tests with serialization and two example tests.

### Test layout verification (2026-12-14)

The three compatibility checks now run alongside the authoring test in `bevy_ui`. The two default tests passed, and enabling `serialize` ran all four. The inline RON matches the previous fixture apart from whitespace. All five Metal tests passed before and after the move to `tests/radial_gradient.rs` with identical reported pixel values. See the [updated test commands](quickstart.md#automated-checks).

### Final checks

On 2026-12-13, the public `radial_gradient` example at `72568302a` was built separately for WebGL2 and WebGPU with Rust 1.97.1 and wasm-bindgen 0.2.128. The debug runs used headless Chromium 151.0.7922.34 on macOS, 1280 × 720, device scale 1. The browser context and Bevy adapter log confirmed each backend.

| Build | Confirmed backend | Circle peak | Ellipse peak | Pixels changed after reset vs initial |
|---|---|---|---|---:|
| WebGL2 | Gl, ANGLE Metal on Apple M1 Pro | (792.5, 302.5) | (935, 530.5) | 0 |
| WebGPU | BrowserWebGpu, Apple Metal 3, non-fallback adapter | (792.5, 302.5) | (935, 530.5) | 0 |

Browser automation dragged the circle to (792, 302) and the ellipse to (936, 530). Two ellipse pixels tied for the brightest value. Their midpoint met the one-pixel per-axis limit. Only the selected gradient changed. Both outlines and both left references stayed fixed. Pressing R restored the exact initial frame. All four corresponding PNGs were byte-identical across backends. Neither run logged shader or pipeline errors. Local captures, measurements and logs are under `target/focal/public-web-72568302a/{webgl2,webgpu}/`.

The independent standards and spec reviews identified the missing manual procedure and the pending browser checks. The [manual exception](plan.md#test-interface) now links to the [repeatable procedure](quickstart.md#manual-lighting-review). The original human judgment is recorded below. The optional test-closure refactor remains declined. All 20 ordinary native tests and four Metal regressions passed again, as did nightly formatting. The browser results cover automated input on this machine. They do not establish physical-device input, other browser engines or release performance.

### T035 — Focal-only Metal comparison

Apple M1 Pro, Rust 1.97.1, debug. Five pairs of the original 64-circle benchmark alternated build order. Each run warmed up for 120 frames and measured 600 updates including GPU completion. The freshly built original from `0a077b635` had median/p95 of 12.462/14.173 ms and slowest runs of 12.749/14.954 ms. The focal-only centered build measured 12.463/14.092 ms. Both passed against the matched original. The median paired frame difference was +0.0012 ms. Five separate displaced runs measured 12.446/13.746 ms. All runs preserved 64 draw ranges, one variant, 148-byte stride and 15 attributes. Differences this small do not establish a speedup or predict release cost. See `target/focal/scope/performance.log`, `target/focal/scope/paired-*/` and `target/focal/after/performance-offset-2/`. The comparison of identical crops is recorded in `target/focal/scope/comparison.json`. See the [validation guide](quickstart.md) for retained checks.

## Focal-point regression evidence

| Tasks | Failure or risk | Verification |
|---|---|---|
| T001–T005 | An empty screenshot or regenerated baseline could hide a regression. | The baseline at `0a077b635` uses both original scenes, a transparent control and four synthetic checks. Before-mode refuses to overwrite results. |
| T006–T014 | The original interface lacked the offset. The centered shader missed displaced midpoints by up to 10.06 px at 1× and 21.12 px at 2×. | Constructor and default follow the gradient center. Circle midpoints passed within one pixel. See `target/focal/us1/{red,green}/`. |
| T015–T019 | The original ellipse missed a midpoint by 19.25 px at 1×. | Ellipse extrema, half-distance colors, near-rim placement and fixed-crop behavior passed at both scales. The requester identified upper-left circle and upper-right ellipse lighting in the unmarked 4× capture. |
| T020–T026 | Old reflected and named RON values failed when the new field was missing. | Missing fields default to zero displacement. A fixed pre-feature fixture and round trips pass. Existing artwork matched the original examples. |
| T027–T031 | Contact initially reset the highlight to center. Fractional ellipse contact later produced white at the black rim. | Two resize cycles restore the requested offset. Metal pixel (346, 376) was black at contact, white one representable step inside and black beyond the rim. |
| T032–T038 | Public pointer and reset tests initially failed. Earlier timing and clipping experiments used a different renderer. | Both public example tests pass. See the current Metal results above. No physical mouse or release-performance claim is made. |
| T039–T041 | The initial reference was empty and handle dragging did not move the center. | Synthetic drags and 7,556 / 30,172 MDN interior samples passed at 1× / 2× within one channel step. |

The full chronological record is available in this file at commit `b2133086b`. Earlier experiments with custom clipping and shared border antialiasing are outside the feature.
