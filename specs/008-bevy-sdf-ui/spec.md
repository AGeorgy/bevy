# Feature Specification: Desktop-first fullscreen SDF shapes for Bevy UI

**Feature Branch**: `feature/bevy-sdf-ui`
**Created**: 2026-12-20
**Status**: Draft
**Input**: [Assessment decision](../../.specify/assessments/bevy-sdf-ui/decision.md), [agreed outcomes](../../.specify/assessments/bevy-sdf-ui/problem.md) and George’s revisions.

**Revised 2026-12-21** — The [source comparison and acceptance catalogue](coverage.md) is part of this specification. George’s expanded brief supersedes the earlier limits on shapes, effects, gradient paint and post-baseline optimization. The original 13 categories remain fixed performance inputs. The assessment records the earlier decision and its evidence.

## Clarifications

### Session 2026-12-20

- Q: Which shapes count toward a stress load? → A: Count each primitive with positive viewport coverage after clipping, including fully occluded primitives.
- Q: How is heavy overlap defined? → A: Concentrate centers in the central half of the width and height, keeping sizes and motion comparable.
- Q: Which interactions must meet the frame budget? → A: Check scrolling, zooming, radius changes and nested smooth edits separately.
- Q: What sets the performance parity threshold? → A: Measure stock variation for each scene and device. Flag unstable results as inconclusive.
- Q: What establishes expected smooth Boolean contours? → A: Agree on the mathematical behavior, generate independent reference images and review them visually.

### Session 2026-12-21

- Q: Which appearance options belong in v1 (SDF-01)? → A: Solid fills and adjustable-width strokes, each with independent color, opacity and visibility. The later scope revision adds gradient paint to v1.
- Q: Which shape mix and sizes define the stress loads (SDF-02)? → A: Use the original 13 benchmark types equally, with 60% at 8 px, 30% at 24 px and 10% at 64 px within each type.
- Q: Which showcase scene must meet the frame budgets (SDF-03)? → A: 130 individual shapes and 16 compound examples, resetting the camera before each separately timed interaction.
- Q: Which rule defines smooth Boolean contours (SDF-04)? → A: Default to quadratic smoothing with a finite cutoff. Smooth XOR combines the two softened differences.
- Q: Which cases compare opacity (SDF-05)? → A: Run 18 cases per platform and resolution. Pair only heavy overlap at 100% and 50% opacity.
- Q: When are maximum polygon corner counts and Boolean expression sizes set (SDF-06)? → A: Defer numeric limits until measured. Keep the 100,000-shape case and report unsupported inputs.
- Q: What provisional antialiasing tolerance applies (SDF-07)? → A: Allow at most 5 percentage points of coverage error per pixel within one render pixel of a reference edge. Revisit with actual renders.
- Q: How should collapsed geometry render (SDF-08)? → A: A segment or curve collapsed to a point draws a dot as wide as its stroke. A zero-radius circle disappears. Zero-width strokes and zero-area fills disappear.
- Q: What work may fullscreen rendering skip (SDF-09)? → A: Allow screen tiles and hierarchical rejection when they preserve the full result.
- Q: When and how should performance be measured (SDF-10)? → A: After the renderer works and its output is verified, measure the unoptimized baseline before optimizing. Use the reduced gate B below for the initial baseline. For formal verification repeat each case three times with 5 seconds of warm-up and 30 seconds of measurement each.
- Q: Which distance controls hard Boolean strokes? → A: Use true distance to the final boundary. Approximations are allowed for inspection and conservative rejection.
- Q: How does a translucent polyline cross itself? → A: One stroke contributes once throughout. Separate strokes blend independently.
- Q: Which axes define L∞ distance? → A: Use fixed screen axes even when the shape rotates.
- Q: Can a view mix ordinary Bevy UI visuals with SDF UI? → A: No. An SDF UI view draws only SDF UI. Retain Bevy layout and transforms.
- Q: Is there a limit on rendering passes? → A: No. Prioritize measured end-to-end speed while preserving visual correctness.
- Q: Are layout-only containers valid on an SDF camera? → A: Yes.
- Q: How do strokes respond to scaling and zoom? → A: Scale with the shape by default. Also support fixed screen width.
- Q: How should one shared shape container handle grouping, Boolean operations, smoothing and paint? → A: Use ordinary layout nodes for grouping and one optional operation component for Boolean composition. Preserve child fills by default and blend them at smooth joins unless the container overrides the fill.
- Q: Does sharing a layer merge shapes (SDF-11)? → A: No. Default to ordered drawing. An explicit union defaults to hard union. Smooth union is opt-in and its geometry is independent of paint.
- Q: How does container opacity work (SDF-12)? → A: Composite the contents first, then apply opacity once to the finished group.
- Q: Which transforms do children inherit (SDF-12)? → A: Follow Bevy UI translation, rotation and scale, including fixed-node exceptions.
- Q: How do nested clips combine (SDF-12)? → A: Intersect all active ancestor clips. Respect Bevy UI OverrideClip and fixed-node exceptions.
- Q: How does nonuniform scaling affect stroke thickness (SDF-13)? → A: Transform the entire stroke with the shape by default. Fixed-screen strokes retain their perpendicular width in render pixels.
- Q: Who owns the fill after subtraction (SDF-14)? → A: The retained shape keeps its paint. The cutter contributes no color.
- Q: Who owns the intersection fill (SDF-14)? → A: The first shape supplies the fill. The second acts as a mask.
- Q: Who owns the hard union fill (SDF-14)? → A: The smaller signed distance wins. The first operand wins exact ties.
- Q: Who owns each XOR region (SDF-14)? → A: Each surviving piece retains its own fill. Smooth XOR combines the pieces using smooth-union paint rules.
- Q: Which child cuts which shape? → A: Subtraction uses the last operand child as its base and all earlier operand children as cutters. Other combinations keep left-to-right grouping.
- Q: How do smooth joins and blur combine color? → A: Use linear light and premultiplied alpha, preserving explicit gradient styles.
- Q: How should either camera handle a misplaced UI visual? → A: Skip and report only incompatible visuals. Preserve compatible content and layout on both cameras.
- Q: Can multiple Boolean groups share a live operand? → A: Yes. A single source can supply multiple groups and edits propagate to every use.
- Q: What controls a cutter’s placement when a base contains multiple panels? → A: Its actual parent hierarchy alone. Combining geometry does not reparent the cutter or attach it to any panel.
- Q: Are Boolean inputs painted separately by default? → A: Only the result is drawn by default. A separate drawing of a live source requires an explicit request.
- Q: What happens when a subtraction child is removed or reordered? → A: Use the current hierarchy alone. The last operand child is always the base, all preceding children cut in order, and no role is reserved.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Arrange and inspect shapes (Priority: P1)

A Bevy developer arranges shapes using familiar Flexbox and transforms. In the showcase, they can zoom in on a corner, change its radius, scroll away and return to check how it looks at another scale.

