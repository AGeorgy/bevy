# Concept: Fullscreen SDF shapes for Bevy UI

- **Slug**: bevy-sdf-ui
- **Created**: 2026-12-20
- **Recommended option**: B — Fullscreen rendering with spatial filtering

## Options

All three options keep [the agreed scope](problem.md#goals). George uses existing `bevy_ui` transforms and Flexbox, inspects the full shape catalogue in a zoomable, scrollable showcase, adjusts settings and explores all eight hard and smooth Boolean variants in nested groups. A separate application measures scaling. Both examples run on macOS, Windows, Linux, iOS and Android.

Keeping stock Bevy UI alone preserves familiar layout and rounded panels but leaves the requested fullscreen shape and Boolean coverage unmet. It remains the performance reference for equivalent scenes. [Research, B1–B5](research.md#prior-art)

The appetites below are proposed time budgets for exploring each option. No delivery schedule or staffing budget has been established. All performance expectations are hypotheses.

### Option A — Direct fullscreen evaluation

- **Sketch** — Evaluate the visible scene across the screen, using simple bounds to avoid expensive distance calculations where possible. Each frame reflects the current settings directly. This is the smallest concept for checking what an edited contour should look like.
- **Appetite** — Small (days) for a limited comparison. Full catalogue and platform delivery cost is unknown.
- **Trade-offs** — Few moving parts and no history to invalidate. At 1920 × 1080, a full scan of 100,000 visible shapes considers 207.36 billion pixel–shape pairs per frame, even when most fail a cheap bounds check. This arithmetic illustrates scale, not a measured runtime. The largest stress cases may be impractical. [Research, fullscreen comparison](research.md#recovered-optimization-discussion)
- **Rabbit holes** — Optimizing individual formulas while the number of candidates dominates, or reducing visible shape counts to make results look better.

### Option B — Fullscreen rendering with spatial filtering

- **Sketch** — Keep the full viewport as the rendering surface. Restrict each screen region to shapes and parts of Boolean groups that could affect its pixels. Reconsider the current scene as the user zooms, scrolls or changes a shape. The intended result matches evaluating the complete scene.
- **Appetite** — Medium (weeks) to evaluate the approach across contrasting workloads. Cross-platform delivery cost remains unknown.
- **Trade-offs** — Spread-out shapes offer substantial opportunities to skip work, even during animation. Dense overlap can leave most shapes relevant in one region. Reclassifying moving shapes also costs time. Transparent layers must retain their order, and a smooth join can influence pixels beyond a primitive’s original contour. [Research, spatial pruning and smooth operations](research.md#prior-art)
- **Rabbit holes** — Treating a bounding rectangle as proof of opacity, losing subtracted holes or smooth XOR boundaries, and applying one smoothing cutoff to unrelated operators.

### Option C — Spatial filtering with reuse across frames

- **Sketch** — Retain option B’s fullscreen result where the scene remains visually unchanged. When George adjusts a single radius, distant shapes can keep their previous appearance. Newly exposed or changed areas must be correct in the same frame.
- **Appetite** — Large (months) if the budget includes proving reuse correct across changing views and devices. This is the least certain budget.
- **Trade-offs** — Static scenes and localized edits offer the largest opportunity. Continuous zoom or widespread animation can eliminate reuse while preserving its memory and tracking costs. Reusing an old image at the wrong scale risks softened edges. [Research, WebRender and the two-pass example](research.md#prior-art)
- **Rabbit holes** — Stale pixels after movement, overlooked dependencies between nested shapes and additional memory traffic on mobile. Prior visibility alone cannot establish current visibility.

## Recommendation

**Prefer B.** The stress test changes motion and overlap independently. B can reduce work in both spread-out cases without relying on a previous frame. A has the simplest correctness story but faces the full candidate count. C adds a second source of complexity whose value depends on how much of the screen stays unchanged. No option has demonstrated the required speed or stock Bevy parity.

For example, consider a circular hole cut through two joined rectangles. Increasing the radius changes the inside edge. A still considers distant shapes. B can rule those out spatially. C may also reuse unchanged pixels, but must refresh the entire affected join. Zooming the whole scene can remove C’s advantage.

| Agreed comparison | A | B | C |
|---|---|---|---|
| Spread out, static | Repeated full scan | Few local candidates expected | Most reuse potential |
| Spread out, animated | Full scan persists | Locality may survive motion | Reuse may shrink substantially |
| Heavy overlap, static | High evaluation cost | Less spatial rejection | Reuse may amortize costly first frame |
| Heavy overlap, animated | High evaluation cost | Most challenging case for filtering | Both filtering and reuse under pressure |

The [success metrics](problem.md#success-metrics) apply equally to all options.

- **Showcase** — At least 95% of interactive frames within 1/60 second (about 16.67 ms) on every platform. Require at least parity within measurement noise on equivalent stock scenes.
- **Stress test** — Adjustable counts with 1,000, 10,000 and 100,000 visible shapes in each row above. Animation includes translation, rotation and scaling. Spread-out cases are opaque. Heavy overlap runs at both 100% and 50% opacity with otherwise identical inputs. All 18 cases must run uncapped on every platform. There is no minimum stress-test FPS.
- **Evidence** — Compare 1920 × 1080 and native resolution on physical devices. Record model, GPU, refresh rate, actual dimensions, median and tail frame times, CPU and GPU cost, and sustained mobile behavior. Missing device results remain unverified.
- **Visual quality** — Reference images and motion checks allow minor antialiasing differences. Missing shapes, broken Boolean results, seams, clipping errors, flicker or stale pixels invalidate a performance comparison.

Favor A if it handles the full workload and meets the same budgets with less overhead. Favor C if repeated work on unchanged content demonstrably causes B to miss its targets and reuse remedies that without visual defects or unacceptable mobile cost. If heavy animated overlap makes every option impractical, revisit feasibility before committing to delivery.

## Out of Scope (for the recommended option)

- Removing `bevy_ui`, splitting out layout, or requiring compatibility with earlier in-repository SDF work.
- Text support and interactive widgets. Widgets are deferred to v2. Showcase navigation and adjustment remain in scope.
- A whiteboard application and replacing fullscreen rendering with per-shape quads.
- The original B excluded cross-frame reuse. The [expanded v1 catalogue](../../../specs/008-bevy-sdf-ui/coverage.md) supersedes that exclusion for the optimization phase. It also brings the linked 2D effects into scope.

## Assumptions to Validate

- A fullscreen result can coexist with stock Bevy layout, clipping and ordering without losing composition correctness or exceeding the frame budgets.
- Representative shapes occupy a small enough share of the viewport for spatial filtering to repay its cost. Dense cases must still finish without silently dropping contributions.
- Smooth Boolean operations, including XOR, admit sufficiently conservative bounds for the chosen visual behavior. Exact behavior at coincident contours needs a reference.
- Equivalent stock scenes and repeatable input can establish the measurement noise floor. The showcase’s visible shape mix and device-specific limits remain unmeasured.
- The reference Mac can demonstrate the requested rendering throughput. Display refresh and rendering throughput must be reported separately.
