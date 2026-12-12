# Implementation Plan: Independent focal points for Bevy UI radial gradients

**Branch**: `feature/radial-gradient-focal-point` (from `speckit` on main `09695a8fb`) | **Spec Kit feature**: `008-radial-gradient-focal-point` | **Date**: 2026-12-12 | **Spec**: [spec.md](spec.md)

**Input**: `specs/008-radial-gradient-focal-point/spec.md`

## Summary

Keep default radial gradients centered on their own moving outline. Add `focal_offset: UiPosition` with a zero default. Resolve the displacement from the full UI element dimensions, add it to the current gradient center, constrain it only at or beyond the rim and use the original authored request after growth. Evaluate the distance along each focal ray while preserving the original centered calculation, stop lengths, layer order and clipping. See [research](research.md), [geometry and transport](data-model.md) and [public contract](contracts/radial-gradient.md).

**Agreed behavior** — Fixed offsets travel with the gradient. A 25% horizontal offset on a 200-pixel element requests 50 pixels right of the gradient center. Clipping only hides content. The original offset survives containment and hidden edits appear on the first visible frame.

**Design proposal** — Use the existing position type for responsive defaults and reuse the unused regular UV slot for the normalized focus. The existing constructor and `..default()` remain valid. Exhaustive literals and patterns require migration. The old node-anchoring proposal would keep a focus stationary when the gradient moves, outside the selected scope.

## Technical Context

| Area | Decision |
|---|---|
| Language and platform | Rust 2024, workspace minimum Rust 1.96.0, WESL compiled to WGSL. Existing Bevy UI render targets, including web-compatible regular gradients. |
| Dependencies and storage | Existing bevy_ui, bevy_ui_render, Bevy math, reflection, optional Serde and current shader tooling. No new dependency or persistent store. |
| Project type and scale | Engine library. One center-relative offset per radial layer across backgrounds, borders, two explicit and four automatic shape rules. |
| Performance goals | Keep 15 regular vertex attributes, 148-byte stride, draw counts, batch boundaries and pipeline variants unchanged. No focal solve for zero displacement. Measure default overhead and explicit-focus cost before acceptance. |
| Testing | Rust unit and compatibility tests, shader pipeline compilation checks, fixed-frame screenshots and interactive testbed comparisons. [Validation guide](quickstart.md). |
| Constraints | Preserve current constructor, defaults, coverage and visual behavior. Adding a public field breaks exhaustive Rust literals and patterns. Include migration guidance. No exterior effects or independently sized inner circle. |

## Constitution Check

[Project constitution](../../.specify/memory/constitution.md), version 1.1.0. Both gates evaluate the design. Runtime verification remains open.

| Principle | Before research | After design |
|---|---|---|
| I. Authority | Pass. One active specification with the approved scope. | Pass. Design lives here and in the linked artifacts. Task tracking stays in the later tasks phase. |
| II. Clarification | Pass. Default centering and directional containment confirmed. | Pass. Center-relative offsets, element-based percentages, clearing and recovery have testable meanings. Revisit any proposed change to these outcomes before implementation. |
| III. Design | Pass. Existing public UI and private renderer boundaries identified. | Pass. Reuse an unused attribute, isolate the nonzero-offset solve and document source migration. Measure overhead before accepting it. |
| IV. Execution | Pass. Specification requests TDD. | Pass. Story-level observables below pair failing checks with passing reruns. Manual perception checks have a repeatable guide. |
| V. Verification | Pass. Quantitative and visual criteria exist. | Pass for planning. Require actual captures, formatting, targeted tests and independent standards and spec reviews before convergence. |

## Project Structure

### Documentation (this feature)

```text
specs/008-radial-gradient-focal-point/
├── spec.md
├── checklists/requirements.md
├── plan.md
├── research.md
├── data-model.md
├── contracts/radial-gradient.md
└── quickstart.md
```

### Source Code (repository root)

