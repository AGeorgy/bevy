# Tasks: Independent focal points for Bevy UI radial gradients

**Input** — [Spec](spec.md), [plan](plan.md), [research](research.md), [data model](data-model.md), [public contract](contracts/radial-gradient.md) and [validation guide](quickstart.md).

**Tests** — TDD is required for every behavior change. Record the failing assertion or diagnostic, the change and the passing rerun against the corresponding task IDs here. Keep existing passing controls. If a case already passes, record that evidence and avoid redundant changes. A compilation result alone cannot close a visual check.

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

- [ ] T006 [P] [US1] Add a failing public authoring test for the offset, constructor, default and color-space preservation in `crates/bevy_ui/src/gradients.rs` using [the contract](contracts/radial-gradient.md#authoring).
- [ ] T007 [P] [US1] Add the circle extraction and vertex tests in `crates/bevy_ui_render/src/gradient.rs`, including an initially failing nonzero payload case. Cover focus, opposite rays, 50%, 100%, 125%, zero displacement, element-based percentages and noncenter anchors before T010, empty and single-stop behavior, one changed layer between two unchanged layers, vertex stride and attribute count. Preserve existing passing controls.
- [ ] T008 [P] [US1] Register the opt-in RadialFocus scene in `examples/testbed/ui.rs` and connect the existing T004 comparator to its story mode. Include the opaque, half-opacity, hinted and extended-stop [reference cases](quickstart.md#sample-reference) and three-layer variant. Establish the passing centered control before binding the new offset.

### Implementation and evidence

- [ ] T009 [US1] Implement [RadialGradient.focal_offset](data-model.md#authored-gradient) and constructor defaults in `crates/bevy_ui/src/gradients.rs`. Preserve reflection and conditional serialization. Update the exhaustive radial match in `crates/bevy_ui_render/src/gradient.rs` to accept the field before T010 consumes it. Rerun T006.
- [ ] T010 [US1] Own the shared resolution of [RadialGradient.focal_offset](data-model.md#authored-gradient) in `crates/bevy_ui_render/src/gradient.rs` using existing position units and the full node dimensions. Apply to interior circles using [ResolvedGradient::Radial.center and ResolvedGradient::Radial.size](data-model.md#resolved-geometry). Preserve stop lengths, empty and single-stop paths, neighboring layers and safe centered fallback.
- [ ] T011 [US1] Implement [UiGradientVertex.focal_offset, UiGradientVertex.g_start and UiGradientVertex.g_dir](data-model.md#regular-vertex-contract) in `crates/bevy_ui_render/src/gradient.rs` and `crates/bevy_ui_render/src/gradient.wesl`. Replace unused UV transport consistently, retain interpolated local points and preserve linear and conic behavior. Rerun T007.
- [ ] T012 [US1] Bind a nonzero offset in `examples/testbed/ui.rs` after T011 while keeping the original radial distance active. Run the T004 automated asymmetric midpoint case. First confirm the submitted payload matches the requested point. Archive the failing GPU report and passing centered control in `target/focal/us1/red/`. Stop if the expected numerical failure is absent. Compilation or setup errors do not count.
- [ ] T013 [US1] Only after T012, implement the [distance contract](data-model.md#distance-contract) in `crates/bevy_ui_render/src/gradient.wesl`. Preserve centered, hint, fill, alpha and beyond-rim semantics. Rerun the identical T012 assertion and archive the passing report in `target/focal/us1/green/`.
- [ ] T014 [US1] Run the RadialFocus comparison mode at 1× and 2× and archive reports in `target/focal/us1/`. Measure placement, four midpoints and contour. Apply [per-sample expectations](quickstart.md#sample-reference) for half-opacity, the 0.25 hint and the 125% stop. Vary only the middle focus and compare neighboring layers per [comparison guide](quickstart.md#automated-image-comparison). Record FR-001–003 and SC-001/002 results and unmarked lighting judgment.

## Phase 4: User Story 2 — Shade an oval without distorting its outline (P1)

**Goal** — Preserve the full ellipse through clipping and border masking. **Independent acceptance** — A 160 × 80 ellipse with (+30, −10) reads upper right. Its extrema stay fixed and the exposed border matches the current unclipped crop, including first exposure.

### Tests

- [ ] T015 [P] [US2] Add tests in `crates/bevy_ui_render/src/gradient.rs` for unequal axes, all four automatic shapes, a displaced center, multiple segments, rounded border clipping, hidden edits, and nonradial controls. Add shader pipeline validation for all 11 color spaces with antialiasing on and off. Require successful pipeline creation for every combination.
- [ ] T016 [P] [US2] Extend `examples/testbed/ui.rs` with paired background and border ellipses, a near-rim focus, rotated corners and nested clips. Run the T004 comparator against known ray samples and a full reference with focus hidden, then fully hide, edit and reveal.

### Implementation and evidence

- [ ] T017 [US2] Apply [ResolvedGradient::Radial.size and ResolvedGradient::Radial.center](data-model.md#resolved-geometry) to elliptical and automatic shapes in `crates/bevy_ui_render/src/gradient.rs`. Preserve horizontal stop units and validate scaled distances in `crates/bevy_ui_render/src/gradient.wesl`. Rerun T015 geometry cases.
- [ ] T018 [US2] Preserve [UiGradientVertex.focal_offset, UiGradientVertex.g_start and UiGradientVertex.g_dir](data-model.md#regular-vertex-contract) across clipping and every segment in `crates/bevy_ui_render/src/gradient.rs`. Ensure latest size, offset and stops reach the first revealed frame. Rerun T015–T016 including shader validation.
- [ ] T019 [US2] Run the story comparator at both scales for SC-001/002 and record upper-right unmarked direction evidence in `target/focal/us2/`. Compare all retained pixels to SC-003, allow additional blending only across the clip, require zero spill into excluded regions and border openings, and archive first-reveal evidence for FR-006 and SC-005.

## Phase 5: User Story 3 — Preserve existing artwork (P1)

**Goal** — Preserve existing centered visuals, including displaced gradients, and document migration. **Independent acceptance** — Reset and zero track the current center. A 25% offset moves from 50 to 40 when width changes from 200 to 160. Both existing examples meet SC-003.

### Tests

- [ ] T020 [P] [US3] Add old named RON, zero and nonzero round trips, and reflected missing-field tests in `tests/radial_gradient.rs` using the root RON dev dependency per [migration guarantees](contracts/radial-gradient.md#migration-and-compatibility). Gate RON cases on serialization and run reflection controls both with and without that feature.
- [ ] T021 [P] [US3] Cover omitted, reset and explicit zero offsets, a fixed displacement while the center moves, percentage sizing, noncenter anchors, scale changes and responsive values crossing zero in `crates/bevy_ui_render/src/gradient.rs`.
- [ ] T022 [P] [US3] Add controls to `examples/testbed/ui.rs` for Story 3’s two shapes and all five scenarios. Compare pre-change examples with the current output using T002–T005 and document any failures before fixes.

### Implementation and evidence

- [ ] T023 [US3] Apply missing-field defaults for [RadialGradient.focal_offset](data-model.md#authored-gradient) in `crates/bevy_ui/src/gradients.rs`, document signed center offsets and inward right/bottom offsets, and rerun T020.
- [ ] T024 [US3] Exercise T010’s shared resolver through moving centers, scale changes, clearing and resizing in `crates/bevy_ui_render/src/gradient.rs`. Correct only demonstrated update or invalidation defects for [RadialGradient.focal_offset](data-model.md#authored-gradient), retaining authored values through temporary zero. Rerun T021–T022 without introducing a second resolver.
- [ ] T025 [US3] Document exhaustive literal and pattern edits, unchanged constructor and struct update syntax, and serialization limits in `_release-content/migration-guides/radial_gradient_focal_point.md` using the repository template. Use actual PR metadata when available.
- [ ] T026 [US3] Repeat the [standalone baseline test](quickstart.md#standalone-baseline-entry-point) in after mode for both originals and the dedicated alpha control, then run the story comparison for T022. Archive matched images and pre-composite alpha under `target/focal/after/`. Record per-channel maxima, visible differences and per-axis errors for FR-004 and SC-003. Require at most one step per channel and no visible change.

## Phase 6: User Story 4 — Keep the light on the same side during resizing (P1)

**Goal** — Preserve lighting direction and restore the original offset after containment. **Independent acceptance** — At (+24, −18) use circle radius 30 and ellipse radii (40, 22.5) for contact. Complete two shrink, collapse and recovery cycles for each shape.

### Tests

- [ ] T027 [P] [US4] Add failing projection and extraction tests in `crates/bevy_ui_render/src/gradient.rs` using the [precision cases](quickstart.md#precision-cases) for exact contact, strictly interior subpixel offsets, exterior ellipse corners, tiny and eccentric shapes, zero axes, invalid inputs, transformed rays and repeated layout changes without author edits.
- [ ] T028 [P] [US4] Add stepped node sizing to `examples/testbed/ui.rs` for original, contact, smaller, collapsed and restored states. Run the story comparator and record the failing directional or recovery evidence over a contrasting layer.

### Implementation and evidence

- [ ] T029 [US4] Implement directional containment and degenerate fallback for [ResolvedGradient::Radial.center and ResolvedGradient::Radial.size](data-model.md#resolved-geometry) in `crates/bevy_ui_render/src/gradient.rs`. Derive inset from displayed ray length and keep the original offset intact. Rerun T027.
- [ ] T030 [US4] Validate finite narrowed [UiGradientVertex.focal_offset and UiGradientVertex.g_dir](data-model.md#regular-vertex-contract) in `crates/bevy_ui_render/src/gradient.rs` and safe distance evaluation in `crates/bevy_ui_render/src/gradient.wesl`. Resolve precision failures against T027 and rerun T028.
- [ ] T031 [US4] Rerun the story comparator at both scales and record numerical and visible FR-005 and SC-004 evidence under `target/focal/us4/`. Require strictly interior focus within one displayed pixel at containment, no opaque holes, original collapsed appearance and recovery within one pixel after both cycles.

## Phase 7: Polish and cross-cutting concerns

- [ ] T032 [P] Run candidate-only native checks (use after mode, never regenerate the before set) in `specs/008-radial-gradient-focal-point/quickstart.md`, verify the targeted tests actually ran, and check formatting and the three existing examples. Include `cargo test --example radial_gradient` for the public example from T038. Record failures and reruns.
- [ ] T033 [P] Run both Wasm checks and both browser smoke cases for `examples/testbed/ui.rs` per [web compatibility](quickstart.md#web-compatibility). Archive backend identity, shader diagnostics and captures under `target/focal/web/`. Leave unavailable backends open.
- [ ] T034 [P] Review `crates/bevy_ui/src/gradients.rs` public documentation and `_release-content/migration-guides/radial_gradient_focal_point.md` against the approved contract and six example literals. Record any migration gaps.
- [ ] T035 Compare centered and offset workloads with T002 under `target/focal/performance/` using the [repeat and escalation rule](quickstart.md#performance-comparison). Record timing and structural deltas, justify offset cost and hold acceptance for unresolved regressions.
- [ ] T036 Obtain independent standards and specification reviews against `.specify/memory/constitution.md` and `specs/008-radial-gradient-focal-point/spec.md`. Resolve findings with failing checks and passing reruns as applicable. Keep unverified visual or performance evidence open.
- [ ] T037 Reconcile FR-001–006 and SC-001–005 with the recorded results in `specs/008-radial-gradient-focal-point/tasks.md`. Update `specs/008-radial-gradient-focal-point/quickstart.md` with final reproducible commands. Close only verified outcomes.

- [ ] T038 Add the public `examples/ui/styling/radial_gradient.rs` example and register it in `Cargo.toml` and `examples/README.md`. Show a centered reference beside a mouse-controlled highlight for both a circle and an ellipse. Explain the controls on screen. Write failing tests for center-relative pointer offsets and reset, then implement and rerun them. Run `cargo run --example radial_gradient` in macOS debug and record visual evidence that the outlines stay fixed and reset restores the default centered appearance. Preserve both existing gradient examples as regression references.

## Dependencies and execution order

T038 was added after numbering. Run it after T031 and before T032 so the public example is included in final checks and review.

Setup → foundational evidence → US1 → US2 → US3 → US4 → final review. All stories are P1. US1 supplies shared authoring and transport. US2 adds ellipse coverage for the two-shape acceptance checks in US3 and US4. US4 depends on the responsive resolution exercised in US3. Complete one story at a time because they share renderer files.

### Parallel examples

| Phase | Independent work within the phase |
|---|---|
| US1 | T006 authoring, T007 geometry and T008 reference scene |
| US2 | T015 renderer assertions and T016 clipped scene |
| US3 | T020 persistence, T021 placement and T022 comparison controls |
| US4 | T027 containment cases and T028 stepped scene |
| Polish | T032 native checks, T033 web checks and T034 read-only documentation review |

Coordinate shared builds after parallel file edits. Isolate each red test so another unfinished test cannot mask the intended failure.

## Implementation strategy

Demonstrate US1 as the first vertical slice after preserving the original evidence. Run each subsequent story’s independent acceptance checks and rerun previous controls. The MVP demonstrates circular placement only. Delivery requires all four stories and the final checks.

## Notes

Use the [validation guide](quickstart.md) for all measurements. Incorrect light direction fails. Uncertain perception requires independent reassessment. Keep visual gaps open when only CPU or shader checks are available. Checklist approval covers requirements quality only.

## Baseline execution record

**T001** — Started at 96a9b3e05 on macOS 27.2.1, Apple M1 Pro, Metal 4, Retina 3024 × 1964. User restricted this pass to macOS debug. Rust/Cargo 1.97.1 aarch64-apple-darwin with --offline --locked after resolving cached versions. All four initial filtered test commands selected zero tests. Unfiltered cargo test -p bevy_ui --lib passed 86/86 and -p bevy_ui_render --lib passed 5/5. All three examples passed cargo check. Rustfmt 1.8 on default Rust 1.94 reported a pre-existing import order diff in crates/bevy_asset/src/io/embedded/mod.rs:436. cargo +nightly fmt --all -- --check passed with rustfmt 1.9. Rust 1.97.1 has no rustfmt component here. Logs in target/focal/before/locked1.log through locked6.log, bevy_ui.log, bevy_ui_render.log and fmt-nightly.log.

**T002** — macOS debug only per user scope. The native test harness reuses both original scene registrations at frame 100, 16 ms ticks, 1280 × 720, 1×, Rgba8UnormSrgb on Apple M1 Pro Metal. Rejected blank initial captures (no default offscreen UI camera). Added the camera marker and nonempty layout/image guards. Inspected both successful PNGs in target/focal/before/visible/. The centered_performance test measured 64 circles on a 512 × 512 uncapped offscreen target, 120 warm-up + 600 measured frames per run. Median/p95 ms: 11.5767/12.2981, 11.8324/13.0006, 11.7284/12.9090, 11.6693/12.5198, 11.5618/12.3532. Stable 64 prepared UI phase draws with separate batch ranges, one variant, 148-byte stride and 15 attributes. See target/focal/before/performance/report.json. These are CPU wall times including GPU completion, not release timings or hardware draw counters.

**T003** — Native test-only module in examples/testbed/radial_focus.rs registered early for T002 to share the same target and setup. Original scenes use their own setup functions and unchanged stops. Transparent captures clear only the camera and solid underlay. The independent 240 × 240 control uses radius 60 and alpha 1 / 0.5 / 1. cargo test --example testbed_ui --no-run passed. Metadata includes node sizes, transforms, clips, layer descriptions and target settings.

**T004** — Four synthetic tests failed on the missing comparison implementations and passed on rerun (target/focal/before/comparison-red.log and comparison-green.log). Cases include off-grid opacity, hint and 125% extension, per-axis position tolerance, two-step deviations, holes and spills. The standalone ignored baseline_equivalence test uses the same scene factories as the examples and does not need a focal field or RadialFocus scene.

**T005** — BEVY_RADIAL_BASELINE=before cargo +1.97.1 test --locked --offline --example testbed_ui radial_focus::baseline_equivalence -- --exact --ignored --nocapture ran one test and passed. Under target/focal/before/alpha/{run1,run2}/, four visible comparisons against T002 and three transparent repeat comparisons covered 6,451,200 pixels with maximum RGBA error [0,0,0,0]. Both controls had maximum alpha error 0 with 2,828 partial-alpha samples inside the midpoint and 8,452 outside it. Layout and layer descriptions matched for all captures. See target/focal/baseline_equivalence.log and per-scene JSON. Debug-only checkpoint passed. Preserve before evidence locally for T026. No gradient behavior changes.
