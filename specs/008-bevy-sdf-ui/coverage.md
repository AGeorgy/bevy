# Fullscreen SDF scope and source comparison

Updated 2026-12-21 for [the v1 specification](spec.md). This is its acceptance catalogue. **Existing** means previously required in the draft. **Added** means newly required by the revised brief. Neither means implemented. The checkout had a specification, assessment and checklist, with no implementation plan or measured renderer.

## What changes

| Earlier position | Revised commitment | How to tell |
|---|---|---|
| 13 shape categories defined both examples | Preserve those performance inputs. Expand interactive coverage to every example below. | A missing variant fails catalogue coverage even if the original benchmark passes. |
| Solid fill and stroke only | Independent solid and gradient paints, geometric gradients, field effects and lighting | Changing color leaves the contour unchanged. Changing shape changes the distance and direction field. |
| One quadratic smooth rule | Keep that default and support the other profiles separately | Equal inputs, separated operands and moving joins distinguish profiles. |
| Spatial rejection permitted, reuse deferred | All 15 optimization families and the branching alternatives require working implementations after baseline measurement | Each has a correctness comparison and an attributable timing result or an explicit unresolved evidence gap. |
| Stock UI for layout, fresh fullscreen renderer | Unchanged. Desktop first, both examples on all five platforms. | No separate layout crate, type migration, text or widget bundle in v1. |