**Why this priority** — The shape catalogue and accurate placement are prerequisites for useful visual comparisons.

**Independent Test** — Open the showcase, inspect the catalogue, adjust shape settings, resize the viewport and compare placements with an equivalent standard layout.

**Acceptance Scenarios**

1. **Given** a fresh showcase, **when** the developer navigates across the area, **then** every shape in FR-002 and FR-011 is reachable and each supported setting has an ordinary example and applicable limit cases.
2. **Given** a rectangle with unequal corners, **when** the developer changes one radius, zooms and scrolls, **then** the selected corner changes, the other valid radii remain intact and no previous outline remains.
3. **Given** a clipped row of shapes, **when** the viewport changes or the parent moves, rotates or scales, **then** shape placement follows the equivalent stock layout and visible edges respect the inherited clip.
4. **Given** a desktop pointer or mobile touch input, **when** the user navigates or adjusts a setting, **then** they can inspect the resulting shape without a text field or a new widget library.
5. **Given** a filled rectangle with a contrasting stroke, **when** the user changes stroke width, color or opacity, **then** the fill settings stay unchanged. Disabling either leaves the other visible. Disabling both leaves the backdrop unchanged.
6. **Given** a stroke initially four render pixels wide, **when** zoom doubles, **then** the default width becomes eight pixels and the fixed screen width remains four pixels.
7. **Given** a circle with a four-render-pixel stroke at unit zoom, **when** its width doubles at unchanged height, **then** the default stroke measures eight pixels at the left and right ends and four at the top and bottom. Rotate the ellipse by 45° after stretching. The same widths follow the major and minor axis ends respectively. In fixed-screen mode verify four pixels along the visible contour normal at both pairs of ends and between them, before and after rotation. Repeat with the stretch inherited from a parent. Compare nominal stroke edges without counting the antialias fringe.

### User Story 2 - Inspect compound contours (Priority: P1)

A developer compares hard and smooth combinations of overlapping shapes, including nested groups, to see which areas remain filled and where holes appear.

**Why this priority** — Correct individual shapes alone cannot demonstrate that a combined contour remains correct during motion.

**Independent Test** — Compare two overlapping circles under all eight operations. Cut a moving circular hole through two joined rectangles and vary the smoothing amount.

**Acceptance Scenarios**

1. **Given** two distinct overlapping shapes, **when** the developer selects hard union, intersection, subtraction or exclusive OR (XOR), **then** the filled region covers either shape, their shared area, the second shape minus the first, or exactly one shape, respectively.
2. **Given** a smooth variant of each operation, **when** the blend amount decreases to zero, **then** the contour converges to the corresponding hard result. At positive amounts, the transition matches the agreed reference, including smooth XOR.
3. **Given** a nested subtraction, **when** the hole crosses a join or a clip boundary, **then** the result follows the grouping and operand order without seams, missing pieces or stale pixels.
4. **Given** independently layered shapes, **when** the front shape moves away, **then** the exposed content appears in the same frame and respects the original stacking order.
5. **Given** a hole cut into a filled shape, **when** only the group stroke is enabled, **then** the outer contour and the hole boundary are outlined, with no strokes on internal operand seams.
6. **Given** a red and a blue circle in one smooth-union container with no paint override, **when** their join is visible, **then** the outer regions retain their colors and the join blends them. Applying a shared fill replaces both colors without changing geometry. Clearing it restores the blend. Disabling color mixing must also leave the smooth silhouette unchanged.
7. **Given** two overlapping opaque circles on the same layer, **when** their draw order reverses, **then** the later circle covers the earlier one in the overlap. Both retain independent contours.
8. **Given** the same circles in an explicit union with one shared fill, **when** no smoothing is selected, **then** one mask has no internal stroke and retains the sharp outer join. Selecting positive quadratic smoothing rounds the join without changing the shared fill. Returning to zero restores the hard outline.
9. **Given** a blue circle followed by a red rectangle, **when** subtracting the circle, **then** the hole reveals the backdrop and the remaining fill stays red up to the cut. Recoloring the cutter leaves the image unchanged.
10. **Given** a red rectangle intersected with a blue circle, **when** the operands swap, **then** the shared region changes from red to blue with identical coverage.
11. **Given** equal red and blue disks centered at (−3, 0) and (3, 0) with radius 5, **when** applying hard union with red first, **then** samples at x = −1, 0 and 1 on the horizontal axis are red, red and blue respectively. Reversing the inputs changes only the tied sample among these three.
12. **Given** overlapping red and blue disks, **when** applying hard XOR, **then** the red-only region stays red, the blue-only region stays blue and the shared interior is empty. Smooth XOR must match the painted smooth union of the two opposite smooth differences.
13. **Given** a stroke-only disk and a red disk in a hard union with no paint override, **then** the first disk’s winning region is transparent and the second’s is red. No operand outline appears. Applying a group fill covers both lobes. Clearing it restores the prior appearance.
14. **Given** children [A, B, C] with separate circular cutters A and B inside rectangle C, **when** applying subtraction, **then** both holes are present and the rectangle supplies the surviving paint. For smooth cuts compare with D(B,D(A,C)).
15. **Given** one subtraction whose base is the union of two panels and whose cutter is a sibling ring, **when** only the left panel moves with the parent fixed, **then** the ring stays in its parent-relative position. Recompute the cut against the updated union. Preserve the ring’s center wherever the base covers it. Moving the common parent carries both panels and the cutter together.
16. **Given** a scrolling panel containing a blue rectangle minus a ring, **when** its clip crosses the ring, **then** neither the blue rectangle nor the ring’s cut is visible outside the panel. Revealing the rest restores the complete cut without a new stroke along the clip.
17. **Given** ordered subtraction children [ring, rectangle, empty layout node], **then** the rectangle remains the base. Adding another reference to the same ring at the end makes that occurrence the base. Removing only that reference restores the rectangle as base.
18. **Given** two references to the same disk in a hard XOR group, **then** the result is empty. Removing one reference leaves the disk unchanged. A trailing zero-radius disk in a subtraction group is an empty base, not a layout-only child.

### User Story 3 - Measure scaling independently (Priority: P2)

A developer runs a separate stress application to distinguish the cost of more visible shapes from the cost of motion and overlap. Both examples are required for v1.

**Why this priority** — Measurements are meaningful once visual correctness and comparable loads can be established.

**Independent Test** — Launch the stress application without the showcase. Select each reference load, change the count manually and compare repeated static and animated runs.

**Acceptance Scenarios**

1. **Given** any supported platform, **when** all reference cases run, **then** all 18 combinations complete at both requested resolutions with the selected count and no silent reduction in quality.
2. **Given** the same count and shape mix, **when** switching overlap and motion independently, **then** the resulting scene and recorded parameters distinguish six cases per count, including matched heavy-overlap opacity pairs. Animation includes translation, rotation and scaling.
3. **Given** a count between presets, **when** the user selects it, **then** the application renders and reports that count. A failed or unsupported run is identified explicitly.
4. **Given** a comparable stock scene, **when** the developer compares results, **then** input, output quality, resolution, device and build conditions match. Missing results and unmatched scenes cannot establish parity.