```text
crates/bevy_ui/src/gradients.rs                 public field, defaults, docs and tests
crates/bevy_ui/src/geometry.rs                  existing UiPosition resolution, reused unchanged
crates/bevy_ui_render/src/gradient.rs           extraction, regular vertices and renderer tests
crates/bevy_ui_render/src/gradient/clip.rs      shared clip texture and local edge equations
crates/bevy_ui_render/src/gradient.wesl         clip evaluation, flat payload and distance evaluation
tests/radial_gradient.rs                      root integration tests using existing RON dev dependency
examples/testbed/ui.rs                          scene registration
examples/testbed/radial_scene.rs                placement, clipping and resize controls
examples/testbed/radial_editor.rs               draggable handles and MDN reference
examples/ui/styling/radial_gradient.rs          public mouse and reset example
examples/testbed/radial_focus.rs                planned opt-in fixtures, image comparisons and reports
examples/ui/styling/gradients.rs                existing comparison fixture
examples/ui/styling/stacked_gradients.rs        existing displaced comparison fixture
_release-content/migration-guides/radial_gradient_focal_point.md
```

**Structure decision** — Keep authoring in bevy_ui and all projection and rendering details private to bevy_ui_render. Share the regular gradient pipeline. Preserve existing example visuals. Register the new scene in the testbed scene list and entry systems. Provide labeled controls to cycle offsets, move the center, vary ancestor clipping and step node dimensions without resizing the window.

## Clean checkout

The original assessment used a mesh development branch. This feature starts from the fork’s main branch plus Spec Kit only. Use this branch for all baselines. Its renderer exhaustively matches the radial fields. Update that match when adding the field. The mesh branch’s shader test helper and UI crate RON dev dependency are absent. Use the existing pipeline for the 22 shader combinations and the root test target for RON. No mesh changes or new dependency are required.

## Evidence required before changing behavior

