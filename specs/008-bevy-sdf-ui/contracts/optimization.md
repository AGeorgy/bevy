# Performance and correctness boundaries

[Required comparison IDs and acceptance evidence](../coverage.md#optimization-coverage) · [Benchmark fixtures](benchmarks.md) · [Scope](../spec.md#scope-statement)

## Untuned control

Preserve a direct fullscreen evaluation of the current ordered scene. Evaluate analytic fields in local coordinates, using the full affine transform for metric conversion. Evaluate a closed hard compound’s sign from membership. For true distance to its boundary, partition constituent contours at crossings and coincident spans. Keep portions separating inside from outside under the complete expression. Include limiting endpoints and project onto those portions in the requested metric. Resolve tangencies by adjacent membership. Identical cancelled contours yield no boundary. The minimum operand field alone fails U7.

For implicit or warped contours without a closed-form nearest point, isolate boundary intervals conservatively in the current query domain, refine roots and nearest candidates using error bounds until the distance tolerance is met. A sign-only corner sample can miss enclosed islands. Never discard an interval without a conservative exclusion proof. When no proof is available, subdivide or report an unresolved precision case. Use independent high-precision reference geometry, including the analytical anchors in the [audit](../coverage.md#source-audit-acceptance-cases). Do not substitute reference output for candidate pixels.

For the additional approximate interior mode, keep the same membership and paint but use the composed hard field inside for variable-width strokes and distance inspection. In audit case 5 the center distance becomes −2 instead of −4. The 3-unit inward stroke can cover the center only in approximate mode. Fixed-width strokes keep exact distance. Never substitute this mode during exact comparisons or report the difference as a like-for-like speedup.

The first implementation may split work to fit actual binding and execution limits. Use checked sizes and carry complete per-pixel accumulation and expression state across ordered chunks. Keep grouping and coverage stable across chunk boundaries. No arbitrary child limit, silently shortened list or tuned spatial index in this control. A naive 1080p scan of 100,000 shapes considers 207.36 billion pairs. Do not rely on a 60-second application timer to prevent OS GPU resets. Bound individual submissions, allow cancellation between them and report stalls. A reset is a failure requiring investigation.

## After correctness

| Required family | Control and comparison | Reason to retain a fallback |
|---|---|---|
| O01 | Untuned timings plus separate stage attribution and optional counter captures. Keep instrumentation overhead visible. | Missing GPU counters never become zeroes. |
| O02–O07 | Exhaustive candidates versus conservative bounds, parallel CPU lists, tile sizes and active-only work. | Sparse and dense distributions can reverse the result. |
| O08–O13 | Full reconstruction versus incremental membership, cached layers, shifts, zoom levels, projected detail and periodic patterns. | Fractional movement, clip edits and large neighboring instances can invalidate reuse. |
| O14–O20 | Complete ordered expression versus safe rejection, simplified groups, specialized paths, curve approximations, analytic and derivative variants. | Mixed transparency, singularities and non-associative operations constrain reordering. |
| O21–O26 | CPU reference lists versus GPU counts, scans, stable ordering, indirect dispatch, cooperative chunks and hierarchical assignment. | Count before allocation. On overflow process all candidates in ranges or fall back. |
| O27–O34 | Fresh full-resolution evaluation versus mask/field reuse, resolution, interval classification, adaptive sampling, subgroup and precision variants and temporal effects. | Keep final target dimensions. Reject candidates with missing detail, unstable motion or bad fallbacks. |
| B1–B3 | Compare unconditional, bounds-only and cost-aware decisions, coherent lists and legal ordering with the same paint results. | Order can affect material ties even for identical masks. |
| B4 | Compare current-frame filtering with two-pass visibility, charging both passes and history updates. | Unknown coverage, incomplete history or any possible background contribution must survive until resolved. |

Every named alternative in the catalogue is required in its applicable comparison. These rows group evidence, not permission to skip variants. Use separate controls for competing choices. Print the actual selected variant and fallback in evidence. Preserve untuned and matched stock results separately. Record a single-variable change against its immediate control as well as cumulative impact. No claim of advantage for an unsupported, timed-out or incomparable pair.

**Conservative influence.** For two fields with Lipschitz bounds L₁ and L₂ over radius R, a center gap greater than (L₁+L₂)R plus finite support width proves dominance for an appropriate smooth minimum. Check the operator, coordinate units and support first. This does not justify discarding a semitransparent layer, an off-region shadow caster or an internal contributor to later distance queries. Infinite support, unproven warps and geometric circular joins fall back to complete evaluation unless independently bounded. Repeated copies need a search covering their actual extent. GPU derivatives must remain valid in uniform control flow or use precomputed derivatives and analytic chain rules.

**Effects.** Evaluate local modifiers and shape geometry before paint. For an explicit compound discard operand effects, retain paint ownership and stroke the final contour. Compute a light’s visibility with all relevant occluders, including those outside the receiving tile. Compare grouped light accumulation before quantization. Use an isolated linear premultiplied surface where needed for the single group fade. Apply lens softness to coverage only. Paint drop shadows behind the source, shade the shape and stroke, apply surface blur then additive glow and bloom, then apply active clip and opacity once. PLAN-04 fixes this order. Surface blur affects the shaded source alone, leaving shadow and glow independently adjustable. A disabled effect is identity. Keep arbitrary UI outside this pipeline.