### User Story 4 - Explore the full visual catalogue (Priority: P1)

A developer wants to see how a shape behaves at a join, under a light or near the edge of a repeated pattern. They can inspect the geometry, distance, direction and finished color separately in the same showcase.

**Why this priority** — A correct silhouette can hide errors in inset borders, highlights, repeated cells and blending.

**Independent Test** — Open the expanded catalogue, select a repeated asymmetric shape, vary its corner profile, apply a gradient stroke, then move a light or the lens over it.

**Acceptance Scenarios**

1. **Given** the catalogue, **when** a reviewer checks each source row, **then** all Q01–Q44 examples and every additional named 2D variant are reachable, adjustable and linked to a reference case.
2. **Given** a painted compound shape, **when** fill and stroke gradients change independently, **then** color and opacity follow the selected stops, the hole remains open and the geometry stays fixed.
3. **Given** a field shown in two distance metrics, **when** the developer inspects offsets and direction, **then** the displayed distances match the selected metric and singular points produce no invalid colors.
4. **Given** repeated, distorted or smoothly joined shapes, **when** scrolling, zooming and changing parameters, **then** no false seam or truncated influence appears. Disabling modifiers restores the unmodified contour.
5. **Given** each lighting, shadow, glow or lens example, **when** moving the source or disabling the effect, **then** the affected pixels match independent references and the original appearance returns when disabled.

### User Story 5 - Compare optimizations after measurement (Priority: P2)

A developer can determine which changes save time on a particular device and whether each preserves the intended appearance.

**Why this priority** — The full renderer and a recorded baseline are prerequisites for credible tuning.

**Independent Test** — Compare one localized edit and one dense animated scene with each applicable optimization enabled and disabled under matched conditions.

**Acceptance Scenarios**

1. **Given** a verified working renderer, **when** the untuned results are saved, **then** the optimization phase can begin. A failed or timed-out baseline remains visible in the report.
2. **Given** each required optimization and competing variant, **when** it is exercised, **then** the evidence identifies the workload, device, visual comparison, measured cost and whether the variant is enabled by default.
3. **Given** a device lacking an optional capability, **when** the same case runs, **then** the full scene remains correct. The unavailable optimized variant stays unverified on that device.

### Edge Cases

- Scroll an outlined circle across two overlapping panel clips. Show only the original stroke inside both clips, with no line on the cut. A disjoint clip hides the circle completely. Verify that overriding the inherited clip or starting a fixed root matches stock behavior and that subsequent clips still apply.
- A child 10 units right of its parent pivot moves to 20 units below that pivot under 2× uniform scale and 90° clockwise rotation. A fixed sibling stays at its stock fixed position. Check ordinary and compound containers.
- On transparent ground, two opaque circles with blue above red in an ordinary 50%-opaque container give blue at 50% alpha in the fully covered overlap. A second enclosing 50%-opaque container gives 25% alpha. With both containers opaque and each circle at 50%, the overlap mixes both colors at 75% alpha. None of these examples requires a union.
- An incompatible visual is skipped and reported individually. Layout-only containers and inherited defaults that draw nothing remain valid. Correctly targeted visuals continue uninterrupted. Retargeting restores the misplaced visual on the next updated frame.
- A segment or curve collapsed to a single point with positive stroke width draws a circular dot centered there, with diameter equal to the stroke width. A straight quadratic Bézier retains the full line it traces, including any reversal. Coincident endpoints alone do not imply a point. Zero-width strokes and zero-area fills disappear independently.
- **CHK025** — The public API must prevent invalid shapes from entering the graph at creation or through edits. Reject invalid values such as negative radii before changing the graph. A rejected edit leaves the previous valid state intact. This rule also applies inside nested groups.
- A zero-radius circle is valid empty geometry. It contributes no fill, stroke or effects. For a shape A and empty geometry E, union and XOR with E preserve A, intersection with E is empty, A minus E preserves A and E minus A is empty. Apply these identities before smoothing. An empty container contributes nothing. A single child retains its geometry subject to the container’s own modifiers. Removing A from [A, B, C] leaves C − B. Removing C instead leaves B − A. Reordering to [C, A, B] gives (B − C) − A. Removing one use of a shared operand affects only that hierarchy. Deleting its source removes all corresponding uses and recomputes every affected group.
- At zero corner radius a rectangle has square corners. At maximum valid radius it has no inverted corners. Tiny shapes crossing a pixel boundary must not leave trails.
- Identical operands give an empty hard subtraction and hard XOR. Disjoint operands give an empty hard intersection. Touching edges must not introduce unintended filled strips.
- Rings, dashed gaps and subtraction holes reveal the correct content below. Nested smooth operations must remain continuous during a slow zoom.
- A shape may straddle a viewport with its endpoints outside. Its visible portion must remain present. Returning after a scroll must show current settings.
- Defer numeric limits on corners per polygon and shapes or nesting within one Boolean expression until measured on target devices. Unsupported inputs must be reported without silent truncation. This does not relax the 100,000-shape scene requirement.
- Heavy overlap may reduce throughput. A run that omits shapes, changes resolution or disables motion cannot count as a successful stress case.
- Reject zero repeat intervals and invalid profile values before accepting the change. A zero blend amount uses the hard operation. Zero-intensity effects preserve the unaffected image.
- Include moving joins on cell boundaries, translucent polyline corners, light centers, coincident gradient stops and effects extending past geometric bounds. A cached result must update after edits, clipping, movement and removal.

