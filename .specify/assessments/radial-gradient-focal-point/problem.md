# Problem Definition: Off-center highlights in Bevy UI radial gradients

- **Slug**: radial-gradient-focal-point
- **Created**: 2026-12-12
- **Inputs used**: [intake.md](intake.md) and [research.md](research.md)

## Problem Statement

Bevy UI authors cannot place the focal point of a single radial gradient away from the center of a fixed circle or ellipse. Moving the highlight also moves the gradient’s outer boundary and can change its size, so authors cannot match a design that requires both positions to stay distinct. [Research, Market & Context](research.md#market--context)

## Affected Users & Stakeholders

- **Users** — Bevy UI authors whose designs place the start of a color transition off-center within a fixed outline. One person requested independent placement. The frequency of this need is unknown. [Research, Users & Demand](research.md#users--demand)
- **Stakeholders** — The requester raised the need. The [intake](intake.md) identifies no other decision-maker or reviewer.

## Goals

- Let authors match the intended location of a highlight while keeping the outer gradient’s center, width and height fixed. This is the working interpretation of the [request](intake.md), pending a visual reference.
- Preserve the appearance of existing gradients whose focus coincides with their center, including gradients positioned away from the UI node’s center. [Research, Users & Demand](research.md#users--demand)

## Non-Goals

- Repositioning the entire gradient. Bevy already supports that effect. [Research, Market & Context](research.md#market--context)
- Matching every SVG gradient behavior or addressing independently sized inner circles. The [request](intake.md) concerns a point, while the [precedents](research.md#prior-art) cover a broader range of effects.

## Success Metrics

- **Independent placement** — For a highlight with a distinct bright center, compare its location with the intended off-center location and measure any shift in the outer contour’s center, width and height. Success means the highlight reaches its target with no change to those four contour measurements. Today the focal offset from the contour center is always zero. This baseline follows from the [distance calculation](research.md#data--constraints), without a rendered measurement.
- **Existing appearance** — Zero visible changes in the centered and displaced examples relative to their current appearance under identical conditions. This is a qualitative comparison. The [examples](research.md#users--demand) provide the baseline cases, but no reference captures were collected.

## Cost of Inaction

Authors who can move the whole glow can continue using the existing placement controls. Those who need a fixed outline must accept a visual mismatch or find another way to produce the effect. The [research](research.md#evidence-against-the-idea) found no measured workaround cost or evidence of how often this occurs.

## Open Questions

- [NEEDS CLARIFICATION: Which UI element or reference image prompted the request, and what should stay fixed as the highlight moves?]
- [NEEDS CLARIFICATION: Should the focus be allowed on or beyond the outer boundary, and what should remain visible there, including underlying layers?]
- [NEEDS CLARIFICATION: Who else encounters this limitation, how often, and what workarounds do they use?]
- [NEEDS CLARIFICATION: Who can confirm the intended appearance and acceptable visual tolerance against the reference?]
