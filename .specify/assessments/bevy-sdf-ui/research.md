# Idea Research: Desktop-first SDF shape rendering for Bevy

- **Slug**: bevy-sdf-ui
- **Created**: 2026-12-20
- **Evidence confidence (overall)**: medium

The sources establish working techniques and concrete dependency constraints. They do not establish which renderer is fastest for this workload. No new builds, pixel comparisons or device timings were performed. References in brackets resolve in Sources. Confidence applies to the observation. Transfer to this project remains a hypothesis unless established by the cited code.

## Users & Demand

- **Scope** — George wants high-performance signed distance field (SDF) shapes on desktop and mobile, prioritizing desktop. V1 requires fullscreen SDF rendering for shapes, with transforms and Flexbox for arranging them. Interactive widgets move to v2. Widget references below are historical context only. All text support is out of scope, including labels, text input, font handling, shaping, measurement and glyph rendering. Assess this as a fresh implementation. Only stock Bevy UI provides the in-repository comparison baseline. Familiar Bevy UI authoring, transforms and Flexbox matter. George chose existing `bevy_ui` for v1 layout and transforms. George scheduled dependency removal for v3 and SDF text support for v4. [Request, Intake · cited · high]
- **Independent demand** — [Geometric primitives for UI #14187](https://github.com/bevyengine/bevy/issues/14187) and [Geometric primitives in UI #20787](https://github.com/bevyengine/bevy/issues/20787) request connectors, selection outlines and curves inside UI. These are concrete use cases. They give no adoption count or independent evidence for replacing layout or bundling new controls. [D3, D4 · cited · high]
- **Reported pain** — [UI layout calculations are very slow #22909](https://github.com/bevyengine/bevy/issues/22909) describes an animated grid on Bevy 0.18. Later versions changed layout. The report does not quantify present GPU cost. [D5, D8 · cited · medium]
- **Prior use case** — George raised a widget-heavy whiteboard as a scenario. The [agreed desktop examples](problem.md#goals) supersede this scenario. No representative application trace was supplied. [Chat, Request · cited · high]

## Prior Art

### Current Bevy and the dependency boundary

All B references use upstream main, checked against the public head [A3]. The local mesh-gradient branch changes the UI shader and preparation code. Its behavior is excluded from the upstream comparison. [B, Local · cited · high]

| Area | Observed behavior and distinguishing case | Evidence |
|---|---|---|
| Authoring | `Node` defaults to Flex. Required components include Taffy style, computed layout and stack, camera data, transform, background, border, scroll, visibility, em size and dirty state. Using the original component directly imports its defining crate. Familiar spelling and identical ECS component types are different compatibility goals. | B1 · cited · high |
| Layout | Bevy uses Taffy 0.16 with an ECS adapter. Entity IDs map to Taffy nodes. Style conversion, cache invalidation, viewport roots and rounding surround the Flexbox solver. A child changing parent size distinguishes this from positioning fixed rectangles. | B1, B2, D8 · cited · high |
| Transforms and clipping | Percentage translation resolves against the node's own dimensions. Layout, stack and clip updates have distinct systems. Tests cover scale, scrolling, reparenting-related lifecycle, fixed nodes, transformed descendants and changing target cameras. A scaled scrolling parent with a rotated child exposes differences invisible in static rows. | B2, B3 · cited · high |
| Text coupling | The current layout tree references `ComputedTextBlock`. Node state uses `EmSize` and `RemSize`. These references matter only when evaluating reuse of stock layout code. V1 requires no text functionality. | B1, B2, Request · cited · high |
| Widget behavior | `bevy_ui_widgets` depends on `bevy_ui` and `bevy_text`. Checkbox handles pointer, keyboard, disabled and accessibility state. Slider uses computed geometry, global transforms and drag events. Feathers adds UI rendering dependencies. A painted checkbox and a keyboard-operable checkbox have different costs and semantics. | B4 · cited · high |
| Rendering | Upstream already computes rounded and inset box fields, selects elliptical corners, approximates ellipse distance and uses alpha coverage. It sorts by stack index, batches compatible items and tracks changes to layout, clip, camera, visibility and transform. An unchanged child whose parent scrolls tests whether retained state stays valid. | B5, D9 · cited · high |

[Incremental UI layout updates #25653](https://github.com/bevyengine/bevy/pull/25653) and [Retain UI render world data #24893](https://github.com/bevyengine/bevy/pull/24893) merged. The latter describes further phase-item retention as follow-up work. Cached layout, retained render entities, skipped uploads and skipped rasterization are separate claims. [D8, D9, B5 · cited · high]

**V1 integration** — Stock Bevy UI supplies the layout and transform behavior George wants to retain. Its internal text dependencies do not introduce a requirement for SDF text support. Extracting a shared layout crate is outside v1. [Request, B1–B3 · cited · high]

### Comparable renderers and recent techniques

| Precedent | Technique with evidence | Where the comparison changes | Confidence |
|---|---|---|---|
| Bevy Luma | Separate layout, engine, style and interaction crates. Its batch path tracks changes, can skip clean preparation, and draws indexed instance ranges. The shader combines rounded or cut corners, clipping, border and shadow coverage. | A close Bevy example. Changes to paint, measurements and ancestor state have separate invalidation paths. Its broader world-space and text features and manifest do not prove a minimal transitive dependency graph or a speed advantage. | T4, T5, I2, I3, I5 · cited · high |
| bevy_smud | Shared mesh quads, generated field/fill shaders and indexed component data. Optional CPU distance callbacks enable precise picking. The UI path uses Bevy node, transform and stack types. | A rounded or hollow hit target distinguishes bounds picking from field picking. The UI adapter uses the same UI dependency chosen for v1. | E3–E5 · cited · high |
| bevy_vector_shapes | Rectangle-specific data includes corner radii and a transform. Its 2D extraction clears and repopulates an instance map and caches sort information. | Useful shape submission precedent. World-space sort keys and UI stack order have different semantics. | E6, E7 · cited · high |
| Skia Graphite | One analytic render step encodes multiple filled, stroked and hairline variants in instance attributes. It checks intersecting AA insets. | Grouping related shapes can reduce pipeline changes. Very narrow stroked boxes expose overlapping coverage ramps. No timing here establishes a win over specialized shaders. | E8 · cited · high |
| Vello | Sparse strips flatten and bin paths on CPU, encode boundary coverage and compact solid spans. The GPU path uploads opaque and alpha strips. Its experimental compute pipeline builds per-tile work lists. | A complex path, large solid panel and tiny analytic circle amortize preprocessing differently. This is path rasterization evidence, not an SDF benchmark. | E0–E2, W5 · cited · high |
| Firefox WebRender | Picture caching tracks damaged tile regions. The compositor registers occluders and tests tiles. Batching accounts for overlap. | A stationary panel with one changing control can reuse regions. Continuous movement can change many tiles. A compositor surface has stronger coverage guarantees than an arbitrary rounded widget. | W0, W1, W3 · cited · high |
| Lipschitz Pruning, Eurographics 2025 | Barbier et al. simplify hard and smooth constructive solid geometry (CSG) trees per region. The compute shader passes active nodes from parent cells to children. | Primarily evaluated for repeated 3D sphere tracing. For one analytic primitive per UI quad there is no expression tree to prune. A large compound icon is a different case. | T3, I0, I1 · cited · high |
| msdfgen | Multi-channel texture fields preserve sharp corners better than a single sampled channel. Median reconstruction and distance range affect the final coverage. | Relevant to repeated fixed vector icons without introducing text. A continuously resized rounded box with changing radii has a different reuse pattern. | M6 · cited · high |

### Distance, coverage and work elimination

1. **Shape math.** A circle's field is distance from center minus radius. Offsetting a field moves the contour. A narrow band around zero can express an outline. Gaul describes shared shape attributes and runtime sprite atlases, with memory and bookkeeping costs. Analytic shape evaluation and sampled atlas lookup are distinct mechanisms. [U11, U14, M6 · cited · high]
2. **Exactness.** A field can describe the right zero contour while giving inaccurate stroke distances. At a square corner with outside offsets (3, 4), the Euclidean distance is 5 and the maximum-axis distance is 4. Both classify the point as outside. They disagree for a 4.5-unit outline. Bevy uses a maximum-axis expression for square corners and an approximation for elliptical corners. [B5, U15 · cited calculation · high]
3. **Antialiasing.** Upstream uses a fixed distance ramp and documents earlier derivative artifacts. WGSL defines `fwidth` via absolute screen derivatives and requires uniform control flow for reliable results. Under a nonuniform scale, the same local distance can span different pixel widths by direction. A rotated, subpixel stroke at multiple display scales distinguishes crisp coverage from a correct silhouette alone. [B5, M5, D10 · cited inference · medium]
4. **Composition.** Mercury describes space folding and Boolean operations and distinguishes distance bounds from exact fields. Repeated coordinates describe geometry, while repeated interactive widgets still need distinct identities. A displaced shape crossing a cell seam challenges nearest-cell assumptions. [U15, B4 · cited inference · medium]
5. **Spatial pruning.** For two 1-Lipschitz fields over a tile of radius R, each value can change by at most R from the center. A center gap greater than 2R preserves the winner of a hard minimum throughout the tile. The cited smooth operator also includes blend width k in its threshold. A 16 × 16 square has R ≈ 11.31 pixels, so a 20-pixel gap alone cannot certify dominance. A warped or rescaled field needs a valid bound in the comparison coordinates. This proof concerns operands of one field, not two independently blended widgets. [T3, I1 · cited derivation · high]

### Quilez’s 2D SDF references

All nine articles were readable in the browser. The formulas give correctness checks and possible optimizations. Their speed on the target GPUs remains unmeasured.

| Question | Finding and example | Evidence |
|---|---|---|
| Can shape math be shared across pixels? | The star example separates angular constants from point-dependent work. A segment with coincident endpoints makes the projection denominator zero, so the published formula assumes a nonzero segment. | U1 · cited analysis · high |
| Where does the gradient come from? | Analytic functions return a distance and its local direction together. A hard minimum selects the winning pair. A smooth minimum blends the directions. A circle center has no unique outward direction, and a local gradient alone says nothing about a whole tile. | U2 · cited analysis · high |
| Are maximum-axis distances interchangeable with Euclidean ones? | The L∞ catalogue measures distance in a different metric. The 3–4 corner example above shows why an outline can change even when the fill agrees. | U1, U3 · cited · high |
| How tight can connector bounds be? | The quadratic Bézier example includes coordinate extrema between the endpoints. For control points (0,0), (50,100), (100,0), the curve peaks at y = 50. Endpoint bounds miss the arch and the control hull extends to y = 100. This is the centerline before stroke and antialiasing. | U4 · cited calculation · high |
| When is repetition unsafe? | With varying sizes, a neighboring cell can contain the nearest shape. Checking only the current cell can overestimate the distance even if the point is still in that cell. | U5 · cited · high |
| How do rounded corners compare? | Circular, parabolic, cosine and cubic profiles differ in curvature and diagonal extent. Equal radius parameters alone do not match their apparent shape. | U6 · cited · high |
| Which Boolean operations preserve distance? | A minimum can preserve the union silhouette while giving incorrect interior distances, affecting inset borders. For XOR with distinct crossing boundaries, distance magnitude comes from the nearer boundary and sign from membership parity. Coincident boundaries need separate consideration. | U7, U8 · cited analysis · high |
| How far does smoothing reach? | For positive input k, Quilez’s quadratic correction vanishes when the field gap reaches 4k, and the cubic correction at 6k. For k = 2 and a gap of 9, only the cubic of these two still blends. Exponential smoothing has no finite exact cutoff in real arithmetic. | U9 · cited calculation · high |

**Implication for tile pruning.** The blend width in the preceding 2R argument is the gap beyond which the operator exactly equals the hard minimum. For Quilez’s quadratic parameterization, a center gap above 2R + 4k suffices under the same 1-Lipschitz assumptions. For the cubic it is 2R + 6k. These values concern differences between fields, not pixel padding around the shape. [U9, I1 · cited derivation · high]

### Codrops — interactive stroke softness

Guillaume Lanier’s [Shape Lens Blur Effect with SDFs and WebGL](https://tympanus.net/codrops/2024/06/12/shape-lens-blur-effect-with-sdfs-and-webgl/) draws a rounded rectangle on a viewport-sized quad. The fragment shader forms a stroke by subtracting two smooth transitions around the contour. A circular mask centered on the pointer varies the width of those transitions across the shape. The stroke width remains a separate parameter. [U13 · cited · high]

The displayed shader softens the shape’s own edge without sampling neighboring pixels. It cannot blur content behind a translucent panel. For a bounded widget, the soft edge can extend beyond the nominal stroke. A tight bound that ignores this extent could clip the effect as the pointer moves. The article provides no comparative GPU timings, and the effect remains an example outside the agreed v1 requirements. [U13 · cited analysis · medium]

### Shadertoy source inspection

George opened all three examples in Safari. Each showed one Image pass, with no Common or Buffer passes. The observations below come from the GLSL displayed in those tabs. No code was copied into the project or benchmarked. [U16–U18 · cited · high]

- **Shape composition and soft shadows.** Maarten combines primitive fields with Boolean and smooth operations. Fill and inner border reuse one scene distance. Ambient occlusion uses five scene samples, including the center again. Each of three lights rejects pixels outside its range before a shadow loop of up to 64 scene evaluations. The source therefore permits up to 192 shadow evaluations per pixel before accounting for early exits. That figure is a loop bound, not a measured cost. The shadow workload is separate from the cost of drawing the shapes. [U16 · cited calculation · high]
- **Dashed connectors.** wutzhuhn projects onto a segment, shifts by the animated offset, finds the repeating interval and clamps to its filled portion. Distance to that point minus the radius gives rounded dashes without a loop over dashes. The initial projection is clamped before the periodic adjustment. A shifted interval can therefore place the final point beyond the segment. Coincident endpoints also give a zero divisor. These cases distinguish the example from strictly clipped UI lines. [U17 · cited analysis · high]
- **Quadratic Bézier distance and gradient.** Quilez solves the closest-point cubic, compares squared distances for the competing candidates and reuses the winning displacement for the gradient. Despite the description, the returned distance is the nonnegative square root, with no side sign. Subtracting a radius gives a stroke field. The direction calculation divides by distance on the curve, and a midpoint control point makes the quadratic coefficient vanish. The optional cancellation workaround is disabled in the displayed code. The comparison using screen derivatives is commented out, so the example does not establish a performance advantage. [U18 · cited analysis · high]

### Recovered optimization discussion

George asked about full-screen evaluation versus bounded quads for a whiteboard with many complex widgets, then asked about axis-aligned bounding boxes (AABBs), performance parity, derivatives and branching. The May replies favored bounded quads for independent controls. The October roadmap explicitly assumed a full-screen renderer. Its ranking is conditional on that assumption. Neither response supplied matched timings. George subsequently required fullscreen SDF rendering during Define. [Chat, May 24–25 and October 10 · cited · high]

**Why the comparison matters.** A rasterized quad restricts fragment generation geometrically. A per-pixel AABB check inside a full-screen loop still visits every candidate before rejecting it. A tile list restricts the candidates visited, while a full-screen pass can still invoke its shader on an empty tile. Skipping a list, skipping a tile's dispatch and skipping the entire frame have different costs. [Chat, E2, W5 · cited inference · high]

**Illustration, not a benchmark.** Assume 1,000 disjoint 32 × 32 shapes aligned to a 16 × 16 grid in a 1920 × 1080 viewport, no effect padding and one sample per pixel. A naive full-screen scan considers 2,073,600,000 pixel–shape pairs. Checking each AABB in that scan leaves the same number of box tests. Tight quads cover 1,024,000 samples. Perfectly aligned tile lists have 4,000 occupied tiles and 1,024,000 candidate evaluations. Shifting every box by one pixel in each axis can raise entries from four to nine per box, or 2,304,000 candidate evaluations before fine rejection, assuming no clipping. Equal evaluation counts omit bin construction, empty pixels, memory traffic, blending and fragment execution details. [Chat · ASSUMPTION for scene · low, arithmetic · high]

| Prior proposals, grouped in the order of the October summary | Evidence and unresolved trade-off |
|---|---|
| 1–4. Viewport rejection, tile lists, conservative bounds and spatial indexing, empty-tile skipping | Panning over a sparse board can exclude whole regions. A connector crossing the viewport with both ends outside defeats endpoint-only tests. A long diagonal can touch a small fraction of its bounding box. Count visible candidates, tile references and actual field evaluations separately. [Chat, E2, W0 · cited inference · medium] |
| 5–6. Dirty regions, cached widgets and zoom-dependent detail | A static inspector, a moving selection and continuous zoom expose different invalidation patterns. Old and new extents matter for movement. A tiny control may still be interactive. No permission to drop visible details or shrink hit areas was given. [Chat, W0, I5, B4 · cited inference · medium] |
| 7–10. Simplify expression trees, reject individual candidates, bin and dispatch on GPU, specialize expensive fields | A Boolean group, a list of independent translucent controls and an opaque stack have different legal reorderings. Grouping by type can violate paint order. GPU binning incurs list construction and storage even when the fields are cheap. [Chat, W4, C1, E2, E3 · cited inference · medium] |
| 11–12. Screen derivatives and analytic gradients | The pasted contour shader divides a field by its screen-gradient magnitude to estimate local pixel distance. This differs from using derivatives to prove an entire region is empty. A local slope is not a bound across a seam. The gain depends on whether extra samples are avoided. Fragment derivatives also have control-flow constraints. [Chat, M5, W4 · cited inference · high] |
| 13–15. Workgroup or subgroup cooperation, reduced-resolution effects, precision and bandwidth | The pruning implementation shares active nodes. That does not establish a portable subgroup width or benefit for simple controls. Lower resolution may blur thin outlines. Reduced precision can lose small offsets at large canvas coordinates. Neither visual trade-off is approved. [Chat, I1, C0 · cited for precedent · high, ASSUMPTION for impact · low] |

**Branching experiment from the thread.** Compare evaluating every tile candidate, testing every candidate's influence bounds per pixel, and testing only expensive candidates. The prior assistant predicted the third might win. The comparison remains open. Cheap circles, dense rounded panels, mixed overlapping controls and expensive curves vary both the work saved and how often neighboring lanes disagree. A branch that rejects a whole tile is different from one cutting across a curved edge. Compare identical pixels and include list-building time. The thread contains no GPU evidence for a universal ordering. [Chat, October 10 final exchange · cited for proposal · high, predicted speedup · ASSUMPTION · low]

### What the two-pass PDF establishes

The supplied seven-page explanation attributes the technique to Mike Turitzin. Previous depth predicts candidates. They draw from the current view into fresh depth. Rejected candidates are retested against current partial depth before presentation. The completed depth informs the next frame. Extra candidates cost work. Incorrect rejection loses visible detail. Bevy already documents an early and late depth prepass with a hierarchical depth buffer for meshes. It requires a depth prepass and is disabled by default. [PDF pp. 1–7, B6 · cited · high]

**A concrete UI counterexample.** In ordinary source-over blending, the backdrop coefficient is 1 − source alpha. At a 50% covered edge of an 80% opaque panel, effective alpha is 0.4. The backdrop still contributes 60% of its premultiplied color. At a clipped-out corner it contributes 100%. Using the whole panel rectangle as opaque loses both pixels. Using a bounding rectangle to locate possible work and using it to prove opaque coverage require opposite guarantees. [C1, B5, PDF p. 4 · cited calculation · high]

| Situation | What can be inferred | Evidence |
|---|---|---|
| Fully opaque foreground with a solid interior | A background region completely inside that interior contributes zero under normal source-over. Bounds must include the background's visible strokes, effects and AA fringe. | C1, W3, PDF · cited inference · high |
| Transparent stack, holes, clipped corners or soft shadows | A nearer bounding box alone proves nothing about complete coverage. Reordering two differently colored translucent layers can change output. | C1, I3, W1 · cited · high |
| Scrolling, dragging, resize or sudden removal | Yesterday's visibility alone misses newly exposed pixels. A temporal method must account for exposure in the current image. Dirty-region tracking and temporal depth prediction solve different problems. | PDF pp. 2–7, W0 · cited · high |
| Small controls with little overlap | Setup, depth traffic and extra passes may cost more than evaluating cheap fields. The break-even point is unknown. | ASSUMPTION · low |

**Applicability to fullscreen 2D shapes** — Bevy’s existing mesh visibility test cannot distinguish overlapping shapes inside one fullscreen surface. A 2D adaptation can use stacking order and current opaque coverage to decide which contributions are hidden. History predicts which regions to examine first. Both passes determine visibility before final composition in the original paint order. Use the completed result as the next prediction. Missing or invalid history must give the same image as evaluating the current scene from scratch. [PDF pp. 1–7, B5, B6, C1 · cited inference · medium]

An opaque rectangle with a circular cutout illustrates why the final composite matters. Testing the rectangle alone would hide the background inside the hole. An apparently hidden shape can still cast a shadow outside the covering region or change a smooth join. Preserve those contributions. The [B4 comparison](../../../specs/008-bevy-sdf-ui/coverage.md#branching-comparisons-and-safeguards) tests whether history saves enough work over current-frame spatial filtering to justify its extra cost. [PDF p. 4, U9, U16, C1 · cited inference · medium]

## Market & Context

- Existing choices include native Bevy panels and headless controls, custom UI materials, standalone vector shapes, and a separate SDF UI framework. Requests for shader reuse and better inset borders show friction with specific current functionality. They do not quantify willingness to migrate to a new widget API. [B4, B5, D6, D7, T4, E6 · cited · medium]
- Stock Bevy UI already supplies layout and rounded panels. The requested shape catalogue and Boolean compositions go beyond the stock panel behavior examined here. [Request, B5 · cited · high]
- The inspected upstream discussion search surfaced a text-oriented result and a loading warning. It is weak evidence for shapes. Searches included open and closed issues and PRs for SDF UI, render separation, layout and occlusion. Search result counts are not user counts. [A7–A12 · cited · medium]

## Data & Constraints

- **Published measurement.** The author of [Retain UI render world data #24893](https://github.com/bevyengine/bevy/pull/24893) reported 48.29 → 45.16 ms median frame time on `many_buttons`, a 3.13 ms reduction (6.48%). This describes that patch and setup. It is neither a shader timing nor a forecast for the proposed UI. [D9 · cited · medium]
- **Scale illustration.** Upstream's example defaults to 110 × 110 = 12,100 buttons, optional text, icons every fourth button and optional forced relayout. Luma's listed eleven four-float attributes alone amount to 176 bytes per instance. At one such payload per button a full upload would be 2,129,600 bytes per frame or 127.8 MB/s at 60 Hz. This is hypothetical arithmetic, excluding staging and other data. Luma can skip clean updates. [B7, I2 · cited calculation · high for arithmetic, ASSUMPTION for workload · low]
- **Mobile.** Apple describes on-chip tile blending and hidden-surface removal for opaque fragments. Its bandwidth model makes extra attachment loads and stores material to comparisons. It does not establish equivalent behavior across Android GPUs or that blended SDF fragments receive opaque rejection. [C0 · cited · high]
- **Comparable evidence still missing.** The following cases distinguish plausible bottlenecks. They are research questions, with no approved targets or benchmark results. [ASSUMPTION · medium]

| Same content on both paths | What would distinguish the explanations |
|---|---|
| Idle grid, one hover change, forced Flexbox relayout | CPU layout, extraction, sort and preparation time separately, changed nodes, bytes uploaded |
| Equal widget count at different pixel sizes and overlap | GPU time, covered fragments, transparent overdraw, draw and pipeline changes |
| Opaque modal versus translucent modal, then fast removal | Cost including visibility passes and current-frame pixel differences against drawing everything |
| Rotated thin borders, nonuniform scaling, nested scroll clips | Coverage errors, clipped fringes, stale pixels and pointer hits in empty corners |
| Repeated icons versus changing compound paths | Cache hit rate, memory, pruning or binning time and saved field evaluations |
| Same sustained animation on desktop and mobile | Median and tail frame times, sustained power or thermal changes, attachment traffic where observable |

A fair comparison would hold resolution, scale, colors, coverage quality, ordering, backend, build profile and input trace constant. On the common subset, the comparator is clean upstream main and the same revision plus the candidate. A shape with no native equivalent needs a separately identified reference. A GPU-only win can coexist with slower whole frames. [B5, B7, D8, D9 · cited inference · medium]

## Evidence Against the Idea

- The stock renderer already handles the most common rounded panel case with distance math. An additional renderer has no demonstrated advantage on that case. [B5 · cited · high]
- Aggressive optimizations depend on mutually different workloads. A single primitive has no CSG tree to prune. A translucent overlay leaves the background visible. A constantly changing screen offers less opportunity to reuse unchanged regions. [W0, I1, C1 · cited inference · high]
- No inspected source demonstrates end-to-end superiority for this precise combination of desktop and mobile hardware, shapes and dependency constraints. [Evidence set below · cited · medium]

## Gaps & Open Questions

George resolved the scope questions in [Define](problem.md). Fullscreen SDF rendering and existing Bevy UI layout are required. The agreed hardware, workloads and targets are recorded in [Success Metrics](problem.md#success-metrics). Matched timings and image comparisons remain unmeasured.

## Sources

### Local evidence

- **Request** — George's research request and subsequent scope corrections in this conversation, 2026-12-20. **Intake** — [original note](intake.md).
- **Chat** — [SDF Rendering optimizations](https://chatgpt.com/c/6a134054-85a8-83eb-936a-3665e5743918), chatgpt.com · confirmed-by-user. Read through the desktop conversation connector by exact ID, 11 exchanges across two pages, May 24–25 and October 10, 2026 UTC. The long summary reached the connector’s 20,000-character message limit. The signed-in browser subsequently recovered the full roadmap, including the 34 numbered items recorded in the [expanded v1 catalogue](../../../specs/008-bevy-sdf-ui/coverage.md). Prior model responses are hypotheses. No embedded links were followed.
- **PDF** — `Two-pass-GPU-occlusion-culling.pdf`, supplied local document, all seven pages via PDFKit. Secondary explanation. No original thread or raw benchmark verified.
- **B** — Fix start of non-spatial sounds playing at the wrong rate (#26793), `addd6a482`, upstream main as observed on the research date. Paths below are relative to that Git tree.
- **B1** — `crates/bevy_ui/Cargo.toml`, `src/ui_node.rs` within that crate, especially ComputedNode, Node requirements and Display::DEFAULT.
- **B2** — `crates/bevy_ui/src/layout/{mod,convert,layout_tree,tests}.rs`, including child_style_change_invalidates_parent_cache, calc_layout_applies_scale_factor and move_node_with_uitransform.
- **B3** — `crates/bevy_ui/src/{lib,ui_transform}.rs`, `examples/ui/ui_transform.rs`.
- **B4** — Cargo manifests in `crates/{bevy_ui_widgets,bevy_feathers,bevy_ui_render}` and `crates/bevy_ui_widgets/src/{checkbox,slider}.rs`.
- **B5** — `crates/bevy_ui_render/src/{ui.wesl,extract_layout.rs,lib.rs,pipeline.rs}`, especially sd_rounded_box, antialias, draw_uinode_background and prepare_uinodes.
- **B6** — `crates/bevy_render/src/occlusion_culling/mod.rs`, OcclusionCulling documentation.
- **B7** — `examples/stress_tests/many_buttons.rs`, Args and grid loops.
- **Local** — Reduce mesh gradient color and bounds work, `961d58e0a`, compared with B using Git diff.

### External source register

Host and policy appear above each group. Initial command-line requests used a pinned public IPv4 address, verified the connected address, sent no credentials and followed no redirects. GitHub API queries are discovery records. Implementation URLs pin the revision inspected. HTTP success alone does not establish access to substantive content. Unavailable entries carry no technical weight. The GitHub issue and PR links in the prose are human-readable aliases on github.com (allowlisted) for D3–D5, D8 and D9. The separate browser check requested by George verified U1–U9 using the slash-terminated article URLs. Browser navigation did not expose peer addresses. The initial Shadertoy requests returned HTTP 403. The user-opened Safari tabs provided the source for U16–U18. The initial Codrops request returned HTTP 403. The requested browser check verified the article and inline GLSL. The separate demo was not tested. GM Shaders discusses distortions with accuracy trade-offs [U10 · cited · medium]. Its lighting tutorial [U12] supplies no performance evidence for these controls.

#### chatgpt.com · confirmed-by-user

- **U0** — Public page shell only. Conversation recovered separately via Chat. [HTTP 200](https://chatgpt.com/c/6a134054-85a8-83eb-936a-3665e5743918)

#### iquilezles.org · confirmed-by-user

- **U1** — [2D distance functions](https://iquilezles.org/articles/distfunctions2d/) · verified in browser.
- **U2** — [2D distance and gradient functions](https://iquilezles.org/articles/distgradfunctions2d/) · verified in browser.
- **U3** — [2D distance functions in L-infinity norm](https://iquilezles.org/articles/distfunctions2dlinf/) · verified in browser.
- **U4** — [2D axis aligned bounding boxes](https://iquilezles.org/articles/bboxes2d/) · verified in browser.
- **U5** — [Domain repetition](https://iquilezles.org/articles/sdfrepetition/) · verified in browser.
- **U6** — [Rounded boxes](https://iquilezles.org/articles/roundedboxes/) · verified in browser.
- **U7** — [Interior SDFs](https://iquilezles.org/articles/interiordistance/) · verified in browser.
- **U8** — [XOR SDFs](https://iquilezles.org/articles/sdfxor/) · verified in browser.
- **U9** — [Smooth minimum](https://iquilezles.org/articles/smin/) · verified in browser.

#### mini.gmshaders.com · confirmed-by-user

- **U10** — Xor, Signed Distance Fields. Public excerpt only, including distortion and accuracy caveats. [HTTP 200](https://mini.gmshaders.com/p/sdf)
- **U11** — Xor, SDF Tricks. Circle and box fields. [HTTP 200](https://mini.gmshaders.com/p/gm-shaders-mini-sdf-tricks)
- **U12** — Xor, Lights. Lighting and weak-contribution precision reference for U12. [HTTP 200](https://mini.gmshaders.com/p/gm-shaders-mini-lights)

#### tympanus.net · confirmed-by-user

- **U13** — Guillaume Lanier, June 12, 2024. [Shape Lens Blur Effect with SDFs and WebGL · verified in browser](https://tympanus.net/codrops/2024/06/12/shape-lens-blur-effect-with-sdfs-and-webgl/)

#### randygaul.github.io · confirmed-by-user

- **U14** — Gaul, 2D Rendering with SDFs and Atlases, 2025. [HTTP 200](https://randygaul.github.io/graphics/2025/03/04/2D-Rendering-SDF-and-Atlases.html)

#### mercury.sexy · confirmed-by-user

- **U15** — Mercury, hg_sdf. Operators and bounds. [HTTP 200](https://mercury.sexy/hg_sdf/)

#### www.shadertoy.com · confirmed-by-user

- **U16** — 2d signed distance functions · Maarten · 2015-08-17 · displayed license CC-BY-NC-SA-4.0 · [GLSL verified in Safari](https://www.shadertoy.com/view/4dfXDn)
- **U17** — Dashed Line - distance 2D · wutzhuhn · 2022-08-31 · displayed license CC-BY-NC-SA-4.0 · [GLSL verified in Safari](https://www.shadertoy.com/view/Ntyczt)
- **U18** — Quadratic Bezier - gradient 2D · iq · 2022-10-18 · displayed license MIT · [GLSL verified in Safari](https://www.shadertoy.com/view/DdlGD8)

#### api.github.com · confirmed-by-user

- **A0** — commits [HTTP 200](https://api.github.com/repos/linebender/vello/commits?per_page=1)
- **A1** — commits [HTTP 200](https://api.github.com/repos/johanhelsing/bevy_smud/commits?per_page=1)
- **A2** — commits [HTTP 200](https://api.github.com/repos/james-j-obrien/bevy_vector_shapes/commits?per_page=1)
- **A3** — commits [HTTP 200](https://api.github.com/repos/bevyengine/bevy/commits?per_page=1)
- **A4** — commits [HTTP 200](https://api.github.com/repos/google/skia/commits?per_page=1)
- **A5** — commits [HTTP 200](https://api.github.com/repos/linebender/kurbo/commits?per_page=1)
- **A6** — commits [HTTP 200](https://api.github.com/repos/DioxusLabs/taffy/commits?per_page=1)
- **A7** — bevy+is:pr+SDF+UI&per_page=12 [HTTP 200](https://api.github.com/search/issues?q=repo:bevyengine/bevy+is:pr+SDF+UI&per_page=12)
- **A8** — bevy+is:issue+SDF+UI&per_page=12 [HTTP 200](https://api.github.com/search/issues?q=repo:bevyengine/bevy+is:issue+SDF+UI&per_page=12)
- **A9** — bevy+is:pr+UI+render+split&per_page=12 [HTTP 200](https://api.github.com/search/issues?q=repo:bevyengine/bevy+is:pr+UI+render+split&per_page=12)
- **A10** — bevy+is:issue+UI+layout+crate&per_page=12 [HTTP 200](https://api.github.com/search/issues?q=repo:bevyengine/bevy+is:issue+UI+layout+crate&per_page=12)
- **A11** — bevy+is:pr+occlusion+culling+UI&per_page=12 [HTTP 200](https://api.github.com/search/issues?q=repo:bevyengine/bevy+is:pr+occlusion+culling+UI&per_page=12)
- **D0** — 237b71a3e096c648a704bae0c2608747e66e6f30 [HTTP 200](https://api.github.com/repos/linebender/vello/git/trees/237b71a3e096c648a704bae0c2608747e66e6f30?recursive=1)
- **D1** — 1cc29a1d12df50c481f6b8bc3be5c53cfa6394f2 [HTTP 200](https://api.github.com/repos/johanhelsing/bevy_smud/git/trees/1cc29a1d12df50c481f6b8bc3be5c53cfa6394f2?recursive=1)
- **D2** — 3ff21ecbbd0257a39e365e582e5898c09bd8b2a4 [HTTP 200](https://api.github.com/repos/james-j-obrien/bevy_vector_shapes/git/trees/3ff21ecbbd0257a39e365e582e5898c09bd8b2a4?recursive=1)
- **D3** — Geometric primitives for UI [HTTP 200](https://api.github.com/repos/bevyengine/bevy/issues/14187)
- **D4** — Geometric primitives in UI (canvas / gizmo equivalent) [HTTP 200](https://api.github.com/repos/bevyengine/bevy/issues/20787)
- **D5** — bevy ui layout (ui_layout_system) calculations are very slow [HTTP 200](https://api.github.com/repos/bevyengine/bevy/issues/22909)
- **D6** — Better inset border SDF [HTTP 200](https://api.github.com/repos/bevyengine/bevy/issues/25312)
- **D7** — Extract common UI shader code from `ui.wgsl` for reuse in custom materials [HTTP 200](https://api.github.com/repos/bevyengine/bevy/issues/19165)
- **D8** — Incremental UI layout updates [HTTP 200](https://api.github.com/repos/bevyengine/bevy/issues/25653)
- **D9** — Retain UI render world data. [HTTP 200](https://api.github.com/repos/bevyengine/bevy/issues/24893)
- **D10** — anti-alias outside the edges of UI nodes, not across them [HTTP 200](https://api.github.com/repos/bevyengine/bevy/issues/17631)
- **D11** — Ignore clicks on uinodes outside of rounded corners [HTTP 200](https://api.github.com/repos/bevyengine/bevy/issues/14957)
- **C3** — repositories [HTTP 200](https://api.github.com/search/repositories?q=lipschitz+pruning)
- **C4** — repositories [HTTP 200](https://api.github.com/search/repositories?q=sdf+pruning+gpu)
- **C5** — repositories [HTTP 200](https://api.github.com/search/repositories?q=bevy+sdf+ui)
- **C6** — repositories [HTTP 200](https://api.github.com/search/repositories?q=bevy+ui+taffy)
- **C7** — commits [HTTP 200](https://api.github.com/repos/Chlumsky/msdfgen/commits?per_page=1)
- **M0** — commits [HTTP 200](https://api.github.com/repos/wbrbr/LipschitzPruning/commits?per_page=1)
- **M1** — commits [HTTP 200](https://api.github.com/repos/Abdellah-Haffout/bevy_luma/commits?per_page=1)
- **M2** — commits [HTTP 200](https://api.github.com/repos/vizia/vizia/commits?per_page=1)
- **M3** — commits [HTTP 200](https://api.github.com/repos/rive-app/rive-runtime/commits?per_page=1)
- **T0** — b3c5fee4d951ad8942775206d111cd421d2ef31c [HTTP 200](https://api.github.com/repos/wbrbr/LipschitzPruning/git/trees/b3c5fee4d951ad8942775206d111cd421d2ef31c?recursive=1)
- **T1** — 551fca4b4d4d3466018c51bf0a62c41837748404 [HTTP 200](https://api.github.com/repos/Abdellah-Haffout/bevy_luma/git/trees/551fca4b4d4d3466018c51bf0a62c41837748404?recursive=1)
- **T2** — b89051d848f19ccc68c3b832fdae9d78c4444b60 [HTTP 200](https://api.github.com/repos/rive-app/rive-runtime/git/trees/b89051d848f19ccc68c3b832fdae9d78c4444b60?recursive=1)
- **R0** — src&per_page=1 [HTTP 200](https://api.github.com/repos/mozilla-firefox/firefox/commits?path=gfx/wr/webrender/src&per_page=1)
- **R1** — src&per_page=1 [HTTP 200](https://api.github.com/repos/linebender/vello/commits?path=vello_gpu/src&per_page=1)
- **R2** — bevy_ui_render&per_page=1 [HTTP 200](https://api.github.com/repos/bevyengine/bevy/commits?path=crates/bevy_ui_render&per_page=1)

#### github.com · allowlisted

- **A12** — discussions [HTTP 200](https://github.com/bevyengine/bevy/discussions?discussions_q=SDF+UI)

#### raw.githubusercontent.com · confirmed-by-user

- **E0** — ARCHITECTURE.md [HTTP 200](https://raw.githubusercontent.com/linebender/vello/237b71a3e096c648a704bae0c2608747e66e6f30/ARCHITECTURE.md)
- **E1** — strip.rs [HTTP 200](https://raw.githubusercontent.com/linebender/vello/237b71a3e096c648a704bae0c2608747e66e6f30/vello_common/src/strip.rs)
- **E2** — coarse.wgsl [HTTP 200](https://raw.githubusercontent.com/linebender/vello/237b71a3e096c648a704bae0c2608747e66e6f30/research/vello_shaders/shader/coarse.wgsl)
- **E3** — render.rs [HTTP 200](https://raw.githubusercontent.com/johanhelsing/bevy_smud/1cc29a1d12df50c481f6b8bc3be5c53cfa6394f2/src/render.rs)
- **E4** — ui.rs [HTTP 200](https://raw.githubusercontent.com/johanhelsing/bevy_smud/1cc29a1d12df50c481f6b8bc3be5c53cfa6394f2/src/ui.rs)
- **E5** — picking_backend.rs [HTTP 200](https://raw.githubusercontent.com/johanhelsing/bevy_smud/1cc29a1d12df50c481f6b8bc3be5c53cfa6394f2/src/picking_backend.rs)
- **E6** — render_2d.rs [HTTP 200](https://raw.githubusercontent.com/james-j-obrien/bevy_vector_shapes/3ff21ecbbd0257a39e365e582e5898c09bd8b2a4/src/render/render_2d.rs)
- **E7** — rectangle.rs [HTTP 200](https://raw.githubusercontent.com/james-j-obrien/bevy_vector_shapes/3ff21ecbbd0257a39e365e582e5898c09bd8b2a4/src/shapes/rectangle.rs)
- **E8** — AnalyticRRectRenderStep.cpp [HTTP 200](https://raw.githubusercontent.com/google/skia/6b67e1ef21cd42bfdcbbf51ed7e7be230d5b0527/src/gpu/graphite/render/AnalyticRRectRenderStep.cpp)
- **M6** — README.md [HTTP 200](https://raw.githubusercontent.com/Chlumsky/msdfgen/32bd963d1377f107805ca7ab2b729ca54e0285fb/README.md)
- **T3** — README.md [HTTP 200](https://raw.githubusercontent.com/wbrbr/LipschitzPruning/b3c5fee4d951ad8942775206d111cd421d2ef31c/README.md)
- **T4** — README.md [HTTP 200](https://raw.githubusercontent.com/Abdellah-Haffout/bevy_luma/551fca4b4d4d3466018c51bf0a62c41837748404/README.md)
- **T5** — Cargo.toml [HTTP 200](https://raw.githubusercontent.com/Abdellah-Haffout/bevy_luma/551fca4b4d4d3466018c51bf0a62c41837748404/Cargo.toml)
- **I0** — culling.comp.glsl [HTTP 200](https://raw.githubusercontent.com/wbrbr/LipschitzPruning/b3c5fee4d951ad8942775206d111cd421d2ef31c/shaders/culling.comp.glsl)
- **I1** — common_culling.glsl [HTTP 200](https://raw.githubusercontent.com/wbrbr/LipschitzPruning/b3c5fee4d951ad8942775206d111cd421d2ef31c/shaders/common_culling.glsl)
- **I2** — batch.rs [HTTP 200](https://raw.githubusercontent.com/Abdellah-Haffout/bevy_luma/551fca4b4d4d3466018c51bf0a62c41837748404/crates/luma_engine/src/layout/render/batch.rs)
- **I3** — unode_batch.wgsl [HTTP 200](https://raw.githubusercontent.com/Abdellah-Haffout/bevy_luma/551fca4b4d4d3466018c51bf0a62c41837748404/crates/luma_engine/src/layout/render/shaders/unode_batch.wgsl)
- **I4** — mod.rs [HTTP 200](https://raw.githubusercontent.com/Abdellah-Haffout/bevy_luma/551fca4b4d4d3466018c51bf0a62c41837748404/crates/luma_engine/src/layout/core/solver/mod.rs)
- **I5** — invalidation.rs [HTTP 200](https://raw.githubusercontent.com/Abdellah-Haffout/bevy_luma/551fca4b4d4d3466018c51bf0a62c41837748404/crates/luma_engine/src/layout/core/layout_cache/invalidation.rs)
- **I6** — atomic_draw.glsl [HTTP 200](https://raw.githubusercontent.com/rive-app/rive-runtime/b89051d848f19ccc68c3b832fdae9d78c4444b60/renderer/src/shaders/atomic_draw.glsl)
- **I7** — draw.cpp [HTTP 200](https://raw.githubusercontent.com/rive-app/rive-runtime/b89051d848f19ccc68c3b832fdae9d78c4444b60/renderer/src/draw.cpp)
- **I8** — Cargo.toml [HTTP 200](https://raw.githubusercontent.com/Abdellah-Haffout/bevy_luma/551fca4b4d4d3466018c51bf0a62c41837748404/crates/luma_layout/Cargo.toml)
- **W0** — picture.rs [HTTP 200](https://raw.githubusercontent.com/mozilla-firefox/firefox/c1521f4d29dfcebc978d88edbb4983baebd437b0/gfx/wr/webrender/src/picture.rs)
- **W1** — batch.rs [HTTP 200](https://raw.githubusercontent.com/mozilla-firefox/firefox/c1521f4d29dfcebc978d88edbb4983baebd437b0/gfx/wr/webrender/src/batch.rs)
- **W2** — Unavailable. [HTTP 404](https://raw.githubusercontent.com/mozilla-firefox/firefox/c1521f4d29dfcebc978d88edbb4983baebd437b0/gfx/wr/webrender/src/occlusion.rs)
- **W3** — composite.rs [HTTP 200](https://raw.githubusercontent.com/mozilla-firefox/firefox/c1521f4d29dfcebc978d88edbb4983baebd437b0/gfx/wr/webrender/src/composite.rs)
- **W5** — strip.rs [HTTP 200](https://raw.githubusercontent.com/linebender/vello/237b71a3e096c648a704bae0c2608747e66e6f30/vello_gpu/src/render/wgpu/passes/strip.rs)

#### developer.apple.com · confirmed-by-user

- **C0** — Apple WWDC20, Apple GPU architecture. [HTTP 200](https://developer.apple.com/videos/play/wwdc2020/10631/)

#### www.w3.org · confirmed-by-user

- **C1** — W3C Compositing and Blending Level 1, simple alpha compositing. [HTTP 200](https://www.w3.org/TR/compositing-1/)
- **M5** — WGSL §17.6, derivative functions. [HTTP 200](https://www.w3.org/TR/WGSL/)