For T001–T005 the requester selected native macOS debug only to limit build storage. The local comparison used the same debug profile. The offscreen test target reuses the example registrations and avoids a second CI-feature build. Release timing and web checks remain outside this run. The earlier macOS debug T035 acceptance applied to the pre-edge-list renderer. For the current renderer, [T035 and T037 remain open pending timing disposition](tasks.md#clipping-cost-and-t035-recheck). T033 was verified separately during the remaining-task pass.

Keep the original display captures and repeatable alpha references for both examples. Use the same authored layers, order, layout, camera mapping, scale, fixed frame and color settings as the examples. The preferred source is the original scene setup with capture-only instrumentation. A separate fixture must demonstrate equivalence using the [baseline protocol](quickstart.md#baseline-equivalence) before it can stand in for an example. If a capture is missing or unstable, leave setup open and stop before authoring or renderer changes.

**Baseline entry point** — T003 registers the native helper. T004 establishes its synthetic comparisons and a separately invoked example test for baseline capture. T005 runs that test before the story scene exists. T008 later connects the same comparator to RadialFocus. T026 repeats the standalone capture against the preserved originals. See [commands and evidence](quickstart.md#standalone-baseline-entry-point).

Keep each original example’s authored opacity intact. A dedicated centered translucent control must supply partial-alpha evidence even when the compatibility example is fully opaque. Keep that control separate from the displaced story case. Use the [sample reference](quickstart.md#sample-reference) to compare alpha and linear color at actual pixel centers. The one-step limit applies to channel differences at matched sample positions. Keep the one-pixel spatial tolerance independent.

Record the original centered workload before edits. Apply the [performance decision rule](quickstart.md#performance-comparison) to warmed runs and the existing structural limits. No performance exception is assumed. Require Wasm checks for both WebGL2 and WebGPU, plus a browser smoke check of the actual focal shader on each backend. Record unsupported environments as open evidence.

## Test interface

Deliver one observable story at a time. Capture baseline images first. Pair each failing automated behavior check with its change and passing rerun in the later task record. Keep existing passing regression checks. Use public construction and mutation for author tests, private extraction and prepared vertex values for renderer tests, and the actual rendered scene for pixel evidence.

| Story | Red-to-green evidence | Acceptance |
|---|---|---|
| 1. Circular placement | Resolve offsets once in the shared extraction path. Exercise a nonzero circle, empty and single stops, and neighboring layers. Prove the old distance calculation fails with the new payload before changing it. Include the 125% terminal stop, 0.25 starting hint and translucent midpoint cases from the validation guide. | FR-001–003, SC-001–002. Fixed circle, midpoint color and half-opacity together. |
| 2. Ellipse and border | Exercise explicit and automatic radii, center-relative anchors, scale, nested clip edges, border masks, each stop segment and linear/conic controls. Compare hidden-focus crops of transformed rounded borders, then change stops, size and offset during complete clipping and compare the first visible frame. Check the regular layout and both antialias modes. | FR-001–003, FR-006, SC-001–003 and SC-005. Four extrema, retained colors, no spill or holes. |
| 3. Compatibility | Reuse Story 1 resolution. Test constructor, default, reset, moving center, percentages, responsive values crossing zero, named RON and reflection. Repair only demonstrated lifecycle or compatibility failures. Compare centered output with both existing examples. | FR-001, FR-004, SC-003. No visible change and at most one step per channel. |
| 4. Resize | Drive the extraction path through layout changes without editing the request. Check exact contact, strictly interior subpixel offset, exterior ellipse corners, nonuniform transforms, zero axes, invalid input and two recovery cycles. | FR-005, SC-004. Finite focal payload, preserved request and directional inset. |

Use an independent geometric oracle: choose a known rim point and sample fixed fractions from the effective focus. Expected stop distance is fraction times horizontal radius. Compare rendered stop positions with those targets. Compilation and CPU arithmetic do not verify shader output. The visual judgment of lighting direction requires a human observer because correct sample coordinates alone cannot establish perception. Use the unmarked views in [quickstart](quickstart.md) for that check. Keep unavailable GPU evidence open.

**Shader red-to-green sequence** — First bind a real nonzero offset after the vertex interface is valid. Keep the existing centered fragment distance active. An automated comparison of the asymmetric midpoint locations must fail while a centered control passes. Archive both results. Only then change the distance function and repeat the same cases without moving the targets or adjusting thresholds. A compile error, missing adapter or missing field cannot establish this failure. If automation proves infeasible, pause for an agreed reproducible exception and record it here.

**Measurement interface** — The opt-in testbed fixture compares images and numeric samples against [independent reference values](quickstart.md#automated-image-comparison) for all four stories. Use the same comparator for compatibility, isolated layers, clipping and recovery. Keep the qualitative direction review separate. The [precision cases](quickstart.md#precision-cases) exercise the narrowed values consumed by the shader.

**Visual evidence** — Reserve a transparent target for matched pre-composite opacity samples before and after the change. Compare displayed color and source opacity per [quickstart](quickstart.md). An opaque screenshot cannot close the opacity check. For SC-002 record both unmarked directions and require independent reassessment of uncertain results.

No constitution exceptions were identified. Phase 1 ends with this design. Implementation and task generation remain separate.

## Implementation decisions from the Metal comparisons

Preserve the original quad for all radial fills, including single-stop borders. Polygon clipping changed interpolation at rounded corners. Scissoring aligned clips fixed only a subset of cases, and redrawing narrow strips made rotated clips expensive. The approved follow-up uses a per-draw edge list in a shared texture. Each radial stop interval references the same list. Fully enclosing edges require no fragment tests. Use half-open edge ownership and reject empty intersections before rounding. For a draw that cannot fit within the device texture or exact f32 address range, roll back its partial list and fall back to polygon clipping with a one-time warning. For a cut that would otherwise shade a large hidden region, use the outward-rounded screen bounds of the clipped polygon as an optional scissor. Keep the original triangles. Apply the scissor only when its rectangle has less than half the projected quad area, then restore the camera viewport. The regular vertex layout, batch ranges and pipeline variants stay unchanged. Linear and conic gradients retain polygon clipping. See the [experiment](research.md#full-quad-clipping-experiment--2026-12-12) and [transport contract](data-model.md#radial-clipping).

The approved article follow-up adds the [independent ray reference](research.md#reference-geometry-and-interactive-controls) and a RadialFocusEditor scene. Its static 100-unit square follows MDN geometry. The large panel uses the agreed center-relative displacement. Handle travel is limited to the panel and keeps the focus inside. No radius editing or spread modes are included.
