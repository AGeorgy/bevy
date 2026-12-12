# Decision: Independent focus inside Bevy UI radial gradients

- **Slug**: radial-gradient-focal-point
- **Decided**: 2026-12-12
- **Verdict**: go
- **Artifacts reviewed**: [intake.md](intake.md), [research.md](research.md), [problem.md](problem.md), [concept.md](concept.md)
- **Requester selection**: Option B, confirmed in the decision request on 2026-12-12.

## Delivery scope

The assessment below records the original decision. The [current specification](../../../specs/008-radial-gradient-focal-point/spec.md#scope) limits delivery to center-relative focal placement and performance. Pre-existing clipping, antialiasing and centered blending behavior are outside scope. See the [verification record](../../../specs/008-radial-gradient-focal-point/tasks.md#focal-point-only-scope) for the resolved questions and measurements.

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | The [current distance calculation](research.md#data--constraints) ties the focus to the outer shape’s center. The requester explicitly chose independent interior placement. |
| Evidence strength | adequate | Bevy source and [independent renderer precedents](research.md#prior-art) establish the capability gap. Demand rests on one request, with no reference capture yet. |
| Value vs. inaction | adequate | [Keeping current placement](problem.md#cost-of-inaction) leaves the selected fixed-outline effect unattainable in one radial gradient. Workaround costs remain unknown. |
| Feasibility / appetite | adequate | [Option B](concept.md) limits the work to interior points and has relevant precedents. The proposed small budget of days remains unverified for both shapes. |
| Strategic fit | strong | Preserving existing gradients and judging success by visible results align with [constitution sections III and V](../../memory/constitution.md). |
| Risk posture | adequate | Excluding intentional exterior effects limits coverage ambiguity. Near-edge transitions, resizing and visual tolerances still need clarification. |

## Verdict & Rationale

Proceed to specification with **Option B**. The requester’s choice resolves whether moving the whole glow would suffice. Option A fails the independent placement metric, while Option C adds exterior effects with no demonstrated need. The evidence supports specifying the narrower capability. Broader demand, rendering cost and delivery time remain unverified.

## If go — Handoff to `$speckit-specify`

- **Problem** — Moving a highlight in a single Bevy UI radial gradient also moves its outer contour and can change its size.
- **Chosen approach** — Option B lets authors move the focus strictly inside a fixed circle or ellipse.
- **In scope** — Independent interior placement and preservation of existing gradients, including those positioned away from the UI node’s center.
- **Out of scope** — Changes to whole-gradient positioning, deliberate focus placement on or beyond the rim, independently sized inner circles and full SVG compatibility.
- **Success metrics** — The highlight reaches its intended location without changing the contour’s center coordinates, width or height. Existing centered and displaced examples show zero visible change under identical conditions. These are [targets](problem.md#success-metrics) awaiting visual verification.

### Carried-forward open questions

- Which representative UI element or image shows the intended highlight and fixed contour?
- What should remain visible near the rim or if resizing moves a previously interior focus onto or beyond it, particularly over underlying layers?
- Who will review the rendered comparison, and what visual tolerance is acceptable?
- How often do other authors encounter this limitation, and what do their workarounds cost? This informs prioritization beyond the selected scope.
