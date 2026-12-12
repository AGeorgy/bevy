# Implementation Plan: Independent focal points for Bevy UI radial gradients

**Branch**: `feature/radial-gradient-focal-point` (from `speckit` on main `09695a8fb`) | **Spec Kit feature**: `008-radial-gradient-focal-point` | **Date**: 2026-12-12 | **Spec**: [spec.md](spec.md)

**Input**: `specs/008-radial-gradient-focal-point/spec.md`

## Summary

Keep default radial gradients centered on their own moving outline. Add `focal_offset: UiPosition` with a zero default. Resolve the displacement from the full UI element dimensions, add it to the current gradient center, constrain it only at or beyond the rim and use the original authored request after growth. Evaluate the distance along each focal ray while preserving the original centered calculation, stop lengths, layer order and clipping. See [research](research.md), [geometry and transport](data-model.md) and [public contract](contracts/radial-gradient.md).

**Agreed behavior** — Fixed offsets travel with the gradient. A 25% horizontal offset on a 200-pixel element requests 50 pixels right of the gradient center. Clipping only hides content. The original offset survives containment and hidden edits appear on the first visible frame.

**Implemented design** — Use the existing position type for responsive defaults and reuse the unused regular UV slot for the normalized focus. The existing constructor and `..default()` remain valid. Exhaustive literals and patterns require migration. The [migration guide](../../_release-content/migration-guides/radial_gradient_focal_point.md) covers existing callers and saved data.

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

The [project constitution](../../.specify/memory/constitution.md) governs design and verification. The [task record](tasks.md#focal-point-only-scope) distinguishes the current Metal results from earlier experiments. Final review remains open.

## Project Structure

### Documentation (this feature)

```text
specs/008-radial-gradient-focal-point/
├── spec.md
├── checklists/requirements.md
├── checklists/gradient.md
├── tasks.md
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
crates/bevy_ui_render/src/gradient.wesl         focal payload and radial distance evaluation
tests/radial_gradient.rs                       reflection and serialization tests
tests/fixtures/radial_gradient_legacy.ron       pre-feature named data
examples/testbed/ui.rs                          scene registration
examples/testbed/radial_scene.rs                placement, clipping and resize controls
examples/testbed/radial_editor.rs               draggable handles and MDN reference
examples/ui/styling/radial_gradient.rs          public mouse and reset example
examples/testbed/radial_focus.rs                opt-in fixtures, image comparisons and reports
examples/ui/styling/gradients.rs                existing comparison fixture
examples/ui/styling/stacked_gradients.rs        existing displaced comparison fixture
_release-content/migration-guides/radial_gradient_focal_point.md
```

**Structure decision** — Keep authoring in bevy_ui and all projection and rendering details private to bevy_ui_render. Share the regular gradient pipeline. Preserve existing example visuals. Register the new scene in the testbed scene list and entry systems. Provide labeled controls to cycle offsets, move the center, vary ancestor clipping and step node dimensions without resizing the window.

## Compatibility

Use `0a077b635` as the pre-feature reference. Compare the same camera, frame, scale and clipping geometry. The [baseline procedure](quickstart.md#baseline-equivalence) uses transparent targets to check opacity. A focal offset of zero preserves existing blending, including the original treatment of shared stops. A displaced ray assigns a shared endpoint to the following interval to avoid blending it twice.

## Test interface

| Story | Red-to-green evidence | Acceptance |
|---|---|---|
| 1. Circular placement | Resolve offsets once in the shared extraction path. Exercise a nonzero circle, empty and single stops, and neighboring layers. Prove the old distance calculation fails with the new payload before changing it. Include the 125% terminal stop, 0.25 starting hint and translucent midpoint cases from the validation guide. | FR-001–003, SC-001–002. Fixed circle, midpoint color and half-opacity together. |
| 2. Ellipse and border | Test the four automatic shapes and fixed radii. Compare centered and displaced opaque coverage under identical crops, then edit the focus while hidden and check the first visible frame. | FR-001–003, FR-006, SC-001–003 and SC-005. Preserve the existing clipping path. |
| 3. Compatibility | Reuse Story 1 resolution. Test constructor, default, reset, moving center, percentages, responsive values crossing zero, named RON and reflection. Repair only demonstrated lifecycle or compatibility failures. Compare centered output with both existing examples. | FR-001, FR-004, SC-003. No visible change and at most one step per channel. |
| 4. Resize | Drive the extraction path through layout changes without editing the request. Check exact contact, strictly interior subpixel offset, exterior ellipse corners, nonuniform transforms, zero axes, invalid input and two recovery cycles. | FR-005, SC-004. Finite focal payload, preserved request and directional inset. |

Choose a known rim point and sample fixed fractions from the effective focus. Expected stop distance is fraction times horizontal radius. Compare rendered stop positions with those targets. Compilation and CPU arithmetic do not verify shader output. The visual judgment of lighting direction requires a human observer because correct sample coordinates alone cannot establish perception. Use the unmarked views in [quickstart](quickstart.md) for that check. Keep unavailable GPU evidence open.

See [the validation guide](quickstart.md#automated-image-comparison) for the numerical and visual checks, including [exact contact](quickstart.md#precision-cases).

## Implementation decisions from the Metal comparisons

The requester narrowed the feature to independent focus and performance. Use the existing polygon clipper for all gradient types. Pass only the normalized offset and focal coefficient as flat data. Restore the original single-stop path and leave the shared UI shader unchanged. No clip texture, extra bind group entry, edge loop or per-draw scissor is required. See the [scope decision](research.md#scope-decision).

The testbed uses the [independent ray reference](research.md#reference-geometry-and-interactive-controls) and a RadialFocusEditor scene. Its static 100-unit square follows MDN geometry. The large panel uses the agreed center-relative displacement. Handle travel is limited to the panel and keeps the focus inside. No radius editing or spread modes are included.