Scope is the 2D shape-rendering behavior of the supplied sources, including visualizations and supporting techniques. A variant may share a more general shape when its behavior and controls are demonstrated. Names count source examples, not required public types. Code listings are references for behavior. The [research register](../../.specify/assessments/bevy-sdf-ui/research.md#sources) records provenance and shader licenses.

## Shape inventory

[Quilez’s 2D catalogue](https://iquilezles.org/articles/distfunctions2d/) contains 44 examples. Every entry below needs an independently identifiable example. The comparison credits exact matches or the indicated equivalent in the original 13. A general polygon alone does not demonstrate a specialized shape’s controls.

| ID | Source example | Earlier coverage | Distinguishing check |
|---|---|---|---|
| Q01 | Circle | Existing | Radius and center |
| Q02 | Rounded box | Existing | Four unequal corners |
| Q03 | Chamfer box | Added | Flat cuts in place of arcs |
| Q04 | Box | Zero-radius rectangle | Sharp corners and exterior distance |
| Q05 | Oriented box | Transformed rectangle | Endpoint-defined orientation and thickness |
| Q06 | Segment | Existing | Closest point at either end and along body |
| Q07 | Rhombus | Added | Independent diagonals |
| Q08 | Isosceles trapezoid | Added | Different top and base widths |
| Q09 | Parallelogram | Added | Positive and negative skew |
| Q10 | Equilateral triangle | Triangle variant | Equal sides during resize |
| Q11 | Isosceles triangle | Triangle variant | Height and base independently adjustable |
| Q12 | Triangle | Existing | Arbitrary vertices and winding |
| Q13 | Uneven capsule | Added | Different end radii and tangent sides |
| Q14 | Regular pentagon | Polygon variant | Five equal edges |
| Q15 | Regular hexagon | Polygon variant | Six edges and inner versus outer radius |
| Q16 | Regular octagon | Polygon variant | Eight equal edges |
| Q17 | Hexagram | Added | Six-point outline and recesses |
| Q18 | Pentagram | Star variant | Five tips and internal notches |
| Q19 | Regular star | Existing | Adjust count and indentation |
| Q20 | Pie | Existing | Angular cut and curved rim |
| Q21 | Cut disk | Added | Cut height changes chord |
| Q22 | Arc | Existing | Sweep and endpoints |
| Q23 | Ring | Existing | Thickness and cut angle |
| Q24 | Horseshoe | Added | Straight legs join the arc |
| Q25 | Vesica | Added | Lens width and height |
| Q26 | Oriented vesica | Added | Rotate the lens between its endpoints |
| Q27 | Moon | Added | Crescent intersection tips |
| Q28 | Circle cross | Added | Concave circular sides |
| Q29 | Simple egg | Added | Unequal end caps and side bulge |
| Q30 | Heart | Added | Top notch and lower tip |
| Q31 | Cross | Added | Independent arm extent and thickness, inspect interior bound |
| Q32 | Rounded X | Added | Diagonal strokes and rounded ends |
| Q33 | Polygon | Existing | Concave outline and reversed winding |
| Q34 | Ellipse | Existing | Near-equal axes and elongated forms |
| Q35 | Parabola | Added | Unbounded curve through viewport clip |
| Q36 | Parabola segment | Added | Finite endpoints and height |
| Q37 | Quadratic Bézier | Existing | Closest point and degenerate straight case |
| Q38 | Bobbly / blobby cross | Added | Curved lobes |
| Q39 | Tunnel | Added | Arch meets flat base |
| Q40 | Stairs | Added | Step count, rise and run |
| Q41 | Quadratic circle | Added | Compare curvature against a circle |
| Q42 | Hyperbola | Added | Branch extent and curvature |
| Q43 | Cool S | Added | Folded outline and recesses |
| Q44 | Circle wave | Added | Repeated arc joins |

Additional mandatory geometry includes the original equal-radius capsule and dashed segment, arbitrary quadrilateral, joined polyline, 2D half-plane and corner, semicircular bands and cubic Bézier bounds. The [bounding-box source](https://iquilezles.org/articles/bboxes2d/) demonstrates cubic bounds only. Include a cubic curve as a visible bounds example without claiming the source supplies a cubic distance formula. Demonstrate every entry at ordinary and valid limiting values, transformed and clipped. Thin open paths use stroke coverage. A closed contour supports independent fill and stroke.

## Source-by-source acceptance

The following rows extend the baseline catalogue. The identifiers also link to the original research register. Demonstrate each listed variant separately where alternatives produce different pictures. Equivalent internal techniques need evidence of their behavior and applicability.

| Source | Existing coverage and required additions | Observable check |
|---|---|---|
| [U1 · 2D fields](https://iquilezles.org/articles/distfunctions2d/) | Q01–Q44 plus generic offset rounding and annular shells | Vary the offset through zero. A hollow shape shows both boundaries. |
| [U2 · Direction fields](https://iquilezles.org/articles/distgradfunctions2d/) | Add analytic distance and gradient for circle, pie, arc, segment, vesica, box, cross, pentagon, hexagon, isosceles and general triangles, quad, ellipse, moon, parabola, trapezoid and heart. Include rounding, shells, hard and smooth minimum. | Compare gradient components and magnitude against independent local slopes away from corners, ties and singularities. Show an unambiguous undefined-direction indicator at singularities. |
| [U3 · Maximum-axis distance](https://iquilezles.org/articles/distfunctions2dlinf/) | Use fixed screen axes. Add L∞ box, circle, ellipse, parabola, segment, rounded box, rhombus, oriented box, capsule and arc alongside Euclidean distance. | For an axis-aligned box corner with outside offsets 3 and 4, distances are 4 and 5 respectively. Verify offset contours and rotated examples. |
| [U4 · Bounds](https://iquilezles.org/articles/bboxes2d/) | Extend generic culling permission with inspectable bounds for triangle, oriented box, segment, pie, quadratic and cubic Béziers, parabola, cut disk, egg, star and vesica segment. | Use Quílez’s analytic 2D bounds as the O03 geometry reference. Enclose endpoints and internal extrema. Distinguish geometric bounds from painted extent including strokes, softness, shadows and deformation. |
| [U5 · Repetition](https://iquilezles.org/articles/sdfrepetition/) | Add unlimited and limited repetition, one-axis and grid layouts, mirrors, rotational and rectangular perimeter patterns, per-cell variations and neighbor correction. | Compare to explicit copies near a seam, at the ends of a finite array and with a larger asymmetric neighbor. |
| [U6 · Rounded boxes](https://iquilezles.org/articles/roundedboxes/) | Add parabolic, cosine and cubic profiles to circular corners. Support independent radii and equivalent diagonal extents for profile comparison. | Inspect straight-to-curve joins under zoom and compare normalized corner profiles. |
| [U7 · Interior distance](https://iquilezles.org/articles/interiordistance/) | Add interior and exterior distance inspection and direct-shape comparisons against composed fields. | Inspect inner bands across overlapping solids and outer bands around cuts. Identify approximate distance bounds explicitly. Exact mode uses true distance to the final contour. Compare the explicit approximate mode separately. |
| [U8 · XOR](https://iquilezles.org/articles/sdfxor/) | Preserve hard XOR and the agreed smooth extension. | Test all four inside/outside combinations, crossings and identical operands. No ghost line at exact cancellation. |
| [U9 · Smooth minimum](https://iquilezles.org/articles/smin/) | Add exponential, root, sigmoid, cubic, quartic, circular, circular approximation and circular geometric profiles to quadratic. Include complementary maximum, material mixing, gradient behavior and normalized blend comparisons. | Compare equal fields, separated fields, width zero, animated width and changing operand angle. Verify each profile against its own reference. |
| [U10 · GM Shaders SDF](https://mini.gmshaders.com/p/sdf) | Add repeated onion bands, offsets, mirroring, tiling, displacement, bends, twists, waves and distortion of shape coordinates. | Zero displacement restores the original. Check seams and distinguish distorted distances from exact ones. Public excerpt only. |
| [U11 · SDF tricks](https://mini.gmshaders.com/p/gm-shaders-mini-sdf-tricks) | Add adjustable antialias spread, distance-based outlines, glow and soft offset shadows. | Zoom thin edges, vary spread and disable effects. Verify the full visible halo survives clipping to its intended region. |
| [U12 · Lights](https://mini.gmshaders.com/p/gm-shaders-mini-lights) | Add ambient and colored lights, inverse, linear and squared falloff, point and shape lights, additive and maximum accumulation, multiplication with underlying paint, glow and fog-like falloff. Include direct, accumulated and grouped lighting comparisons. | Compare overlapping colored lights, near-zero distance, weak contributions and range boundaries. Inverse falloff has no exact finite cutoff. |
| [U13 · Codrops](https://tympanus.net/codrops/2024/06/12/shape-lens-blur-effect-with-sdfs-and-webgl/) | Add interactive circular control of edge softness on a rounded rectangle and triangle. | Pointer and touch move the soft region. The underlying scene stays sharp. |
| [U14 · Gaul](https://randygaul.github.io/graphics/2025/03/04/2D-Rendering-SDF-and-Atlases.html) | Add rounded, antialiased polylines, hollow strokes, varying thickness, color, opacity, blur and mask-driven displacement. Include runtime packing, eviction, reuse and batching for reusable shape images during optimization. | Inspect acute joins, translucent seams, crossings, subpixel and wide strokes. Repacking or eviction must not swap or corrupt shape images. |
| [U15 · Mercury](https://mercury.sexy/hg_sdf/) and [library](https://mercury.sexy/hg_sdf/hg_sdf.glsl) | Add round, chamfer, column and stair styles for union, intersection and subtraction, soft union, pipe, engrave, groove, tongue and decorative frame composition. Include rotation, 45° folding, reflection, octant mirror, one-sided, bounded, polar, grid and mirrored repetition. | Vary style radius, step/column count and angle. Inspect joins at right and oblique angles. Distinguish exact distances from bounds. |
| [U16 · Maarten](https://www.shadertoy.com/view/4dfXDn) | Add inner and outer borders, animated combinations, field-based ambient occlusion, moving colored lights, soft cone-marched shadows, grid and background falloff. | Move a light past an occluder. Check shadow width, range rejection, layering and appearance when lights are disabled. |
| [U17 · wutzhuhn](https://www.shadertoy.com/view/Ntyczt) | Expand dashes with length, gap, phase, animated offset, thickness and rounded ends. Include the distance probe and contour visualization. | Advance by a full period, inspect endpoints, zero-length paths and zero gap. No stray dash beyond intended caps. |
| [U18 · Quilez](https://www.shadertoy.com/view/DdlGD8) | Expand quadratic Béziers with closest-point direction, animated control points, distance bands, directional color and pointer probe. | Compare both candidate minima, the straight limit, a point on the curve and near-cancellation cases. The centerline distance is unsigned. |

### Source audit acceptance cases

These 15 cases are mandatory under [FR-009 and SC-007](spec.md#functional-requirements). Each case links back to the U-number in the preceding source table. Use independent geometric or numerical references for the initial renderer. Where a case mentions an optimization, repeat that case against the unoptimized result once the variant exists. Compare the same camera, geometry, paint and frame. The cases do not change the timed workloads.

1. **U2 — Gradient magnitude.** At the origin, two unit circles centered at (−1, 0) and (0, −1) have equal distances and perpendicular outward gradients. For their positive-width quadratic smooth union, expect gradient (0.5, 0.5) with magnitude √0.5. Compare both components against independent central differences at differentiable samples. A unit vector pointing in the same direction fails this check.
2. **U3 — Rotated maximum-axis distance.** Use fixed screen axes. Rotate a square with half-side 10 by 45° and move one render pixel outward along a face normal from its midpoint. Expect L∞ distance 1/√2, approximately 0.7071 render pixels. The Euclidean distance remains 1. Repeat at zero rotation, where both give 1.
3. **U4 — Tight geometric bounds.** A quadratic Bézier with control points (0, 0), (50, 100), (100, 0) has x extent [0, 100] and y extent [0, 50]. Confirm the peak at t = 0.5. A geometric bound ending at 100 in y fails even though it encloses the curve. Verify stroke and effect margins separately against the painted result.
4. **U5 and U10 — Repetition and distortion bounds.** Place circles at x = 0, 10 and 20 on one row, with radii 1, 1 and 14. At (4, 0), the distances are 3, 5 and 2. The nearest copy is two cells from the sample’s cell. Compare distances and contours against all three explicit copies through a seam, zoom and scroll. Repeat with the larger copy mirrored to the opposite end. Displace a repeated annular band with a wave whose crest extends into a neighboring tile beyond the original bounds. Scroll through a full wave period and compare against an uncropped, exhaustive reference. Neither the crest nor the hollow gap may vanish. Zero displacement restores the original band.
5. **U7 — True stroke distance.** For the hard union of radius-5 disks centered at (−3, 0) and (3, 0), the signed distance at the origin is −4. The minimum operand field gives −2. A 3-unit inward stroke must leave the center clear in exact mode. In explicit approximate mode the −2 field instead includes the center. Keep the two results separately labeled. Inspect at sufficient zoom to separate antialiasing from the geometric test. Check the same final-boundary rule at cutouts and intersections.
6. **U8 — XOR magnitude and cancellation.** For two perpendicular boundaries with signed samples (±2, ±3), hard XOR gives +2 for equal signs and −2 for opposite signs. For identical operands, check the empty hard XOR with fill, stroke and antialiasing separately. A zero of the combined field alone cannot create a visible edge. Check coincident smooth XOR against its separate profile reference and verify no ghost stroke where the result cancels.
7. **U9 — Comparable blend widths.** For the article’s normalized equal-input lowering k = 2, the quadratic cutoff w is 8 and the cubic cutoff is 12. Both lower equal inputs by 2. With inputs 0 and 9 the quadratic result is 0 and the cubic result is −0.03125. Check both sides of each cutoff. Exponential, root and sigmoid profiles have no exact finite cutoff. A finite polynomial cutoff must never silently replace their tails.
8. **U11 — Screen-space antialiasing.** In the linear coverage example with a 2-render-pixel spread, signed screen distances −0.5, 0 and +0.5 pixels give 75%, 50% and 25% coverage before opacity. Repeat at 0.5×, 1× and 2× zoom using the same screen offsets. Apply SC-002 to the coverage comparison.
9. **U12 — Weak light accumulation.** Use white paint, zero ambient and five additive contributions of 0.2/255 to one linear color channel. Expect 1/255 before display conversion, or one code value in a linear 8-bit comparison. Direct, accumulated and grouped lighting must retain that contribution. Rounding each light to zero fails.
10. **U13 — Lens softness.** Sweep the circular lens across a tile boundary on both a rounded rectangle and a triangle over a sharp checkerboard. Hold the stroke width fixed. Check that the two nominal stroke boundaries stay in place as their transition widths change, the entire soft fringe survives, the backdrop stays sharp and disabling the lens restores the reference stroke.
11. **U14 — Translucent self-crossing.** Draw a single 50%-opaque polyline on a transparent surface. At fully covered acute joins and nonadjacent self-crossings, alpha must remain 0.5. Two independent 50%-opaque strokes crossing at the same point must yield 0.75 under source-over. Check before and after atlas repacking and eviction, excluding edge pixels from the interior alpha samples.
12. **U15 — Oblique joins.** Move a 30° chamfered union across tile boundaries and compare with exhaustive field evaluation, using a 90° join as a control. Check both mirrored orientations. A bound valid only for perpendicular inputs cannot justify omitting work at an oblique angle. No missing pixels, clipped chamfer or seam may appear.
13. **U16 — Off-tile shadow caster.** Place a receiving point and a light in different tiles. Move an occluder in a third tile across the line between them without entering the receiver’s tile. Compare the shadow and penumbra against all casters evaluated together. Verify immediate restoration when the caster moves clear, including with cached regions.
14. **U17 — Short dashed segments.** Use a 6-unit path, a 7-unit dash and a 3-unit gap. Sweep phase across the full 10-unit period, including transitions at both endpoints. Compare against explicit dash intervals clipped to the path before adding round caps. Allow the cap radius beyond a clipped end but no detached dash. Phases 0 and 10 must agree.
15. **U18 — Bézier tie and zero distance.** For control points (−1, 0), (0, 2), (1, 0), the origin has two equally close points (±1/√2, 0.5) at unsigned distance √3/2. Show undefined direction at the tie. Samples at small opposite x offsets must have equal distances, opposite horizontal gradient components and equal vertical components. At (0, 1) the distance is zero. No invalid color or unstable direction may appear.

### Two meanings of gradient

- **Field gradient** describes how distance changes with position. U2, U9 and U18 require a direction visualization. Check it at smooth points against independent differences. A missing direction at a cusp or tie must never contaminate the image.
- **Color gradient** controls paint. Support stock [Bevy UI gradient families](../../crates/bevy_ui/src/gradients.rs) for fills and strokes, including linear, radial and conic, with stops, opacity, orientation or center, and the stock interpolation behavior. Also demonstrate distance-based color ramps, repeated bands, direction coloring, radial light falloff and material transitions across smooth joins. Compare stock-equivalent paints at the same coordinates and scale. Exercise coincident stops, transparent stops, rotation and clipped groups.

### Boundaries and evidence

The 2D scope includes effects demonstrated on shapes. It excludes text, sprite authoring, general 3D solids, physics and a separate 3D ray marcher. Runtime atlas techniques apply to reusable shape results. Per-shape geometry examples inform bounds and joins while the requested renderer stays fullscreen. The two Shadertoy examples U16 and U17 display CC-BY-NC-SA-4.0, U18 displays MIT. Describe expected outcomes independently and check rights before any source reuse.

[Multi-Colour Distance Fields, GI 2026](https://cs.uwaterloo.ca/~dvogel/gi2026/papers/1009a.pdf) separates outline reconstruction and neighboring color regions for sampled imagery. It is relevant to cached multicolor shapes, with different assumptions from live analytic geometry. [Lipschitz Pruning, Eurographics 2025](https://github.com/wbrbr/LipschitzPruning) concerns local simplification of large expressions. Its 3D tracing results do not predict UI timings. Both are comparison evidence. No performance superiority is established.

## Optimization coverage

The [original discussion](https://chatgpt.com/c/6a134054-85a8-83eb-936a-3665e5743918) was read through its final recommendation in the signed-in browser after the [shared URL](https://chatgpt.com/share/6b28e5ce-2444-83eb-9ce6-6916f0f33944) failed. The earlier assessment summarized 15 priority families. The full roadmap has a baseline phase, phases 1–15 and a final 34-item sequence. The identifiers preserve that last numbering. The separate branch comparisons below apply as well.

**Phase boundary.** Deliver and verify the full visual catalogue first. A correct evaluator for every requested field and effect belongs to that stage. Next record the untuned baseline, including control cases the renderer cannot finish. A timeout is a failed case, never a zero-duration sample. No tuning before the working renderer and baseline. Then implement every optimization below and measure each change against its control. A technique already required for correct output must still have a measurable optimized variant or an isolating comparison. Mutually exclusive alternatives require separate working modes. Shipping defaults must preserve the image contract and reflect measured costs. A rejected default still needs implementation evidence. Missing hardware or absent evidence remains open.

| ID | Change from previous specification | Acceptance evidence after the renderer is ready |
|---|---|---|
| O01 | Extend existing measurement protocol with stage profiling | Separate layout, extraction, preparation, upload, binning, evaluation and blending costs where observable. Record active and dirty regions, average and peak candidates, evaluations, memory traffic and frame times. |
| O02 | Add viewport and spatial chunk rejection | Pan through content outside the viewport. Keep crossing strokes and effects. Compare a uniform grid or spatial hash with hierarchical indexing. |
| O03 | Require conservative transformed bounds | Validate U4 shapes, clipped and deformed extents, nonuniform scaling, antialias fringe and blend influence. Distinguish exact distance, bounded range and coverage queries. |
| O04 | Make screen tiling mandatory in optimization | Compare 8, 16, 32 and 64 pixel square tiles including partial screen edges and list construction costs. |
| O05 | Add compact per-tile candidates | Compare candidate totals to an exhaustive intersection check, preserving order and duplicates that matter. Include parallel CPU preparation as a comparison. |
| O06 | Require fullscreen evaluation using tile candidates | Compare complete output with the untuned scene, including transparent groups crossing tile edges. |
| O07 | Require empty-region early exits | Verify empty tiles reveal the correct backdrop and do not leave previous content. Separate saved evaluations from avoided pixel work. |
| O08 | Add change tracking | Move, delete, restyle and reparent a shape. Refresh old and new extents, dependent groups, clips, lighting and effect margins. |
| O09 | Add persistent tile and layer reuse | Compare an idle frame and a local edit to full redraw. Measure cache space, misses, invalidation and saved work. |
| O10 | Add incremental membership updates | Distinguish transform, geometry, material, ordering and shading changes. Recolor without stale coverage or unnecessary spatial rebuilds. |
| O11 | Add projected-size detail levels | Compare full, simplified, silhouette, aggregate and negligible-contribution cases, including threshold hysteresis. Preserve visible thin lines and avoid popping. Require complex paths, stars, nested holes, safe pruning, display-aware selection and the [10,000-result workload](contracts/benchmarks.md#extended-lod). |
| O12 | Optimize panning and zooming | Exercise shifted cached areas, exposed strips, fractional movement, temporary resampling, settled regeneration and multiresolution world-space reuse. Check seams in motion. |
| O13 | Add procedural repetition for backgrounds | Compare grids, dots, repeated indicators, dashes and nearest-contour selection against explicit repetition. The first hybrid retains transforms. FR-019–020 additionally require compact authoring through fallback, bounds, inspection, gradients, sparse replacements and constant placement bytes. Compare explicit, hybrid and compact paths in the [count and zoom matrix](contracts/benchmarks.md#repetition-by-count-and-zoom) under T118a–d. |
| O14 | Add conservative per-pixel rejection | Compare bounds, distance lower bounds, influence radii and exact fallback. A distant field must not be replaced with a zero contour. |
| O15 | Optimize composition groups | Compare explicit grouped evaluation with compact expression evaluation, including constant folding, duplicate elimination, combined transforms, static results and flattening associative hard unions. Keep non-associative blends and ordered paint intact. |
| O16 | Add subtree rejection | Skip entire unaffected groups using expanded bounds. Test nested holes and smooth interactions that cross the parent boundary. |
| O17 | Precompute stable primitive terms | Compare invariant segment, curve, angle and transform terms against direct evaluation after edits and animation. |
| O18 | Specialize shapes, curves and paint | Compare generic and specialized evaluation, grouping where order permits, separated geometry and paint, simplified quadratic curves, segmented capsules and cached distant curves. |
| O19 | Optimize antialiasing using screen derivatives | Compare pixel-space normalization and precomputed coordinate derivatives, including near branches, rotated strokes and subpixel detail. |
| O20 | Optimize direction calculations | Compare analytic, forward-mode differentiation, screen derivatives and sampled differences. Include transformed gradients and smooth compositions. |
| O21 | Add GPU binning and preprocessing | Compare counted intersections, prefix offsets and scattered indices to CPU results. Measure transfers and sorting, including large shapes separated from ordinary ones. |
| O22 | Compact active tiles | Compare early returns with active-only work and merged adjacent regions. Report occupied area and work actually launched. |
| O23 | Add indirect compute dispatch | Compare indirect, direct active-tile and fullscreen work. Test zero active tiles and GPU capability fallback. |
| O24 | Share tile data cooperatively | Compare shared and repeated loads, chunked processing, common candidate loops, and moving invariant work or interpolation to suitable earlier stages. |
| O25 | Handle overloaded lists | Force overflow. Demonstrate complete recovery through sizing, subdivision, extra passes or chunks. Never drop contributors. |
| O26 | Add hierarchical chunk and tile assignment | Compare coarse then fine bins with single-level assignment across dense, sparse and viewport-sized geometry. |
| O27 | Cache composed coverage | Recolor a static compound shape, then change its geometry. Verify mask reuse and invalidation independently. |
| O28 | Reuse sampled fields | Compare distance textures, reusable masks and runtime atlas packing, eviction, regrouping and resampling with analytic output. Verify sharp corners and translucent polyline joins. |
| O29 | Reduce effect resolution | Compare full, half and quarter dimensions for glow, bloom, broad soft shadows and ambient effects. Include whole-frame half-resolution reconstruction as a comparison. Preserve target output dimensions and disclose intermediate resolution. |
| O30 | Apply hierarchical distance bounds | Include conservative Lipschitz bounds, local expression pruning, interior/exterior/boundary classification and safe distance truncation. Validate against exact queries, smooth blends and warped coordinates. |
| O31 | Add adaptive evaluation and sampling | Compare coarse-to-fine refinement, variable sample rate, derivative-assisted detail selection, neighboring-distance estimates and upscaling. Refine uncertain regions. |
| O32 | Add subgroup-level rejection | Exercise shared classification, collective rejection and sample coordination on supported devices. Show equivalent output without subgroup features. |
| O33 | Tune layout, precision and bandwidth | Compare compact records, frequently versus rarely accessed attributes, selective lower precision, camera-relative coordinates and fewer intermediate images. Report traffic, occupancy and register pressure where measurable. |
| O34 | Implement temporal reconstruction for effects | Compare current-frame output with temporal antialiasing and history reuse during motion, zoom, sudden exposure and removal. Reject ghosting or lingering glow. |

### Branching comparisons and safeguards

- **B1** — Compare unconditional evaluation of every local candidate, per-pixel bounds checks for all candidates and checks only for expensive candidates. Use sparse circles, dense rounded rectangles, mixed translucent shapes and complex curves.
- **B2** — Compare per-pixel decisions with shared tile and group decisions, coherent candidate lists, shared loop lengths, type specialization, conditional costly work, branchless cheap selection and workgroup or subgroup rejection. Include mixed-cost lists. Count rejected work and actual elapsed time.
- **B3** — Compare near-first and cost-first evaluation only when order is mathematically interchangeable. Early termination requires proof for the remaining contributions. Preserve alpha order, exact subtraction order, material ties and smoothing support. Derivatives must remain valid across divergent paths.
- **B4** — Compare two-pass visibility prediction from the supplied [occlusion notes](../../.specify/assessments/bevy-sdf-ui/research.md#what-the-two-pass-pdf-establishes) with current-frame visibility. Only fully covered opaque regions can hide background pixels. Retest every skipped candidate against current-frame coverage before presentation. Keep this separate from the numbered thread items.

  - **Correctness** — Use history only to predict visibility. Preserve current paint order. Account for final Boolean contours, clip, opacity, antialiasing and effects reaching outside hidden geometry. A missing history, viewport change, quick pan, layer reorder, moving hole or sudden removal must never cause a one-frame gap.
  - **Comparison** — After baseline measurement, compare the same fullscreen renderer with current-frame spatial filtering alone and with two-pass visibility added. Use the existing static and animated opaque overlap cases, their 50% opacity counterparts and the spread-out controls. Preserve the pre-occlusion counts. Include both passes and history updates in the measured cost.
  - **Decision** — Record skipped and recovered candidates, additional memory, median and 95th-percentile frame times, and image differences against full evaluation. Enable by default only where measured savings exceed run-to-run noise and the existing visual checks pass. No speedup is assumed.

Supplementary diagnostic scenes from the roadmap include 1,000 sparse shapes, 5,000 overlapping shapes, 200 complex panels represented by shape groups, 10,000 connectors and 50,000 shapes viewed at reduced scale. Keep these separate from the 180 agreed combinations. Use the same input sequence for comparisons. The earlier discussion of per-shape quads is comparative background. Fullscreen rendering, text exclusion and the v2 widget boundary take precedence.

### Evidence limits

U10’s browser view ends at an offer to claim a free post after the distortion and smooth blending discussion. The text beyond that point is unverified. V1 covers the verified public portion. The continuation is a nonblocking research follow-up under CHK033. No subscription or account change was made. This inventory covers the accessible source material and does not establish that the techniques have shipped or met any performance target.

### Fixed-zoom compound coverage

[T114a–c](tasks.md) cross both geometry settings with both effect settings on the same nested results. Measure each main effect and the combined path at fixed zoom. Require nonzero reductions on effect-bearing compounds, paired image checks, separate fallback counts, resource dimensions and frame evidence per the [contract](contracts/benchmarks.md#fixed-zoom-compounds). Coordinate with O11, O15, O16 and O27–29. A tap-count reduction is distinct from a resolution change.
