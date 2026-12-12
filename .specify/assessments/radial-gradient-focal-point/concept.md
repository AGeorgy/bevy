# Concept: Independent focus for Bevy UI radial gradients

- **Slug**: radial-gradient-focal-point
- **Created**: 2026-12-12
- **Recommended option**: B — Move the focus within a fixed outline

## Options

The appetites below are proposed spending limits. No budget has been approved, and the [research](research.md#evidence-against-the-idea) gives no basis for predicting delivery time.

### Option A — Keep current placement

- **Sketch** — Authors continue to position the whole gradient. This works for a glow near a corner when its outer edge can move with the bright spot, as in the [stacked example](research.md#users--demand).
- **Appetite** — Small (days) at most to confirm the example meets the need. No development budget.
- **Trade-offs** — Existing visuals remain unchanged. The focal offset stays zero, so a single gradient cannot reproduce a displaced highlight inside a stationary outline.
- **Rabbit holes** — Trying to imitate each reference with extra layers could turn a placement question into ongoing work for individual designs.

### Option B — Move the focus within a fixed outline

- **Sketch** — Authors place the start of the color transition anywhere strictly inside a circle or ellipse. For example, a round button could look lit from the upper left while its outer color transition stays aligned with the rim. Existing gradients keep their appearance.
- **Appetite** — Small (days) as an initial limit given [one recorded request](intake.md). Whether both shapes fit that limit is unknown.
- **Trade-offs** — This is the smallest option that meets the fixed-outline goal for interior highlights. It leaves out effects that depend on the focus reaching or crossing the rim.
- **Rabbit holes** — A highlight near the edge of a narrow ellipse leaves little room for the transition on one side. Resizing can also put a previously interior focus outside the outline. Either case could expand the work into Option C.

### Option C — Allow the focus on and beyond the outline

- **Sketch** — Authors can carry the focal point from inside the gradient across its edge. An exterior focus could leave parts of the UI uncovered, revealing underlying layers as in the [SVG 2 precedent](research.md#prior-art).
- **Appetite** — Medium (weeks) as a possible ceiling only if a concrete design needs these additional effects.
- **Trade-offs** — This covers a wider range of designs. It also requires a choice about which areas remain painted, especially at the exact boundary. Historical precedents differ, and the [request](intake.md) gives no expected result.
- **Rabbit holes** — Matching every SVG edge case, handling abrupt changes in coverage during motion and reconciling conflicting reference images could consume the larger budget.

## Recommendation

Choose **Option B** provisionally. It directly addresses both [success metrics](problem.md#success-metrics). The highlight can reach an interior target while the outline’s center, width and height stay fixed, and existing centered and displaced gradients should show no visible change.

The deciding evidence is a representative image. If the whole glow can move, Option A suffices. If the intended effect depends on crossing the rim or exposing underlying layers, reconsider Option C before committing to B.

## Out of Scope (for the recommended option)

- Changes to how authors position the whole gradient.
- Intentional effects with the focus on or outside the outline.
- Independently sized inner circles and full SVG gradient compatibility.

## Assumptions to Validate

- The requester can identify a design where the outline must stay fixed and the desired focus lies strictly inside it.
- Interior placement remains useful across the intended UI sizes. The expected appearance if resizing puts the focus on or beyond the edge remains open.
- The requester or another reviewer can confirm the reference appearance and an acceptable visual tolerance for the highlight, outline and existing examples.
- The frequency of the problem or the cost of current workarounds warrants a small investment. [Broader demand remains unverified](research.md#users--demand).
