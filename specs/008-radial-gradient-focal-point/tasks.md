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
- [X] T033 [P] Run both Wasm checks and both browser smoke cases for `examples/testbed/ui.rs` per [web compatibility](quickstart.md#web-compatibility). Archive backend identity, shader diagnostics and captures under `target/focal/web/`. Leave unavailable backends open.
- [X] T034 [P] Review `crates/bevy_ui/src/gradients.rs` public documentation and `_release-content/migration-guides/radial_gradient_focal_point.md` against the approved contract and six example literals. Record any migration gaps.
- [X] T035 Compare centered and offset workloads with the original T002 harness on macOS debug using the [repeat and escalation rule](quickstart.md#performance-comparison). Record timing and structural deltas, justify offset cost and hold acceptance for unresolved regressions.
- [X] T036 Obtain independent standards and specification reviews against `.specify/memory/constitution.md` and `specs/008-radial-gradient-focal-point/spec.md`. Resolve findings with failing checks and passing reruns as applicable. Keep unverified visual or performance evidence open.
- [ ] T037 Reconcile FR-001–006 and SC-001–005 with the recorded results in `specs/008-radial-gradient-focal-point/tasks.md`. Update `specs/008-radial-gradient-focal-point/quickstart.md` with final reproducible commands. Close only verified outcomes.

- [X] T038 Add the public `examples/ui/styling/radial_gradient.rs` example and register it in `Cargo.toml` and `examples/README.md`. Show a centered reference beside a mouse-controlled highlight for both a circle and an ellipse. Explain the controls on screen. Write failing tests for center-relative pointer offsets and reset, then implement and rerun them. Run `cargo run --example radial_gradient` in macOS debug and record visual evidence that the outlines stay fixed and reset restores the default centered appearance. Preserve both existing gradient examples as regression references.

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

## Focal point only scope

The requester limited this feature to performant focal-point support. FR-006 and SC-005 require compatibility with the same clip in pre-feature Bevy. The baseline is the implementation before focal support, not an idealized unclipped border. No changes to the common clipper, border antialiasing, single-stop rendering or centered stop ownership are required.

- Removed the radial edge-list module, GPU edge texture, fragment clipping loop, scissor handling and related testbed infrastructure. The ordinary polygon path handles every gradient. The existing shader layout still uses 148 bytes and 15 attributes.
- Rebuilt the original UI and renderer from `0a077b635` and the focal-only renderer with the same centered probe. The [comparison](research.md#scope-decision) found identical results under matching clips.
- In the current story the hidden offset changed 1,175 opaque pixels at 1× and 4,853 at 2× without changing alpha. Restoring the offset while fully hidden gave the expected artwork on the first revealed frame at both scales.
- Removing the entire endpoint guard made a displaced half-opacity sample read 191 while its centered control read 128. Restricting the guard to nonzero focal displacement produced alpha 128 at and immediately past the displaced stop. The centered path retains Bevy’s original blending rules.
- Native macOS debug Metal verification passed 17 renderer tests, seven ordinary testbed tests, two public example tests, authoring, reflection, serialization, the story and six selected GPU tests. These include the exact rim regression, 22 shader combinations and ten original image comparisons (9,216,000 pixel comparisons, zero RGBA difference). Evidence is in `target/focal/scope/` and `target/focal/after/alpha-14/`. Earlier browser results predate this change.

### T035 — Focal-only Metal comparison

Apple M1 Pro, Rust 1.97.1, debug. Five pairs of the original 64-circle benchmark alternated build order. Each run warmed up for 120 frames and measured 600 updates including GPU completion. The freshly built original from `0a077b635` had median/p95 of 12.462/14.173 ms and slowest runs of 12.749/14.954 ms. The focal-only centered build measured 12.463/14.092 ms. Both passed against the matched original. The median paired frame difference was +0.0012 ms. Five separate displaced runs measured 12.446/13.746 ms. All runs preserved 64 draw ranges, one variant, 148-byte stride and 15 attributes. Differences this small do not establish a speedup or predict release cost. See `target/focal/scope/performance.log`, `target/focal/scope/paired-*/` and `target/focal/after/performance-offset-2/`. The comparison of identical crops is recorded in `target/focal/scope/comparison.json`. T037 remains open for final review of this narrower revision.

## Historical implementation evidence

The records below describe earlier revisions. They preserve the investigation history. Clipping-specific fixes, fixtures and acceptance decisions below are superseded by the focal-point-only scope above. Use the current [quickstart](quickstart.md) for executable checks.

## Baseline execution record

**T001** — Started at 96a9b3e05 on macOS 27.2.1, Apple M1 Pro, Metal 4, Retina 3024 × 1964. User restricted this pass to macOS debug. Rust/Cargo 1.97.1 aarch64-apple-darwin with --offline --locked after resolving cached versions. All four initial filtered test commands selected zero tests. Unfiltered cargo test -p bevy_ui --lib passed 86/86 and -p bevy_ui_render --lib passed 5/5. All three examples passed cargo check. Rustfmt 1.8 on default Rust 1.94 reported a pre-existing import order diff in crates/bevy_asset/src/io/embedded/mod.rs:436. cargo +nightly fmt --all -- --check passed with rustfmt 1.9. Rust 1.97.1 has no rustfmt component here. Logs in target/focal/before/locked1.log through locked6.log, bevy_ui.log, bevy_ui_render.log and fmt-nightly.log.

**T002** — macOS debug only per user scope. The native test harness reuses both original scene registrations at frame 100, 16 ms ticks, 1280 × 720, 1×, Rgba8UnormSrgb on Apple M1 Pro Metal. Rejected blank initial captures (no default offscreen UI camera). Added the camera marker and nonempty layout/image guards. Inspected both successful PNGs in target/focal/before/visible/. The centered_performance test measured 64 circles on a 512 × 512 uncapped offscreen target, 120 warm-up + 600 measured frames per run. Median/p95 ms: 11.5767/12.2981, 11.8324/13.0006, 11.7284/12.9090, 11.6693/12.5198, 11.5618/12.3532. Stable 64 prepared UI phase draws with separate batch ranges, one variant, 148-byte stride and 15 attributes. See target/focal/before/performance/report.json. These are CPU wall times including GPU completion, not release timings or hardware draw counters.

**T003** — Native test-only module in examples/testbed/radial_focus.rs registered early for T002 to share the same target and setup. Original scenes use their own setup functions and unchanged stops. Transparent captures clear only the camera and solid underlay. The independent 240 × 240 control uses radius 60 and alpha 1 / 0.5 / 1. cargo test --example testbed_ui --no-run passed. Metadata includes node sizes, transforms, clips, layer descriptions and target settings.

**T004** — Four synthetic tests failed on the missing comparison implementations and passed on rerun (target/focal/before/comparison-red.log and comparison-green.log). Cases include off-grid opacity, hint and 125% extension, per-axis position tolerance, two-step deviations, holes and spills. The standalone ignored baseline_equivalence test uses the same scene factories as the examples and does not need a focal field or RadialFocus scene.

**T005** — BEVY_RADIAL_BASELINE=before cargo +1.97.1 test --locked --offline --example testbed_ui radial_focus::baseline_equivalence -- --exact --ignored --nocapture ran one test and passed. Under target/focal/before/alpha/{run1,run2}/, four visible comparisons against T002 and three transparent repeat comparisons covered 6,451,200 pixels with maximum RGBA error [0,0,0,0]. Both controls had maximum alpha error 0 with 2,828 partial-alpha samples inside the midpoint and 8,452 outside it. Layout and layer descriptions matched for all captures. See target/focal/baseline_equivalence.log and per-scene JSON. Debug-only checkpoint passed. Preserve before evidence locally for T026. No gradient behavior changes.

**T006** — Public authoring test failed with E0609 for the missing focal_offset field. Evidence under target/focal/logs/author-red.log.

**T008** — RadialFocus scene registered with five variants. Fixed a blank 2× capture by preserving the full render target scale. Centered controls passed at 1× and 2× (maximum 0.25 px midpoint error), target/focal/us1/center2/.

**T009** — cargo test -p bevy_ui --lib radial_gradient_authoring passed with zero defaults and color-space preservation (author-green.log).

**T010, T011, T012** — Offset and vertex payload tests went from (30,10) instead of (10,0) to 2/2 passing (payload-red.log, payload-green.log). T012 Metal run confirmed uploaded start (−20,−10), normalized offset (−1/3,−1/6) and coefficient 31/36 at 1×. Old shader displaced the rim and missed midpoints by up to 10.06 px at 1× and 21.12 px at 2×. Both centered controls passed. See target/focal/us1/red/ and logs/us1-red.log.

**T013** — Same Metal cases passed after focal_distance. Displaced midpoint maxima 0.189/0.199 px at 1×/2×, outline unchanged. See target/focal/us1/green/. Unmarked circle reads upper left on inspection.

**T007, T014** — Final circle tests including stride, attributes, layers, anchors, empty and single stops passed 2/2 (circle-final.log). Metal measurements in target/focal/us1/samples2/ passed at 1× and 2× with zero alpha, hint and 125% stop error. An initial exact equality comparison between translated neighboring layers differed by one step. Reran using the approved one-step tolerance, maximum errors 1 and 0 respectively.

**T015, T016, T017** — ClosestCorner failed with center (10,−5) in place of (40,−15). The original ellipse missed a midpoint by 19.25 px at 1×. Enabling unequal radii passed all four Rust gradient cases, and all 22 Metal pipeline combinations compiled (logs/ellipse-red.log, ellipse-green.log, all_gradient_pipelines.log). Ellipse error now ≤0.191 px. First 2× translated border comparison exceeded one channel step, follow-up required.

**T018–T019 initial failure (resolved below)** — Native macOS debug, Apple M1 Pro Metal, Rust 1.97.1. Reproduce in a new evidence directory with `BEVY_RADIAL_FOCUS_CHECK=1 BEVY_RADIAL_STAGE=us2/recheck cargo +1.97.1 run --offline --locked --example testbed_ui -- RadialFocus`. See target/focal/logs/us2-same-position.log and target/focal/us2/same-position/. Same node, same location, 15° rounded border, nested clip. At 1× all comparisons passed. At 2× no spill, but before hiding the blue byte at (214,286) differed 23→21 and the comparator also flagged alpha 0→1 at (95,281). On first reveal green at (199,178) differed 16→18. The two-step differences exceed SC-003. The one-step alpha case needs classification against the geometric mask. Recomputing vertex-local points by inverse transform reproduced the same errors (us2-reproject.log), so that experiment was removed. No threshold change. Unmarked ellipse appears lit from upper right. All nine bevy_ui_render library tests passed and nightly formatting passed. This run stopped at T018.

**T018, T019** — Resolved the earlier failure. At 2× and with smoothing off even the centered control lost pixel (186,279) during polygon clipping. Keep the original triangles for rotated radial nodes under integer, translation-only clips and scissor in camera viewport coordinates. Other clips retain polygon clipping. The new viewport test failed before the helper and all 10 library tests now pass. Metal 1× and 2×, with both smoothing settings and both focus modes, passed with no spill. The 2× initial and first-reveal counts were 10,114 and 10,137. Upper-right ellipse observed. All 22 pipelines passed. Evidence in target/focal/us2/scissor/ and logs/us2-{diagnose,scissor}.log. No tolerance changes.

## Approved article follow-up

- [X] T041 Document the AmanithVG reference and MDN geometry in `specs/008-radial-gradient-focal-point/research.md`.
- [X] T039 Add an MDN-sized numerical reference in `examples/testbed/radial_focus.rs` with an unmarked capture and color comparisons at 1× and 2×.
- [X] T040 Add separate draggable center and focus handles in `examples/testbed/radial_editor.rs` and check independent motion.

**T039, T040** — Empty reference failed with 210 channel steps at 1× and the unimplemented drag returned (0,0) instead of (30,10). After implementation, 7,556 and 30,172 MDN interior samples passed at 1× and 2×, respectively, maximum error 1. Simulated PointerDrag events changed center, then offset, and the GPU image at both scales. See target/focal/mdn/ and logs/{mdn,drag}-{red,green}.log. Physical pointer input has not been manually verified.

**T020, T021, T022, T023, T025** — Old reflected input returned None and RON raised MissingStructField before adding field defaults. Reruns passed 1/1 without serialize and 2/2 with serialize. Fixed, percentage, noncenter and zero-crossing resolver tests passed without an additional resolver. T022 pre-fix comparison of original scenes was byte-identical. Added keyboard modes and a migration draft. PR metadata remains empty until a PR exists. See logs/compat-red2.log, ron-red.log, compat-green.log, ron-green.log, placement-initial.log and us3-pre.log under target/focal/.

**T024, T026** — 32 placement measurements passed at 1×/2× (≤0.5 px per axis). No second resolver needed. T026 macOS Metal captures and controls in target/focal/after/alpha-1/ matched the original visible and transparent baselines, all channel maxima 0. See target/focal/us3/placement/ and logs/us3-after.log.

**T027, T028, T029, T030, T031** — Before projection both containment tests failed and the rendered highlight jumped to center at contact (logs/resize-red.log and us4-red.log). After projection 8/8 Rust gradient cases passed, including large displaced centers and very eccentric ellipses. Two layout-only cycles at 1× and 2× passed all 32 image measurements (worst per-axis errors 0.7/0.9 pixels, zero holes). Collapsed output matched no offset. See target/focal/us4/layout-only/ and logs/us4-layout-only.log. The effective point is rounded once, with a representable step inward only if rounding crosses the rim; derive the normalized payload and coefficient from that same point.

**T038, T032, T034** — Public example tests went from 2 failed to 2 passed. cargo run --example radial_gradient with temporary synthetic cursor, mouse and R events produced target/focal/public/{40,90,140}.png. Shapes retained their bounds and frame 140 matched frame 40 byte for byte. Removed the input driver and reran the example tests and check. Native debug final runs under target/focal/logs/verified1.log through verified8.log passed (87 UI, 13 renderer, 5 testbed, both integration configurations, serialization-filtered checks and 2 public example tests). Nightly formatting and git diff --check passed. All 22 pipelines, MDN and repeat captures passed in final-*.log. Six original literals use struct updates. The migration guide covers exhaustive construction and matching. Add PR metadata once available.

## Verification status

- T033 — Passed both web backends in the requested follow-up. The earlier macOS debug restriction applied to the initial implementation pass.
- T035 — Accepted for macOS debug on 2026-12-12. Five-run medians of frame median / p95 in ms from target/focal/ were 11.6693 / 12.5198 (before/performance), 12.3690 / 14.3021 (after/performance), 12.0020 / 13.4007 (after/performance-1 repeat) and 12.1186 / 13.8278 (after/performance-offset). Both centered runs exceed the original upper bounds 11.8324 / 13.0006. Structure matched in every run. The same saved reference was used for both comparisons. Fresh paired comparison completed below. The workload does not exercise scissoring. No release claims.
- T036 — Both independent reviews completed and findings rechecked. See the acceptance record below. Manual physical device input remains unverified.

### T035 — Alternating debug measurements, 2026-12-12

On Apple M1 Pro Metal, both five-pair orders (original then current, current then original) passed the centered timing rule. Commit `0a077b635` and the current three UI/renderer changes used the same harness, lockfile and Rust 1.97.1 debug profile. All 20 runs had 120 warm-up and 600 measured frames. Median paired frame difference was +0.031 ms, range −0.423 to +0.229 ms. The original itself now measured 12.237 ms versus the saved 11.669 ms. All structural counts matched. The device wait increased in all ten pairs, median +0.039 ms.

CPU preparation measured 0.305 ms in both versions. Keeping the same CPU code and vertex interface while removing the focal branch in a diagnostic shader reduced median paired wait by 0.052 ms at 512² over twelve 50-frame blocks. Rapid prewarmed switches gave 0.027, 0.184 and 0.483 ms at 512², 1024² and 2048² respectively. This identifies a pixel-dependent shader cost even with zero displacement. Device wait includes synchronization and is not a GPU timestamp. The 64-circle benchmark does not exercise scissoring. The paired results do not reproduce the earlier 2.85% whole-frame slowdown consistently. See local `target/focal/interleaved/report.md` and the raw captures there. No production changes or new pipeline variants were applied.

### T035 — Isolated specialization experiment, 2026-12-12

The macOS debug prototype selected a centered shader for zero-offset radial draws. In five warmed 600-frame pairs at 512² it saved a median 0.048 ms per frame (0.032 ms less device wait). Two additional runs of 120 rapid pairs per case at 512² and 2048² showed no consistent gain for homogeneous or grouped draws. Alternating 32 centered and 32 displaced circles caused 63 pipeline changes and cost +1.355 / +1.712 ms respectively, largely before the blocking wait. The 64 draw ranges and vertex layout were unchanged. All 17 capture pairs were byte-identical and all 44 specialized combinations compiled for the tested format. See local `target/focal/specialization/report.md`. The requester chose to retain the shared pipeline. The specialization prototype remained isolated.

### T035 — Single-pipeline simplification

The requester chose to retain one shared pipeline. Tested five shader alternatives with the same CPU path and unchanged visual tolerances. The selected shared displacement and squared length avoid duplicate radial setup. In 12 paired blocks at 512² the median centered difference was −0.025 ms. In five longer pairs of 600 measured frames after 120 warm-ups the paired difference was +0.029 ms, with a +0.001 ms change in completion wait. The simpler shader matched all sampled images exactly and passed the existing timing bounds. No reliable centered speedup is established.

Moving the focus calculation into extraction improved static gradient preparation but shifted work to changing gradients. Kept the calculation in preparation and reused its normalization, avoiding square roots for interior offsets. The debug microbenchmark matched all 24,576 payloads and reduced median helper time from 86.6 to 69.4 ns for interior offsets and 197.8 to 185.0 ns for constrained offsets. These changes do not address the previously observed GPU cost for zero offsets.

All 13 renderer tests, 22 Metal pipeline combinations, MDN checks, baseline RGBA comparisons, clipping, placement and recovery checks passed after the changes. See local `target/focal/single-pipeline/method.md`, `long.txt`, `cpu.txt` and `native/`. No release or web results. The requester accepted these macOS debug results on 2026-12-12, including the measured shader overhead. Keep the simplified shared shader and CPU improvements.

## Final review and acceptance — 2026-12-12

### T033 — Browser evidence

Rust 1.97.1 and wasm-bindgen 0.2.128. The separate WebGL2 and WebGPU checks, debug builds and Chromium 151.0.7922.34 smoke runs passed. Adapter evidence confirms ANGLE Metal on Apple M1 Pro for WebGL2 and Apple metal-3, non-fallback BrowserWebGpu for WebGPU. The first time-based WebGPU scene cycle reached only 13 of 15 transitions. The corrected driver waits for frame boundaries and verifies 15 transitions. On both backends the three highlight locations were within 0.5 px per axis. The retained band had 2,583 painted pixels, zero mismatches and zero spill. C showed the full band, hid it and restored the original crop. No pipeline or shader errors. HTTP 404s were confined to optional asset .meta probes. Local logs, captures and measurements are under `target/focal/web/{webgl2,webgpu}/`. These checks cover Chromium on this Mac.

### T036 — Independent standards and specification reviews

Two reviewers checked the feature against the shared Spec Kit base through 92fa00700 and independently rechecked the fixes. No remaining findings in the tested cases.

- Standards: Reopened and then closed T014 and T019 after replacing quarter-step midpoint estimates and blue-channel bounds. The revised tool interpolates linear reference colors from actual pixel centers, captures the rim separately and checks border geometry independently. Reports now include failure counts and the first offending coordinate. The missing C control failed at width 110 instead of 240 and passed after adding labeled controls. Named modes, shared peak detection, the common position resolver and split unit tests address the four maintainability observations.
- Spec: A pixel exactly on a translucent radial stop received both adjacent segments (alpha 191 instead of 128). The next segment now owns a shared radial endpoint. The exact-stop Metal regression passed within one step. Additional tests cover a 0.3-unit parent translation and a 12-degree parent rotation at both scales. See `target/focal/logs/review-stop-{red,green}.log`, `review-clip-{red,green}.log` and `final-masks.log`.
- Final reruns: 87 UI library tests, 15 renderer library tests, six ordinary testbed tests, two public example tests and both integration configurations passed. All four example checks, nightly formatting, 22 Metal shader combinations, MDN and the frame-100 compatibility comparisons passed. The existing macOS linker warning about compact unwind offsets remains. The previous timing acceptance is unchanged. No new release timing claim.

### T037 — Traceability

| Outcomes | Evidence and result |
|---|---|
| FR-001, FR-004, SC-001 | In `target/focal/review/final-masks/`, placement-1/2.json cover 32 centered, reset, moved and responsive positions within 0.5 px per axis. Independent contour captures show unchanged circle and ellipse extrema at 1× and 2×. |
| FR-002, FR-003 | The two sample reports show zero maximum error for alpha, hint and 125% extension. Isolated neighbors differ by at most one step. The pixel-aligned shared endpoint now passes. |
| FR-005, SC-004 | Both resize reports cover two layout-only cycles, 32 positions with no holes and at most 0.9 px per-axis error. The collapsed comparison and numeric containment tests passed. |
| FR-006, SC-005 | Both border reports cover 18 cases including the transformed clip and first revealed frame, with zero spill, mask violations or retained mismatches. Maximum retained difference was one channel step. |
| SC-002 | Maximum midpoint error 0.171 displayed pixels across both reference shapes at both scales. After requesting a clearer image, the requester identified the circle as upper left and the ellipse as upper right in the unmarked 4× Metal capture (`target/focal/review/lighting.png`). Both directions passed. |
| SC-003 | Ten original-scene and control comparisons in `target/focal/after/alpha-4/` covered 9,216,000 pixel comparisons. All RGBA differences were zero. |

T037 closed on 2026-12-12. FR-001–006 and SC-001–005 are covered by the results above. The corrected per-scale reports and original unmarked images are under `target/focal/review/final-masks/`. The quickstart includes the separate web builds, scene controls, exact-stop regression and large unmarked comparison. Browser smoke results apply to the tested Chromium backends. The physical mouse and release timing were outside this verification pass.

## Whole-feature review follow-up

Native macOS debug, Metal, Rust 1.97.1. The original acceptance limits still apply.

| Finding | Regression evidence and resolution |
| --- | --- |
| F1 | The radius-41 test failed to inset (9, 40). Comparing squared distances before division now preserves the half-pixel inset on the circle and stretched ellipse while leaving the adjacent interior value unchanged. All 16 renderer tests passed. |
| F2 | A sample at 30 with stops at −100, the float immediately below 30, and 60 produced alpha 192. Comparing the distance against the interval end directly gave 128. Exact centered and displaced samples stayed at 128. |
| F3 | A fully enclosing scaled ancestor disabled the pixel-aligned crop. Across 18 border cases, the red run in `target/focal/review/fixes-red/` had 11 retained mismatches including a missing opaque pixel at 2×. Skipping transformed clips that contain the entire quad reduced mismatches to zero with zero spill and zero mask errors. Effective rotated and fractional cuts still use polygon clipping. |
| S1 | Ran the corrected quickstart command against the RadialFocus testbed. Both scales passed under `target/focal/review/native/`. |
| S2 | The migration guide and contract explain the single blend at translucent stops, including centered gradients. The GPU regression covers both default and displaced focus. |
| S3 | Baseline, story, editor and lighting captures share camera target and clear-color setup. |
| S4 | Geometry checks use typed measurements and serialize the existing report fields. All 18 story files matched `target/focal/review/final-masks/` byte for byte. |

Ten comparisons in `target/focal/after/alpha-5/` found zero RGBA differences across 9,216,000 pixels. The MDN editor checks, 22 pipeline combinations and 4× lighting capture passed. The example tests, gradient UI test, serialization and reflection tests, four example checks, nightly formatting and whitespace checks passed. This follow-up did not repeat browser or performance runs.

## Second whole-feature review follow-up

Native macOS debug, Metal, Rust 1.97.1. The identifiers below refer to the second review.

| Finding | Failure and verification |
| --- | --- |
| F1 | The new scaled-scissor unit test returned no rectangle. The permanent 55-unit scaled crop reproduced eight retained mismatches at 2× in `target/focal/review/scaled-red/`, including alpha 255 falling to zero at (186, 279). Mapping both endpoints back to world coordinates before intersection passed the nonuniform, reflected, nested and fractional cases. All 26 border cases in `target/focal/review/scaled-green/` had zero retained mismatches, mask errors or spill. All eight scaled comparisons matched exactly. |
| F2 | The previous opacity-only check accepted a misplaced highlight. The new negative test rejects centered, mirrored and missing-transition samples. On Metal the near-rim peaks were (−0.5, −38.5) and (−0.5, −77.5) in physical pixels relative to the center at 1× and 2×. All six short-side pixel samples matched the independent ray reference exactly, with no holes. See `target/focal/logs/scaled-green.log`. |
| S1 | Shared screenshot requests and polling preserve baseline metadata collection on the requested frame. |
| S2 | ReferenceScene enumerates the two examples and the control with stable filenames. |
| S3 | StoryCapture groups the target, scale and report directory. All 16 story files outside the two expanded border reports matched the previous native run byte for byte. |

All 17 renderer and seven ordinary testbed tests passed. The ten comparisons in `target/focal/after/alpha-6/` covered 9,216,000 pixels with zero channel differences. The MDN editor checks, all 22 pipelines, lighting capture and three opacity samples passed, along with authoring, example, serialization, reflection, formatting and whitespace checks. Browser and performance checks were not repeated.

## Third review — clipping investigation

The [full-quad experiment](research.md#full-quad-clipping-experiment--2026-12-12) reopened FR-006 and SC-005. The approved per-draw edge list below supersedes the earlier scissor workaround.

- [X] S1 and S2 — Centralize RGBA conversion in StoryCapture and name the clip geometry in the border checks. Seven ordinary testbed tests and nightly formatting passed. All 18 files in `target/focal/review/capture-cleanup/` matched `scaled-green/` byte for byte.
- [X] F1 — Enclosing fractional ancestors contribute no cutting edges. The retained pixel at (186, 279) survived the aligned crop at 2×.
- [X] F2 — Keep single-stop radial fills on the radial coverage path. One and two white stops both match their full borders.
- [X] F3 — Preserve full radial quads and evaluate ancestor half-planes in local coordinates. The permanent comparator exercises 13 transformed cuts with both hard and smoothed edges per scale.

### Per-draw clipping verification

- The expanded story failed before the change. The 80 cases in `target/focal/review/edges-red/` had 19 failed comparisons and 25 retained-pixel mismatches, including complete opacity loss. All 80 passed in `target/focal/review/edges-bounded/` with zero retained channel differences, spill or mask errors at 1× and 2×. The same run exercised first reveal, placement, resize and stop progression.
- The eight-edge Metal test checked all 25,600 pixel centers against an analytic octagon. The CPU test compared 32 planes under reflection and nonuniform scale with ancestor membership. All 18 renderer tests, including the viewport scissor check, and seven ordinary testbed tests passed.
- Ten comparisons in `target/focal/after/alpha-8/` found zero RGBA differences across 9,216,000 pixels. The MDN editor checks, 22 pipeline combinations, lighting capture and three opacity samples passed. Authoring, example, serialization, reflection and formatting checks passed.
- Headless Chromium 151.0.7922.34 on macOS used ANGLE Metal WebGL2 and Apple Metal WebGPU. Both produced identical scene captures with 2,583 painted crop pixels, zero retained differences and zero spill. The full view added 3,183 right-side pixels, hiding cleared both sides, and restoration matched the original crop. The optional asset metadata requests returned 404 as in the earlier runs. No shader or pipeline failures occurred. These are browser smoke checks. The expanded 80-case matrix and nested test ran on Metal. Evidence under `target/focal/edges/{webgl2,webgpu}/`.

### Clipping cost and T035 recheck

The [edge-list comparison](research.md#per-draw-edge-list--follow-up) includes unclipped, aligned, fractional, rotated and overdraw workloads. The conservative scissor reduced the narrow-opening median by 0.56 ms against the unbounded list. It preserved every byte in the 18 story files. All regular gradient configurations retain 148 bytes per vertex and 15 attributes. The shared texture is an additional binding.

The 64-circle timing check used the original 120 warm-up frames and 600 measured frames per run. Five-run median and p95 in milliseconds were 12.493 / 13.573 centered, 12.459 / 13.645 centered repeat and 12.513 / 13.638 displaced. Both centered passes exceeded the historical 11.832 / 13.001 upper bounds. See `target/focal/after/performance-2/`, `performance-3/` and `performance-offset-1/` in the same directory.

Five fresh pairs alternated the order of the original UI and renderer from `0a077b635` and the bounded edge-list implementation. Both used the same original 64-circle harness and lockfile, Rust 1.97.1 and Apple M1 Pro Metal, in separate debug executables. All ten runs matched the original structure. The original median itself increased to 12.472 ms. The candidate median was 12.560 ms, 0.007 ms above the slowest original median (12.553 ms). The candidate was slower in all five pairs, with a median paired difference of +0.084 ms (about 0.7%). Median p95 was 13.587 ms against 13.831 ms for the original, within the original upper bound of 16.298 ms. This measures the whole feature against the original. It does not isolate a single component or predict release cost. See `target/focal/logs/edges-pairs.log` and the raw reports in `target/focal/edges/paired-*/`.

T035 and final T037 acceptance are open pending explicit disposition of the repeated timing exceedance for this renderer. The prior acceptance remains historical.

## Fourth review — boundary ownership and limits

- [X] S1 — The plan now explicitly identifies historical T035 acceptance and links the current timing decision. T035 and T037 remain open.
- [X] S2 — With an injected dimension limit of 3 the initial size calculation returned 3 × 4 for nine texels. The corrected calculation returns 3 × 3. Tests cover 2²⁴ entries, one beyond, usize overflow, list rollback, retention of earlier draws and next-frame reuse. An overflow draw uses the existing polygon path with a one-time warning. The capacity tests simulate the limits without an oversized GPU allocation.
- [X] S3 and S4 — The transparent camera setup is shared, and placement modes select width, center and displacement together. All 18 story outputs matched the prior accepted rendering fixtures byte for byte.
- [X] F1 — In the Metal test, touching, separated and overlapping clips painted 128, 0 and 256 pixels before the fix. Half-open ownership and rejection of empty intersections produced 0, 0 and 128 respectively. The overlap test checks the exact painted column. CPU tests also cover reflected ownership and an oblique zero-area intersection.
- [ ] F2 — [Shared UI antialiasing](research.md#shared-ui-border-antialiasing) still violates strict opening coverage at 2× magnification. Clipped and unclipped output agree, but the strict GPU test fails with 248 nontransparent opening pixels. No acceptance criterion was relaxed.
- [X] F3 — The old half-diagonal check missed a pixel 0.65 units inside a 15° straight edge. The new four-corner check recognizes it and distinguishes a straddling pixel 0.55 units inside. The magnified fixture uses the same containment check.

Native macOS debug Metal, Rust 1.97.1. All 22 renderer tests, eight ordinary testbed tests, authoring, serialization, reflection, example checks and nightly formatting passed. The 80 border cases in `target/focal/review/four/` had zero retained differences, mask errors or spill. The nested octagon, exact stops, MDN editor, lighting capture and all 22 pipeline combinations passed. The ten comparisons in `target/focal/after/alpha-9/` had zero RGBA differences across 9,216,000 pixels. See `target/focal/logs/four-*.log`. The timing comparisons above predate this follow-up.

The final Metal rerun under `target/focal/review/four-final/` matched the pre-fix story files. Chromium WebGL2 and WebGPU smoke checks passed with identical scene images, 2,583 painted crop pixels, zero retained differences, zero spill and a successful full/hidden/restored cycle. See `target/focal/four/{webgl2,webgpu}/`. The seam and magnified-border probes ran on Metal only.

## Fifth review — rejected draws and boundary checks

- [X] S1 — The four-entry test retained three planes after the first empty intersection instead of one. After rollback, eight consecutive empty intersections preserve the first draw and the next visible draw receives index 2 without triggering fallback. See `empty_intersections_do_not_consume_edge_capacity`.
- [X] S2 — Share the 15-frame warm-up, readback and RGBA conversion for the opacity, lighting and nested-clip fixtures. All three passed on Metal. First-reveal timing remains independent.
- [X] S3 — Deserialize a fixed RON fixture generated with the RadialGradient definition from `0a077b635`. Check the original fields and centered default independently of the current serializer. The legacy, round-trip and reflection tests passed with serialization enabled.
- [X] S4 — T019 is scoped to the original display-scale matrix. Its completion does not close the shared magnification defect, T035 or T037.
- [ ] Shared UI boundary coverage — The expanded strict regression expects zero coverage in both excluded regions. The 1× control passed. At 2× the unclipped reference still painted 248 wholly interior opening pixels and 36 wholly exterior pixels. Clipping parity passed. See `target/focal/five/gpu.log`.

Final macOS debug verification passed 23 renderer tests, nine ordinary testbed tests, compatibility tests with and without serialization, nightly formatting and example checks. All 80 border comparisons passed with no mismatches, spill or mask errors. All 18 files in `target/focal/review/five/` matched `four-final/` byte for byte. Browser and timing checks were not repeated.

## Sixth review — fractional ellipse contact

- [X] F1 — The CPU regression first returned (90.5, 120.5) on the rim instead of the half-pixel inset (90.2002, 120.09985). The initial Metal test sampled white, white, black at (346, 376) for contact, the nearest smaller vertical f32 offset and twice the contact offset. Factoring the squared clearance and comparing product residuals on rounded ties restored black, white, black with full opacity. The interior sample compensates for that one step by moving the center, while the CPU test also checks the fixed-center position in both directions. Separate tests check the signs of two rounded product ties with exact clearance +1 and −1.
- [X] S1 — The migration guide links the published bevy_ui 0.19.1 RadialGradient definition. The linked fields match the pre-feature API.
- [X] S2 — All RGBA conversions share one helper. Warm-up, same-frame metadata and first-reveal scheduling remain separate. All 18 files under `target/focal/review/six/` matched the previous run byte for byte, including 80 border comparisons with zero retained differences, mask errors or spill.
- [X] S3 — Rust and WESL use named CLIP_EDGE_END and CLIP_EDGE_EXCLUSIVE flags. The touching-edge, nested octagon and 22 pipeline checks passed.

Native macOS debug Metal verification used Rust 1.97.1. See `target/focal/six/cpu-red.log`, `gpu-red.log`, `check.log` and `suite.log` in the same folder. All 25 renderer tests passed. The separate magnified border parity check passed. The strict shared antialiasing defect and the timing decision remain open. No shared border shader change, browser rerun or timing rerun was part of this follow-up.

All nine selected Metal tests passed. The ten scene and opacity-control comparisons under `target/focal/after/alpha-10/` matched the original RGBA values across 9,216,000 pixels. Nine ordinary testbed tests, two public example tests, authoring, reflection, serialization, example checks and nightly formatting also passed.
