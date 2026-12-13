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
| Testing | Unit tests, compatibility fixtures, five native GPU regressions and one interactive example. [Validation guide](quickstart.md). |
| Constraints | Preserve current constructor, defaults, coverage and visual behavior. Adding a public field breaks exhaustive Rust literals and patterns. Include migration guidance. No exterior effects or independently sized inner circle. |

## Constitution Check

The [project constitution](../../.specify/memory/constitution.md) governs design and verification. The [task record](tasks.md#focal-point-only-scope) distinguishes the current Metal results from earlier experiments. The [final review](tasks.md#final-checks) records the verified revision and remaining limits.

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
tests/radial_gradient/render.rs                native offscreen focal regressions
examples/ui/styling/radial_gradient.rs          public pointer and reset example
_release-content/migration-guides/radial_gradient_focal_point.md
```

**Structure decision** — Keep authoring in bevy_ui and rendering private to bevy_ui_render. Reuse Bevy’s polygon clipper. The existing examples and UI testbed remain unchanged. The public example demonstrates the feature. Regression tests exercise actual pixels without a stored baseline or custom runner.

## Compatibility

Use `0a077b635` as the pre-feature reference. Compare the same camera, frame, scale and clipping geometry. The [original comparison](tasks.md#focal-point-only-scope) used transparent targets to check opacity. A focal offset of zero preserves existing blending, including the original treatment of shared stops. A displaced ray assigns a shared endpoint to the following interval to avoid blending it twice.

## Test interface

| Story | Red-to-green evidence | Acceptance |
|---|---|---|
| 1. Circular placement | Verify the focal payload, midpoint alpha and displaced stop ownership. | FR-001–003, SC-001–002. |
| 2. Ellipse and border | Sample four ray midpoints and rim colors over a linear underlay. Change a clipped border’s focus and verify the first revealed frame. | FR-001–003, FR-006, SC-001–003 and SC-005. |
| 3. Compatibility | Exercise default, reset, percentages, anchors and legacy reflected and named data. | FR-001, FR-004, SC-003. |
| 4. Resize | Verify exact and near contact, eccentric outlines, degenerate shapes and recovery. | FR-005, SC-004. |

**Manual exception for SC-002.** Automated samples verify stop positions, but perceived lighting direction requires a human observer. Follow the [unmarked image procedure](quickstart.md#manual-lighting-review) and record both answers before comparing them with SC-002. The [task record](tasks.md#focal-point-regression-evidence) preserves the original passing judgment.

## Implementation decisions from the Metal comparisons

The requester narrowed the feature to independent focus and performance. Use the existing polygon clipper for all gradient types. Pass only the normalized offset and focal coefficient as flat data. Restore the original single-stop path and leave the shared UI shader unchanged. No clip texture, extra bind group entry, edge loop or per-draw scissor is required. See the [scope decision](research.md#scope-decision).
