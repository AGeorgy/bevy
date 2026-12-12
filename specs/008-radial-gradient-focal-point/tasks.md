# Tasks: Independent focal points for Bevy UI radial gradients

**Input** — [Spec](spec.md), [plan](plan.md), [research](research.md), [data model](data-model.md), [public contract](contracts/radial-gradient.md) and [validation guide](quickstart.md).

**Tests** — TDD is required for every behavior change. Record the failing assertion or diagnostic, the change and the passing rerun against the corresponding task IDs here. Keep existing passing controls. If a case already passes, record that evidence and avoid redundant changes. A compilation result alone cannot close a visual check.

**Current status** — See [focal-only verification](#focal-point-only-scope). T037 remains open. The browser run in T033 predates the narrowed implementation.

## Format and paths

IDs are sequential. [P] marks work on separate files that can overlap within the groups below. Paths are workspace-relative. Generated evidence belongs under `target/focal/`. Record the adapter, scale, frame, commands, measurements and evidence locations here. Keep incomplete evidence unchecked.

## Phase 1: Setup

- [X] T001 Record the starting revision, toolchain, display settings and baseline results of the automated commands in `specs/008-radial-gradient-focal-point/quickstart.md`. Distinguish pre-existing failures from feature failures.
- [X] T002 Capture `examples/ui/styling/gradients.rs` and `examples/ui/styling/stacked_gradients.rs` at the fixed frame under `target/focal/before/`. Archive the centered workload and five-run performance baseline with structural counts per [performance comparison](quickstart.md#performance-comparison).

## Phase 2: Foundational evidence

- [X] T003 Register the native helper `examples/testbed/radial_focus.rs` in `examples/testbed/ui.rs` independently of the future scene. Prepare both unchanged examples and a separate centered partial-alpha control per [baseline equivalence](quickstart.md#baseline-equivalence). Retain original stops and record layer descriptions, target settings and repeat-capture inputs.
- [X] T004 Write failing `radial_focus::comparison` tests in `examples/testbed/radial_focus.rs` for [image comparison](quickstart.md#automated-image-comparison) and the [sample reference](quickstart.md#sample-reference), including off-grid alpha, known hint and extended-stop values and out-of-tolerance samples. Implement and rerun them. Expose the ignored [standalone baseline test](quickstart.md#standalone-baseline-entry-point) using the comparator, with failure status and separate machine-readable reports. Require neither the new field nor the RadialFocus scene.
- [X] T005 Invoke the [standalone baseline test](quickstart.md#standalone-baseline-entry-point) in before mode. Require one executed test, matching repeat captures of both unchanged examples, equivalence for any substitute fixture and passing partial-alpha control samples. Archive visible and pre-composite evidence under `target/focal/before/alpha/`. Record exact invocations in `specs/008-radial-gradient-focal-point/quickstart.md`. Stop on missing, unstable or failed evidence.

**Checkpoint** — T001–T005 must pass before any feature behavior changes. Missing or unstable baseline evidence stops progression. Keep the affected checks open and report the blocker.

## Phase 3: User Story 1 — Light a round button from one side (P1, MVP)

**Goal** — Shift light and opacity inside one fixed circle. **Independent acceptance** — At 1×, radius 60 and offset (−20, −10), measure the highlight, diameter and four halfway stops per SC-001/002. Lighting reads upper left.

### Tests

- [X] T006 [P] [US1] Add a failing public authoring test for the offset, constructor, default and color-space preservation in `crates/bevy_ui/src/gradients.rs` using [the contract](contracts/radial-gradient.md#authoring).
- [X] T007 [P] [US1] Add the circle extraction and vertex tests in `crates/bevy_ui_render/src/gradient.rs`, including an initially failing nonzero payload case. Cover focus, opposite rays, 50%, 100%, 125%, zero displacement, element-based percentages and noncenter anchors before T010, empty and single-stop behavior, one changed layer between two unchanged layers, vertex stride and attribute count. Preserve existing passing controls.
- [X] T008 [P] [US1] Register the opt-in RadialFocus scene in `examples/testbed/ui.rs` and connect the existing T004 comparator to its story mode. Include the opaque, half-opacity, hinted and extended-stop [reference cases](quickstart.md#sample-reference) and three-layer variant. Establish the passing centered control before binding the new offset.

### Implementation and evidence

- [X] T009 [US1] Implement [RadialGradient.focal_offset](data-model.md#authored-gradient) and constructor defaults in `crates/bevy_ui/src/gradients.rs`. Preserve reflection and conditional serialization. Update the exhaustive radial match in `crates/bevy_ui_render/src/gradient.rs` to accept the field before T010 consumes it. Rerun T006.
- [X] T010 [US1] Own the shared resolution of [RadialGradient.focal_offset](data-model.md#authored-gradient) in `crates/bevy_ui_render/src/gradient.rs` using existing position units and the full node dimensions. Apply to interior circles using [ResolvedGradient::Radial.center and ResolvedGradient::Radial.size](data-model.md#resolved-geometry). Preserve stop lengths, empty and single-stop paths, neighboring layers and safe centered fallback.
- [X] T011 [US1] Implement [UiGradientVertex.focal_offset, UiGradientVertex.g_start and UiGradientVertex.g_dir](data-model.md#regular-vertex-contract) in `crates/bevy_ui_render/src/gradient.rs` and `crates/bevy_ui_render/src/gradient.wesl`. Replace unused UV transport consistently, retain interpolated local points and preserve linear and conic behavior. Rerun T007.
- [X] T012 [US1] Bind a nonzero offset in `examples/testbed/ui.rs` after T011 while keeping the original radial distance active. Run the T004 automated asymmetric midpoint case. First confirm the submitted payload matches the requested point. Archive the failing GPU report and passing centered control in `target/focal/us1/red/`. Stop if the expected numerical failure is absent. Compilation or setup errors do not count.
- [X] T013 [US1] Only after T012, implement the [distance contract](data-model.md#distance-contract) in `crates/bevy_ui_render/src/gradient.wesl`. Preserve centered, hint, fill, alpha and beyond-rim semantics. Rerun the identical T012 assertion and archive the passing report in `target/focal/us1/green/`.
- [X] T014 [US1] Run the RadialFocus comparison mode at 1× and 2× and archive reports in `target/focal/us1/`. Measure placement, four midpoints and contour. Apply [per-sample expectations](quickstart.md#sample-reference) for half-opacity, the 0.25 hint and the 125% stop. Vary only the middle focus and compare neighboring layers per [comparison guide](quickstart.md#automated-image-comparison). Record FR-001–003 and SC-001/002 results and unmarked lighting judgment.

## Phase 4: User Story 2 — Shade an oval without distorting its outline (P1)

**Goal** — Resolve focal offsets on the full ellipse. **Independent acceptance** — A 160 × 80 ellipse with (+30, −10) reads upper right. Its extrema stay fixed. Moving the focus preserves the opaque border’s coverage under the same clip, including on reveal.

### Tests

- [X] T015 [P] [US2] Add tests in `crates/bevy_ui_render/src/gradient.rs` for unequal axes, all four automatic shapes, a displaced center, multiple segments, rounded border clipping, hidden edits, and nonradial controls. Add shader pipeline validation for all 11 color spaces with antialiasing on and off. Require successful pipeline creation for every combination.
- [X] T016 [P] [US2] Extend `examples/testbed/ui.rs` with paired background and border ellipses, a near-rim focus, rotated corners and nested clips. Run the T004 comparator against known ray samples and a matching crop with the focus hidden, then fully hide, edit and reveal.

### Implementation and evidence

- [X] T017 [US2] Apply [ResolvedGradient::Radial.size and ResolvedGradient::Radial.center](data-model.md#resolved-geometry) to elliptical and automatic shapes in `crates/bevy_ui_render/src/gradient.rs`. Preserve horizontal stop units and validate scaled distances in `crates/bevy_ui_render/src/gradient.wesl`. Rerun T015 geometry cases.
- [X] T018 [US2] Preserve [UiGradientVertex.focal_offset, UiGradientVertex.g_start and UiGradientVertex.g_dir](data-model.md#regular-vertex-contract) across clipping and every segment in `crates/bevy_ui_render/src/gradient.rs`. Ensure latest size, offset and stops reach the first revealed frame. Rerun T015–T016 including shader validation.
- [X] T019 [US2] Run the story comparator at 1× and 2× and record upper-right lighting. Verify a hidden focus changes visible colors without changing an opaque border’s coverage. Compare the first revealed crop to the same displaced control under the same clip. See the [scope decision](#focal-point-only-scope).

## Phase 5: User Story 3 — Preserve existing artwork (P1)

**Goal** — Preserve existing centered visuals, including displaced gradients, and document migration. **Independent acceptance** — Reset and zero track the current center. A 25% offset moves from 50 to 40 when width changes from 200 to 160. Both existing examples meet SC-003.

### Tests

- [X] T020 [P] [US3] Add old named RON, zero and nonzero round trips, and reflected missing-field tests in `tests/radial_gradient.rs` using the root RON dev dependency per [migration guarantees](contracts/radial-gradient.md#migration-and-compatibility). Gate RON cases on serialization and run reflection controls both with and without that feature.
- [X] T021 [P] [US3] Cover omitted, reset and explicit zero offsets, a fixed displacement while the center moves, percentage sizing, noncenter anchors, scale changes and responsive values crossing zero in `crates/bevy_ui_render/src/gradient.rs`.
- [X] T022 [P] [US3] Add controls to `examples/testbed/ui.rs` for Story 3’s two shapes and all five scenarios. Compare pre-change examples with the current output using T002–T005 and document any failures before fixes.

### Implementation and evidence

- [X] T023 [US3] Apply missing-field defaults for [RadialGradient.focal_offset](data-model.md#authored-gradient) in `crates/bevy_ui/src/gradients.rs`, document signed center offsets and inward right/bottom offsets, and rerun T020.
- [X] T024 [US3] Exercise T010’s shared resolver through moving centers, scale changes, clearing and resizing in `crates/bevy_ui_render/src/gradient.rs`. Correct only demonstrated update or invalidation defects for [RadialGradient.focal_offset](data-model.md#authored-gradient), retaining authored values through temporary zero. Rerun T021–T022 without introducing a second resolver.
- [X] T025 [US3] Document exhaustive literal and pattern edits, unchanged constructor and struct update syntax, and serialization limits in `_release-content/migration-guides/radial_gradient_focal_point.md` using the repository template. Use actual PR metadata when available.
- [X] T026 [US3] Repeat the [standalone baseline test](quickstart.md#standalone-baseline-entry-point) in after mode for both originals and the dedicated alpha control, then run the story comparison for T022. Archive matched images and pre-composite alpha under `target/focal/after/`. Record per-channel maxima, visible differences and per-axis errors for FR-004 and SC-003. Require at most one step per channel and no visible change.

## Phase 6: User Story 4 — Keep the light on the same side during resizing (P1)

**Goal** — Preserve lighting direction and restore the original offset after containment. **Independent acceptance** — At (+24, −18) use circle radius 30 and ellipse radii (40, 22.5) for contact. Complete two shrink, collapse and recovery cycles for each shape.

### Tests

- [X] T027 [P] [US4] Add failing projection and extraction tests in `crates/bevy_ui_render/src/gradient.rs` using the [precision cases](quickstart.md#precision-cases) for exact contact, strictly interior subpixel offsets, exterior ellipse corners, tiny and eccentric shapes, zero axes, invalid inputs, transformed rays and repeated layout changes without author edits.
- [X] T028 [P] [US4] Add stepped node sizing to `examples/testbed/ui.rs` for original, contact, smaller, collapsed and restored states. Run the story comparator and record the failing directional or recovery evidence over a contrasting layer.

### Implementation and evidence

- [X] T029 [US4] Implement directional containment and degenerate fallback for [ResolvedGradient::Radial.center and ResolvedGradient::Radial.size](data-model.md#resolved-geometry) in `crates/bevy_ui_render/src/gradient.rs`. Derive inset from displayed ray length and keep the original offset intact. Rerun T027.
- [X] T030 [US4] Validate finite narrowed [UiGradientVertex.focal_offset and UiGradientVertex.g_dir](data-model.md#regular-vertex-contract) in `crates/bevy_ui_render/src/gradient.rs` and safe distance evaluation in `crates/bevy_ui_render/src/gradient.wesl`. Resolve precision failures against T027 and rerun T028.
- [X] T031 [US4] Rerun the story comparator at both scales and record numerical and visible FR-005 and SC-004 evidence under `target/focal/us4/`. Require strictly interior focus within one displayed pixel at containment, no opaque holes, original collapsed appearance and recovery within one pixel after both cycles.

## Phase 7: Polish and cross-cutting concerns

- [X] T032 [P] Run candidate-only native checks (use after mode, never regenerate the before set) in `specs/008-radial-gradient-focal-point/quickstart.md`, verify the targeted tests actually ran, and check formatting and the three existing examples. Include `cargo test --example radial_gradient` for the public example from T038. Record failures and reruns.
- [X] T033 [P] Earlier WebGL2 and WebGPU smoke checks passed on Chromium. They cover the earlier revision only. Use [web compatibility](quickstart.md#web-compatibility) to verify another revision.
- [X] T034 [P] Review `crates/bevy_ui/src/gradients.rs` public documentation and `_release-content/migration-guides/radial_gradient_focal_point.md` against the approved contract and six example literals. Record any migration gaps.
- [X] T035 Compare centered and offset workloads with the original T002 harness on macOS debug using the [repeat and escalation rule](quickstart.md#performance-comparison). Record timing and structural deltas, justify offset cost and hold acceptance for unresolved regressions.
- [X] T036 Obtain independent standards and specification reviews against `.specify/memory/constitution.md` and `specs/008-radial-gradient-focal-point/spec.md`. Resolve findings with failing checks and passing reruns as applicable. Keep unverified visual or performance evidence open.
- [ ] T037 Reconcile FR-001–006 and SC-001–005 with the recorded results in `specs/008-radial-gradient-focal-point/tasks.md`. Update `specs/008-radial-gradient-focal-point/quickstart.md` with final reproducible commands. Close only verified outcomes.

- [X] T038 Add the public `examples/ui/styling/radial_gradient.rs` example and register it in `Cargo.toml` and `examples/README.md`. Show a centered reference beside a mouse-controlled highlight for both a circle and an ellipse. Explain the controls on screen. Write failing tests for center-relative pointer offsets and reset, then implement and rerun them. Run `cargo run --example radial_gradient` in macOS debug and record visual evidence that the outlines stay fixed and reset restores the default centered appearance. Preserve both existing gradient examples as regression references.

- [X] T039 Add an MDN-sized numerical reference in `examples/testbed/radial_focus.rs` with an unmarked capture and color comparisons at 1× and 2×.
- [X] T040 Add separate draggable center and focus handles in `examples/testbed/radial_editor.rs` and check independent motion.
- [X] T041 Document the AmanithVG reference and MDN geometry in `specs/008-radial-gradient-focal-point/research.md`.

## Focal point only scope

The requester limited this feature to performant focal-point support. FR-006 and SC-005 require compatibility with the same clip in pre-feature Bevy. The baseline is the implementation before focal support, not an idealized unclipped border. No changes to the common clipper, border antialiasing, single-stop rendering or centered stop ownership are required.

- Removed the radial edge-list module, GPU edge texture, fragment clipping loop, scissor handling and related testbed infrastructure. The ordinary polygon path handles every gradient. The existing shader layout still uses 148 bytes and 15 attributes.
- Rebuilt the original UI and renderer from `0a077b635` and the focal-only renderer with the same centered probe. The [comparison](research.md#scope-decision) found identical results under matching clips.
- In the current story the hidden offset changed 1,175 opaque pixels at 1× and 4,853 at 2× without changing alpha. Restoring the offset while fully hidden gave the expected artwork on the first revealed frame at both scales.
- Removing the entire endpoint guard made a displaced half-opacity sample read 191 while its centered control read 128. Restricting the guard to nonzero focal displacement produced alpha 128 at and immediately past the displaced stop. The centered path retains Bevy’s original blending rules.
- Native macOS debug Metal verification passed 17 renderer tests, seven ordinary testbed tests, two public example tests, authoring, reflection, serialization, the story and six selected GPU tests. These include the exact rim regression, 22 shader combinations and ten original image comparisons (9,216,000 pixel comparisons, zero RGBA difference). Evidence is in `target/focal/scope/` and `target/focal/after/alpha-14/`. Earlier browser results predate this change.

### T035 — Focal-only Metal comparison

Apple M1 Pro, Rust 1.97.1, debug. Five pairs of the original 64-circle benchmark alternated build order. Each run warmed up for 120 frames and measured 600 updates including GPU completion. The freshly built original from `0a077b635` had median/p95 of 12.462/14.173 ms and slowest runs of 12.749/14.954 ms. The focal-only centered build measured 12.463/14.092 ms. Both passed against the matched original. The median paired frame difference was +0.0012 ms. Five separate displaced runs measured 12.446/13.746 ms. All runs preserved 64 draw ranges, one variant, 148-byte stride and 15 attributes. Differences this small do not establish a speedup or predict release cost. See `target/focal/scope/performance.log`, `target/focal/scope/paired-*/` and `target/focal/after/performance-offset-2/`. The comparison of identical crops is recorded in `target/focal/scope/comparison.json`. T037 remains open for final review of this narrower revision. See the [validation guide](quickstart.md) for reproduction.

## Focal-point regression evidence

| Tasks | Failure or risk | Verification |
|---|---|---|
| T001–T005 | An empty screenshot or regenerated baseline could hide a regression. | The baseline at `0a077b635` uses both original scenes, a transparent control and four synthetic checks. Before-mode refuses to overwrite results. |
| T006–T014 | The original interface lacked the offset. The centered shader missed displaced midpoints by up to 10.06 px at 1× and 21.12 px at 2×. | Constructor and default follow the gradient center. Circle midpoints passed within one pixel. See `target/focal/us1/{red,green}/`. |
| T015–T019 | The original ellipse missed a midpoint by 19.25 px at 1×. | Ellipse extrema, half-distance colors, near-rim placement and fixed-crop behavior passed at both scales. The requester identified upper-left circle and upper-right ellipse lighting in the unmarked 4× capture. |
| T020–T026 | Old reflected and named RON values failed when the new field was missing. | Missing fields default to zero displacement. A fixed pre-feature fixture and round trips pass. Existing artwork matched the original examples. |
| T027–T031 | Contact initially reset the highlight to center. Fractional ellipse contact later produced white at the black rim. | Two resize cycles restore the requested offset. Metal pixel (346, 376) was black at contact, white one representable step inside and black beyond the rim. |
| T032–T038 | Public pointer and reset tests initially failed. Earlier timing and clipping experiments used a different renderer. | The two example tests pass. See the current Metal results above. No physical mouse or release-performance claim is made. |
| T039–T041 | The initial reference was empty and handle dragging did not move the center. | Synthetic drags and 7,556 / 30,172 MDN interior samples passed at 1× / 2× within one channel step. |

The full chronological record is available in this file at commit `b2133086b`. Earlier experiments with custom clipping and shared border antialiasing are outside the feature.