- An open path with zero geometric radius contributes no Boolean area regardless of stroke. A radius of 5 local units cuts a 10-unit round-ended slot. Changing the stroke from 10 to 20 leaves the slot unchanged.
- With two UI cameras targeting the same window, the later overlay preserves earlier content outside its coverage. An incompatible visual on either camera must not hide any compatible content on either camera.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001** — V1 MUST render shapes using fullscreen signed distance fields (SDFs), which describe the distance to a shape boundary. Screen tiles and hierarchical rejection of shapes, groups or regions are permitted only when omitted work cannot affect the full result, including strokes, antialiasing, smooth blends, clipping and translucent layers. Existing `bevy_ui` transforms and Flexbox MUST govern layout. V1 reads Bevy’s computed node geometry, transforms, stack order, target camera, visibility and clips for each SDF view. This requires no change to the stock UI drawing crate. An SDF UI view MUST use fullscreen SDF rendering with no fixed pass count. Each camera MUST draw only its own UI type. On either camera, omit and diagnose only incompatible visuals, preserving layout and all compatible draws. Both UI systems MUST coexist on separate cameras, including cameras targeting one window. Keep the existing UI drawing crate unchanged. Preserve stock layout and clipping semantics and stacking order among SDF shapes. Compose nested translations, rotations and scales according to Bevy UI. A valid fixed node starts a new transform root. Intersect the active ancestor clips for nested content. Visible overflow keeps inherited clips. Follow Bevy UI rules for `OverrideClip` and fixed roots, which reset inherited clipping. A visibility clip limits painted output without changing the underlying shape or creating a stroked edge.
- **FR-002** — The fixed benchmark set MUST contain exactly circles, ellipses, rectangles with per-corner radii, capsules, straight segments, dashed segments, triangles, polygons, stars, rings, arcs, pie sectors and quadratic Béziers.
- **FR-003** — Ordinary grouping MUST use existing layout nodes without requiring a special SDF container. One optional composition component on a node supports nested Boolean operations, smoothing joins and mixing fills. Sharing a layer or grouping without a Boolean operation MUST preserve each child’s independent paint and draw order. Only an explicit Boolean operation combines geometry. Union defaults to the hard minimum of operand distances. Smooth union requires explicit selection. Users MUST be able to nest union, intersection, subtraction and XOR, each in hard and smooth forms. Grouping and subtraction order MUST be observable. **CHK008** — Combine union, intersection and XOR children left to right. Hard and smooth subtraction derive roles solely from the current ordered child hierarchy. The last operand child is the base. Apply all earlier operand children as cutters from first to last. For [A, B, C] the result is (C − A) − B. No named roles, slots or separate cutter lists. Adding, removing, reparenting or reordering children recomputes roles and output in the next updated frame. Moving a child spatially does not reorder it. Resolve each compound base or cutter as one complete geometric result, including its holes. Use each operand’s actual hierarchy transform in the common view. Boolean references do not introduce transform inheritance or duplicate placements. Explicit nesting changes grouping. Multiple groups may reference one live operand without duplicating its source. Each group uses its own child order for shared operands. Reordering one use changes only that group’s order. The source keeps its actual transform ancestry. Every dependent result must reflect a valid edit in the same updated frame. Cyclic dependencies are invalid. Every smooth operation MUST allow adjustment of the blend amount.
- **FR-004** — One scrollable, zoomable showcase MUST expose the entire catalogue, ordinary and edge values for every supported setting, interactive adjustment and examples of all eight operation variants. Bounded settings MUST include both valid endpoints. Continuous settings need representative values and relevant limits. **CHK004** — Expose every public shape, composition, paint and effect setting for interactive adjustment under the same validity rules as the API. Document units, defaults, valid ranges and coupled constraints per setting in the catalogue before accepting coverage. Practical control ranges do not limit the API.
- **FR-005** — Both desktop and mobile users MUST be able to navigate, zoom and adjust the examples. The showcase MUST preserve current edits while navigating the same session. **CHK005** — Select by pointer or touch, drag geometry handles and adjust remaining settings through a text-free icon panel. Drag empty space to pan, use the wheel or pinch to zoom and reset the selected example in one action. These controls belong to the showcase only.
- **FR-006** — A separate stress application MUST accept an adjustable visible count including 1,000, 10,000 and 100,000. Each count MUST support spread-out static, spread-out animated, heavily overlapping static and heavily overlapping animated scenes. Spread-out cases use 100% opacity. Run each heavily overlapping case twice at 100% and 50% opacity with identical geometry, colors, order and motion. Motion MUST include translation, rotation and scaling. Spread-out centers span the viewport. Heavy overlap confines centers to the middle 50% of both axes. Preserve shape mix, sizes and motion sequence between corresponding distributions. Verify higher average coverage per occupied pixel before occlusion in the heavy case.
- **FR-007** — The stress application MUST allow repeatable uncapped runs with a comparable mix of varied shapes across cases. Use a fixed sequence with equal counts across the 13 FR-002 benchmark types, differing by at most one. For each type, allocate 60% at 8 px, 30% at 24 px and 10% at 64 px, measured along the longest side of the initial bounding box in render pixels before animation. Round fractional allocations to whole instances while preserving the exact requested count. Reports MUST distinguish requested and actual counts, overlap, opacity, motion, actual resolution, model, GPU, refresh rate, frame-time distribution and available CPU and GPU timings. Missing evidence MUST be explicit.
- **FR-008** — Both examples MUST run on macOS, Windows, Linux, iOS and Android at 1920 × 1080 and native resolution. George’s Mac is the primary reference. Verification MUST distinguish measured physical devices from unverified targets and rendering throughput from display refresh.
- **FR-009** — Rendering MUST preserve all contributing shapes and the intended contour at every load. Generate reference images from the agreed default functions below and separate references for each additional profile independently of the candidate renderer. Review the references visually, including coincident and nested smooth XOR cases. Reference image comparisons and motion checks MUST cover the catalogue, overlapping layers, transformed clips, nested operations and newly exposed regions.
- **FR-010** — Individual shapes and final Boolean results MUST support solid fills and adjustable-width strokes. Users MUST be able to enable each independently and set its color and opacity from fully transparent to fully opaque. Group strokes follow the final contour, including holes. Stroke width follows the shape transform and zoom by default. Under nonuniform scaling, transform both boundaries of the original stroke with the shape. Users MUST also be able to select a constant screen width. In this mode, measure thickness in render pixels perpendicular to the transformed contour at smooth points, independent of local and inherited scaling, rotation and zoom. Antialias spread stays in render pixels in both modes. **CHK011** — Fixed screen width takes precedence over the distance metric. A 4 px stroke stays 4 px perpendicular to a square’s sides at 0° and 45°, even in L∞ mode. The inspected field still uses fixed screen axes. Hard Boolean strokes default to true final-boundary distance in the selected metric. Allow explicit runtime selection of the approximate combined field for interior distances. Fixed screen width always takes precedence and uses perpendicular screen distance. Approximate fields may also be inspected or used for proven conservative rejection. One polyline contributes opacity once at joins and self-crossings. Separate strokes blend independently. Apply each container’s opacity once to its completed result, from the innermost container outward, before compositing with its surroundings. This applies to ordered layers and Boolean results alike.
- **FR-011** — The showcase MUST cover the [shape inventory](coverage.md#shape-inventory) and each 2D behavior in [U1–U18](coverage.md#source-by-source-acceptance). Each named variant MUST have an identifiable ordinary case and a relevant boundary case. The [15 source audit acceptance cases](coverage.md#source-audit-acceptance-cases) are mandatory. Shared controls may serve equivalent shapes.
- **FR-012** — Users MUST be able to inspect field distance, gradient direction and magnitude, bounds and final appearance independently. L∞ distances MUST use fixed screen axes even for rotated shapes. Include the two distance metrics, analytic gradients, contour probes, interior and exterior comparisons, alternate corner and blend profiles, repetition, deformation and decorative joins listed in the catalogue.
- **FR-013** — Individual shapes and final groups MUST support independent solid and gradient fills and strokes, with the [specified color and field gradients](coverage.md#two-meanings-of-gradient). Geometry smoothing and fill mixing MUST be independently selectable. A smooth union without a paint override defaults to preserving child fills and mixing them at the join using the profile’s material weights. An explicit container fill overrides child fills across the result. The container stroke follows the final contour. The visual catalogue MUST include adjustment of stops, opacity, orientation, center, width and material transitions wherever applicable.
- **FR-014** — Users MUST be able to adjust and disable the listed blur, glow, shadow, ambient occlusion, lighting, mask and contour effects. Each effect MUST preserve intended clipping, compositing order and visible extent. The lens MUST soften the shape edge without blurring the backdrop. **CHK018** — Treat a Boolean result as one shape. Preserve fill ownership, suppress operand effects and apply effects once to the finished contour. Include their full influence outside the contour, then clip the complete result and apply group opacity once. Ordinary grouping keeps separate shapes.
- **FR-015** — Complete [O01–O34](coverage.md#optimization-coverage) in the order of phases defined in Verification policy, including all optimization variants and the [branching comparisons and safeguards](coverage.md#branching-comparisons-and-safeguards). Provide comparable working variants for conflicting approaches. Document evidence for each variant, including slower results, unsupported devices and any failures. Report missing implementations as incomplete.
- **FR-016** — The expanded catalogue MUST be inspectable on all five target platforms. Keep the agreed 13-type workloads and fixed showcase performance scene reproducible separately from expanded catalogue demonstrations.
- **FR-017** — Provide additive geometry, UI authoring and GPU features. Higher levels include the lower levels they require. An SDF-only configuration must not require the stock UI drawing crate. Share Bevy layout and general GPU services. Keep SDF geometry usable without either.
- **FR-018** — Every public SDF setting must be editable at runtime without restart, including geometry, modifiers, paint, distance mode, composition, lighting and effects. The public authoring surface must make invalid states unrepresentable using constrained values and atomic edits. Dynamic data that cannot satisfy the domain cannot replace valid state. A valid change is visible on the next frame using the updated scene, without stale cached contributions.

For smooth union with mixing enabled, follow the selected profile’s material mix factor. [Quílez’s Mix factor section](https://iquilezles.org/articles/smin/) gives quadratic and cubic references. At positive cutoff width w, let h = max(0, 1 − abs(a − b)/w). The operand with the larger distance gets h²/2 for quadratic and h³/2 for cubic. The other receives the remainder. Equal distances give equal weights. Halfway to the cutoff the weaker weights are 12.5% and 6.25% respectively. At zero width use hard ownership. These are material weights, distinct from gradient weights. **CHK012** — For every profile use its own material mix curve, symmetric at equal distances. Weight opacity and opacity-weighted color together. Mix smooth-join colors and blur samples in linear light with premultiplied alpha. An equal mix of opaque black and white gives linear 0.5 (about 188/255 encoded in sRGB). Preserve any explicitly chosen gradient interpolation when evaluating the source paints. A disabled fill contributes zero to both. At equal weights, opaque red and a disabled fill produce red at 50% opacity before coverage or group opacity. For profiles without a published mix curve, document the derived weights in the independent reference before comparison.

Paint ownership under FR-013 applies at each nested operation before any explicit fill override.

**CHK009** — Boolean operations combine geometry and carry the selected material forward. A disabled fill contributes transparent paint even when its shape wins. Never borrow another fill or convert an operand stroke into a compound stroke. Only an explicit container stroke outlines the final contour. A later explicit paint override takes precedence for that property. Use an onion operation to create hollow geometry. Disabling fill leaves geometry intact.

- **Subtraction** — The current last operand child retains its fill and original gradient coordinates. Cutters change coverage only. The container stroke follows the cut. Boolean operands are consumed as geometry and material inputs without an additional draw by default. A separate visible use of a source must be explicit and follows ordinary layer order.
- **Intersection** — Preserve the first operand’s fill and gradient coordinates throughout the shared area. The second operand affects only the geometry.
- **Union** — For a hard union or a smooth union with mixing disabled, use the smaller signed distance at each sample. Resolve equality in favor of the first operand in authored order, including after optimization.
- **XOR** — A minus B carries A’s fill and B minus A carries B’s fill. Combine those pieces in that order using the corresponding union paint rule, including the mixing setting for smooth XOR.

For FR-003 and FR-009, use negative distances inside closed shapes. The following reference is the default quadratic profile. For positive blend width w in the same units as distances a and b, the reference functions are:

- Union U(a,b) = min(a,b) − max(w − |a − b|, 0)² / (4w).
- Intersection I(a,b) = −U(−a,−b).
- Subtraction D(a,b) = I(−a,b), with cutter a and base b. Hard subtraction gives max(−a,b). D(E,A) preserves A and D(A,E) is empty for empty geometry E.
- XOR X(a,b) = U(D(b,a),D(a,b)), using the same width throughout.

At zero width use the hard operations directly. Each individual quadratic smooth minimum matches the hard minimum when the gap is at least w. At equal distances it lowers the minimum by w/4. The cutoff applies to each operation separately within a nested group. Other profiles follow U9 with their own normalization and support. For equal-input lowering k in the current article, quadratic and cubic cutoffs are respectively 4k and 6k. The [2D demo](https://www.shadertoy.com/view/tdGBDt) uses k for the quadratic cutoff itself, called w here. Exponential, root and sigmoid blending have no exact finite cutoff.

**Pre-task CHK024 — Clipping and camera scope.** A live operand and its consumer must resolve to the same SDF camera, even when two cameras share a window. Reject cross-camera links before accepting an edit. A reference consumes the complete transformed geometry. Source-only visibility clips do not cut that geometry. Apply the result’s active inherited clips to the complete painted group, including effects, before group opacity. A common scrolling parent therefore clips the base and the cut together. Honor FR-001 clip resets.

**Pre-task CHK038 — Operand membership.** Count each ordered occurrence of a shape, explicit compound result or live reference once. A layout-only node contributes no operand of its own. Preserve its transforms and clipping duties. A wrapper with just one geometric result passes that result through at the wrapper’s position. An ordinary subgroup with multiple independent shapes needs explicit composition to serve as one operand. Diagnose ambiguity without silently merging or flattening it. Repeated references retain their individual positions even when they share one source. A valid empty geometric result still occupies its position. Changing visibility or paint alone never changes membership.

### Key Entities

- **Shape** — A geometric figure with adjustable dimensions and placement. Its visible extent may include a curve or a hole.
- **Layer** — An ordered set of independently painted items. A compound shape can be one item.
- **Compound shape** — A single mask produced by an explicit Boolean operation on shapes or nested groups in the shared container.
- **Visible count** — Count each primitive once when it covers a nonzero viewport area after clipping and before occlusion. Other shapes may hide it completely. Group containers and offscreen shapes do not count. **CHK024** — Every measured stress frame must retain the selected visible count after clipping and before occlusion. Any mismatch invalidates that repeat. **CHK030** — Keep the full extent of every stress shape inside the viewport throughout motion, including rotation, scaling and stroke extent. Partial clipping invalidates a stress run. Use fixed versioned scenes and timed sequences for the four showcase interactions and all stress cases, recording camera path, edits, shape motion and overlap. Remeasure both sides after sequence changes. Free exploration is separate.
- **Reference case** — A repeatable scene identified by the requested count, distribution and motion. Resolution and physical device distinguish measurements of the same case.

## Success Criteria *(mandatory)*

### Measurable Outcomes

**Current verification scope** — Apply the criteria below on George’s Mac only, in macOS debug, at both agreed resolutions. This gives 36 stress combinations. Report local outcomes separately from the full 180-combination matrix. Cross-platform evidence is deferred and cannot be claimed from Mac results. Debug timings describe this build only.

- **SC-001** — Every shape and variant in the acceptance catalogue, all eight core operation variants and every supported setting are inspectable in the showcase on all five platforms. The user can reach, adjust and revisit each entry.
- **SC-002** — Reference images and motion checks show zero missing shapes, unintended seams, incorrect Boolean results, clipping errors, flicker or stale frames. Provisionally allow antialiasing differences only within one render pixel of a reference contour. For each pixel in that band, absolute coverage error must be at most 5 percentage points before paint opacity is applied. The band permits no contour displacement, lost detail or change in topology. Equivalent layouts match the stock reference.
- **SC-003** — Use a fixed showcase scene of 130 individual shapes (10 per original benchmark type) plus 16 compound examples (one pair and one nested group for each of the eight Boolean variants). Reset the camera and settings before each run. **CHK020** — Reset only the separate benchmark scene. Preserve interactive edits, selection, pan and zoom on completion, cancellation or failure. At both resolutions, measure the same scripted scrolling, zooming, radius adjustment and nested smooth edit separately on each device. For each of these four interactions, at least 95% of frames must finish within 1/60 second (about 16.67 ms) on every platform. Report sustained mobile behavior separately for each tested device. **CHK028** — Each of the three repeats must independently meet the 95% frame budget for each showcase interaction and resolution. Never pool repeats to offset a miss.
- **SC-004** — All 18 stress cases run on each of five platforms at both resolutions, giving 180 combinations of workload, platform and resolution. Every run accounts for the complete selected workload. There is no minimum stress-test frame rate.
- **SC-005** — For equivalent scenes, median and 95th-percentile frame times match or improve on the stock baseline within measured run-to-run noise. Establish variation independently for each scene, device, resolution and timing metric using repeated stock runs. Flag unstable comparisons as inconclusive. **CHK029** — Differences within normal stock variation count as ties. Provisional measurement convention for each metric separately — compare the middle result of three repeats on each side. Use the largest absolute deviation from the middle stock result as the tie margin. If stock deviation exceeds 5% of its middle result, report inconclusive. This is a practical threshold, not a statistical confidence claim. Report missing stock equivalents separately. Neither counts as a pass.
- **SC-006** — Each measured result identifies its device, conditions and workload. Every missing platform, measurement or failed run is visible in the evidence and cannot be reported as a pass.
- **SC-007** — Every listed shape, field, paint and effect has a passing ordinary and boundary comparison on each verified platform. Require all five platforms for complete coverage. Capture a visual reference and an interaction result per variant. All 15 source audit cases must pass on each target platform. Record both parts of case 4 separately. Mark inaccessible source material and missing checks explicitly. **CHK033** — U10 covers only the verified public portion for v1. The inaccessible continuation is a nonblocking research follow-up. Compare it separately if access becomes available.
- **SC-008** — All 34 optimization entries and four supplementary comparisons have working evidence. Each optimization records an untuned comparison, correctness result, timing outcome and default selection rationale on applicable hardware. O01 supplies baseline evidence for these comparisons. **CHK034** — For the current phase test only on George’s Mac using the existing macOS debug target. Report unsupported capabilities and all other platforms as unverified. A later iPhone simulation is tentative and must be labeled simulated. It cannot establish physical iPhone performance. Five-platform support remains the longer-term goal. No silent loss of geometry, accuracy, ordering or visible effects qualifies as a speedup.

- **SC-009** — Geometry-only, authoring-only, SDF-only and combined feature selections have distinct documented dependencies. Both UI cameras retain correct ordering and clipping in a shared window. Only incompatible visuals are skipped and diagnosed. Correcting a visual’s target restores it on the next updated frame. Every catalogue setting has a valid live edit and a boundary example. Unsupported edits leave state intact. Exact comparisons retain their original tolerances. Approximate interior results are labeled separately.

## Assumptions

The original benchmark set stays fixed so the expanded scope does not alter the comparison inputs. The expanded showcase includes both mathematical field gradients and stock linear, radial and conic color gradients. All source-derived techniques are interpreted within fullscreen 2D shape rendering. Source coverage and access limits are recorded in [the catalogue](coverage.md#evidence-limits).

- Keep input, scene, pixel coverage, scale, backend, build profile and revision fixed between clean upstream and that revision with the feature. Compare each resolution separately. Identical native and reference dimensions may share a recorded run.
- Revisit the provisional SC-002 tolerance when actual renders are available. Keep motion checks mandatory. Unavailable references leave those cases unverified.
- An uncapped run has no application-imposed frame limit. Record any display or platform cap separately. A capped observation cannot prove a higher throughput. **CHK036** — Use 60 FPS on every platform. If the display cap prevents measuring that rate and no independent full-frame result is available, mark it unverified.

## Scope statement

- **Objective** — Inspect and measure high-performance fullscreen 2D shapes on desktop first, with mobile support.
- **Required behavior** — Both examples, complete catalogue, nested composition, familiar placement and the visual and performance outcomes above.
- **Constraints** — [George’s decisions](../../.specify/assessments/bevy-sdf-ui/problem.md) require fullscreen SDF rendering and existing Bevy UI. [Option B](../../.specify/assessments/bevy-sdf-ui/concept.md) is the assessment recommendation. The later revision requires all listed optimizations, including cross-frame reuse, after baseline measurement. Default selection depends on measured evidence.
- **Inherited behavior** — Preserve existing behavior in ordinary UI views. Keep existing applications unchanged when they do not use the new shapes.
- **Exclusions** — No text support, widget library, widget input or hit testing, whiteboard application, prior SDF implementation reuse, splitting layout into a separate crate or removing the UI dependency. Example navigation and shape adjustment stay in scope.
- **Release roadmap** — V1 and v2 retain `bevy_ui`. V2 adds standard interactive widgets. V3 removes the SDF UI’s dependency on `bevy_ui`. V4 adds SDF text rendering. Extracting shared layout code remains a possible approach for v3. These later releases are outside v1 acceptance.

## Verification policy

Check the numerical expectations in the source audit separately from image comparisons. The SC-002 coverage tolerance does not apply to distances, gradients, bounds, color or interior alpha. For new visual cases, collect explicit examples of the expected result separately from the candidate. Keep the provisional geometric coverage threshold separate from intentional soft edges and color differences. Compare paint, lighting and effect values at reference samples with the same output format and rounding. Review motion for clipping, discontinuities, stale pixels and visual changes. **CHK016** — Provisional absolute error limits at matched reference samples are 0.01 render pixel for distance and geometric bounds, 0.001 per analytic gradient component and magnitude at differentiable points, and 1/255 per normalized paint, light, effect and alpha channel before geometric edge coverage. Include extrema, interior, boundary and exterior probes and catalogue examples. Explicit stricter cases take priority, including preservation of weak light contributions. SC-002 governs edge coverage. No tolerance excuses missing detail, displaced contours or flicker. Revisit with actual output.

Performance work follows this order.

1. Complete the working fullscreen renderer and verify its output for the full visual catalogue. Correctness checks can run during development. Defer performance measurements and optimization until the renderer is ready.
2. Record the working renderer’s unoptimized baseline before tuning. Separately compare equivalent scenes against clean upstream Bevy. Preserve both baselines. **CHK014** — Include O01 detailed profiling in baseline measurement after visual verification. Begin O02–O34 and B1–B4 only afterward. **CHK035** — Stop a repeat after 60 seconds without a completed frame, including the first frame. Under the reduced gate B, documented timeouts permit optimization but provide no valid timing or speedup claim. Resolve crashes and incorrect output first. All final stress cases still require completion. Local builds are restricted to the existing macOS debug target. Do not create additional targets, profiles or build directories. Unavailable device results remain unverified.
3. Implement all required optimization variants. Use measured bottlenecks to prioritize them and select defaults. Repeat the same visual checks and timed workloads afterward, retaining stock parity as a separate criterion.

**Reduced gate B (2026-12-22).** Stop the exhaustive run and retain all prior evidence and frozen binaries. Spend at most ten minutes of wall time in total on remaining baseline work, counting setup, warm-up, sampling, profiling, retries and stalls. Never reset the deadline. Reuse existing O01 and scroll evidence. Prioritize one 1080p repeat per remaining representative case, starting with sparse and dense. Cancel work still in progress at the deadline and defer untouched cases. Proceed to optimization after auditing the reduced record unless a crash or correctness defect remains. The reduced record cannot establish parity, default selection or final performance acceptance.

**Routine optimization checks (2026-12-23).** Starting at O04, limit all routine benchmarking for one optimization step to three minutes total, including startup, controls, alternative modes, warm-up, retries and stalls. Compare the immediate control and each variant once on the same 1920 × 1080 (Full HD) fixture within the [shared budget](contracts/benchmarks.md#routine-optimization-budget). Keep correctness and image checks. Treat short measurements as exploratory. Reserve formal paired timing and sweeps for explicit requests. A deferred formal benchmark does not block implementing the next optimization. No production default or speedup claim may rely solely on short runs.

For later formal verification of each stress case and each scripted showcase interaction, run three repeats per device and resolution. Each repeat begins with 5 seconds of warm-up excluded from timing, followed by 30 seconds of measurement. Report median and 95th-percentile frame times per repeat. Include all preparation, rendering, effects and compositing passes in the end-to-end comparison. Prefer the fastest verified configuration that preserves required output. **CHK037** — Among correct configurations meeting the showcase and stock parity requirements, prioritize lower 95th-percentile frame times per device class. Break ties within normal variation using lower median frame times. Alternate stock and candidate runs where comparable. Flag unstable results as inconclusive. Record sustained mobile behavior across repeats.

This specification explicitly requests test-driven development (TDD) for each behavior change.
For each story, identify an observable acceptance case. Plan a failing automated test before
the corresponding implementation and rerun it afterward. For behavior that cannot be automated,
agree on a reproducible check and document the exception in the plan.

Compare unchanged behavior with the pre-change system under equivalent conditions. A difference
from ideal behavior alone does not prove a regression. Keep acceptance criteria tied to the
objective. For adjacent gaps, consider inheriting current behavior or excluding the case.

## Retrospective acceptance requirements

The review of 122 completed tasks at `6e743a1cc` identified twelve follow-ups. These refine existing requirements. They are code and evidence findings until reproduced. The [historical correctness review](evidence/correctness.md) and [reduced baseline](evidence/baseline.md) retain their original scope. Preserve the frozen inputs and reports. The [task sequence](tasks.md#retrospective-correctness-before-o14) governs new work.

### Four requirements before O14

**Do not begin O14, including its first failing test, until all four rows pass.** For each row, test the untuned renderer against an independent reference, then compare matched frames on affected stateless optimized paths with the same geometry, camera and phase. Record the original outcome, correction or demonstrated equivalence, changed and restored poses and reviewer verdict. T118f separately checks live retained history and the first frame after invalidation. It is not part of this four-case gate. Apply [SC-002 and CHK016](#verification-policy) without weakening tolerances. An unavailable or unresolved result cannot establish an exact match.

| Finding and requirement | Required behavior | Discriminating acceptance case |
|---|---|---|
| STROKE · FR-010, U7 | In scaled mode transform both boundaries of the local stroke around the final compound, including holes. Fixed mode measures perpendicular width in physical pixels. AA stays in screen space. | Stretch a hard union of two rectangles by (2,1). A centered local width of 4 must measure 8 at the sides and 4 at the top and bottom, away from corners. Fixed width 4 must measure 4 on every side. Repeat under parent rotation and with a cutout. |
| CANCEL · FR-003, FR-009, U8 | Empty hard XOR and subtraction must produce no fill, outline or AA fringe even when there are no analytic contour spans. Equal sampled distances alone cannot establish that the operands cancel. | Center identical noncircular ellipses on half pixels so a contour passes through a sample. Compare both operations to transparent black with fill only, stroke only and both, with AA off and on. Offset one ellipse to retain a visible sliver and test an actual crossing. Preserve the separate smooth XOR reference. |
| LENS · FR-014, U13 | Lens softness must vary both stroke transitions independently of nominal stroke width. Preserve the fill-only case, intended clipping and sharp backdrop. | Sweep the lens across a tile edge on a stroke-only rounded rectangle and triangle above a checkerboard. At partial and full strength, check each individual ramp’s half-coverage location and transition width. Compare the resulting alpha against an independent two-ramp reference for narrow and wide strokes. A thin stroke’s combined alpha need not reach 0.5. Turning the lens off must restore the original image. |
| PRECISION · FR-010, FR-012, U7 | Exact hard-compound distance inspection must use the final exposed boundary in the requested metric, independently of stroke presence. Clearly distinguish approximation, unsupported queries and exhausted precision in Distance and Probe. Never present the raw minimum as a verified exact distance. | For equal ellipses with semiaxes (5,4) centered at (−3,0) and (3,0), the Euclidean union distance at the origin is −3.2 and the raw minimum is −2. Check both modes against independent geometry, with and without a stroke. Compare numeric values before display quantization. Force an unresolved query and verify its indication in both views. |

### Remaining required follow-ups

| Finding | Acceptance requirement |
|---|---|
| LIGHT · FR-011, FR-014, U12/U16 | Demonstrate scene-field ambient occlusion and soft cone-marched visibility separately from analytic disk blockers. Compare a solid blocker with an equal-extent annulus or cutout on the light path. Check AO and directional terms separately, including a remote caster, strength zero, hard visibility and restoration. Preserve the existing disk control, weak contributions and effect order. |
| BANDS · FR-004, FR-012, FR-018 | Expose validated diagnostic period (positive, default 10) and phase (finite, default 0) in field units for Bands and Probe. Changing either must leave geometry, numeric distance, paint and clipping intact. Test periods 5 and 10, a half-period shift, full-period equivalence, reset and rejected edits. |
| PANEL · FR-004, FR-013, FR-018 | Make lens strength independently editable at 0, 0.5 and 1 while softness stays fixed. Edit final-group fill and stroke gradients independently, remove overrides and verify inherited paint returns. Preserve child data and edits through selection changes. Demonstrate pointer and touch input handling without adding a widget library. |
| EDIT · FR-018 | Apply the [straight-color contract](contracts/parameters.md) to authored RGB and alpha. Reject nonfinite or out-of-range values before replacing valid state, including in coupled edits. Accept endpoints and preserve separate light intensities above 1. Check stock color conversion boundaries without silently clamping or changing interpolation semantics. |
| PAIR · FR-007, SC-005 | Require the formal comparator to validate the declared protocol, prescribed phase settings and compatible session identity for all six reports before issuing a verdict. Reject missing, mixed and uniformly invalid metadata even if the sample windows match. Preserve immutable historical evidence. |
| AUD-01 · FR-015, O01 | Record mean and peak logical tile membership, including implicit unrestricted entries once. Distinguish observed binning and dirty-region data from unavailable counters. Keep unobserved hardware metrics explicitly unavailable. |
| AUD-02 · FR-009, SC-007 | Replay [source cases 4, 10, 12 and 13](coverage.md#source-audit-acceptance-cases) across affected tile and cache paths. Compare live motion and the first restored frame with full evaluation. Show actual activation or explicit fallback. A fresh process per frame cannot establish cache invalidation. |
| AUD-03 · FR-015, O05/O06 | Isolate traversal from group bounds. First hold logical tile membership fixed and vary only scan versus seek. Then hold seek fixed and vary only group bounds. Retain the prior combined result and withhold single-cause claims until supported. |

The [source register and cases](coverage.md#source-by-source-acceptance) identify the original techniques. Nonuniform group width, editor controls, diagnostics and reporting rules are project decisions. These checks do not authorize an exhaustive benchmark, a new platform, or changes to the stock renderer.

## Extended projected detail

O11 covers complex polygons and stars, polylines, quadratic curves, nested Boolean results and decorated content in addition to the flat-shape control. Use bounded simplification, adaptive refinement and safe whole-subtree rejection where proven. Preserve the final outline, holes, fine strokes, opacity, paint order, AA, filters and motion. Unknown influence retains full evaluation. Report operation-specific activation and fallback. Keep the 96-entry experiment as limited historical evidence.

Compare physical pixels, logical UI size and apparent size using reliable physical density and viewing distance. Never infer density from resolution or OS scaling. With unknown inputs, use the physical-pixel policy and keep all sampling safety proofs in render pixels. Simulated display profiles are not device performance results. Use the [10,000-result comparison](contracts/benchmarks.md#extended-lod) within the shared timing cap.

## Fixed-zoom geometry and effect LOD

The mixed 10,000-result screen keeps glow results at full detail. Its three samples per mode cannot establish whether reducing geometry and effects together helps. Add a dedicated fixed-zoom comparison on nested UI compositions. Every measured result must simultaneously carry a gradient fill, thin border, lighting, shadow, glow and blur on the same shape with overlapping cutters and a smooth join. Preserve hole topology, thin features, AA, effect reach, clipping, opacity and paint order. Count top-level results separately from operands.

Measure the four combinations of full/reduced geometry and full/reduced effects at the same fixed apparent size. Compare both individual paths and the combined path to full detail, then compare the combined path to each individual path. Verify actual path engagement independently. Inactive, incorrect, unmatched, timed-out or insufficient samples remain inconclusive. Keep continuous zoom and transition checks separate. Follow the [fixed-zoom contract](contracts/benchmarks.md#fixed-zoom-compounds) and the existing three-minute ceiling.

## O13 reopened · Compact domain repetition

**FR-019** — Author a regular background as one shared shape and a compact domain description. Carry the description unchanged in complexity through runtime edits, extraction, CPU bounds, GPU preparation, upload, distance and gradient evaluation, inspection and fallback. Store origin, pitch and dimensions or index limits for a grid. Support finite and unlimited domains, rows and one-sided repetition, mirrored cells, radial arrangements and rectangular perimeters. A sparse exception replaces its indexed placement. Editing or removing it must not leave the original and the replacement visible together. Keep explicit authoring for truly irregular layouts.

No stage may materialize a per-cell transform table for regular inputs, even transiently, for inspection or as a fallback. Generate needed coordinates on demand. Regular placement storage and upload size must be constant as the count grows, plus space proportional to actual exceptions. Explicit reference and legacy hybrid comparison scenes are separately authored verification inputs.

**FR-020** — Preserve the minimum signed field over copies, one paint application, finite ends and deterministic gradient ownership at ties. Use direct folding only for proven cases. Otherwise cover all possible winners with conservative bounds or a complete procedural search. Test asymmetric and mirrored geometry, displaced cells, oversized distant neighbors, smaller replacements, seam precision, edits and fallback. Compare finite results with independent explicit copies and infinite results with a proven sufficient reference region. An unbounded domain cannot be culled using a finite sample of its cells. See the [representation contract](contracts/optimization.md#compact-domain-repetition).

## Procedural repetition by count and zoom

Compare explicit, legacy hybrid and fully procedural drawing of **10, 100, 1,000 and 10,000 repeated shapes**. Measure each count at fixed 0.5×, 1× and 2× zoom separately, then during the same scripted zoom animation on both paths. Use the [O13 comparison contract](contracts/benchmarks.md#repetition-by-count-and-zoom). Keep the [40-placement mixed scene](evidence/variants.md#o13-procedural-backgrounds) for coverage of different shapes. It cannot establish a crossover by count or zoom.

Hold authored placements, local geometry, camera trajectory, output, paint and other optimization settings constant within each three-way comparison. Confirm all three paths actually run and verify the images at identical phases before timing. Report authored and visible counts, fallback, CPU preparation, placement storage, upload bytes, completed frames, median and p95 for each path independently. Only report a repeatable crossover where matched repeats support it beyond measured variation. Label insufficient evidence inconclusive. Keep the existing macOS debug, Full HD and shared three-minute development limits. Defer exhaustive verification.
