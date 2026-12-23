# Benchmark contract v1

Planning disposition for [alignment CHK019 and CHK023](../checklists/alignment.md). This is a proposed reproducible fixture, with no measured results. [FR-002, FR-006–008, SC-003–006 and the verification policy](../spec.md) govern acceptance. [The catalogue](../coverage.md) remains independently required. A change to any input below creates a new fixture version and requires fresh measurements on both sides.

## Entry points and identity

Default to [LLVM with mbx](../../../docs/agents/rust-tools.md) on this Mac. Leave `CARGO_TARGET_DIR` unset. Verify the [managed root link](../../../docs/agents/rust-tools.md#managed-targets) before building the stock adapter and isolated drawing consumer. From the checkout root pass `--target-dir "$PWD/target"` to each nested build. Build sequentially in `target/debug`. Keep evidence in fresh directories under `.cargo/bevy-evidence/`. Use the same compiler backend and toolchain for both sides of each comparison. For an explicit Forge reproduction, use `docs/agents/sdf-forge` directly for both builds and keep that evidence separate from LLVM results.

Example arguments, after the example argument separator:

```text
sdf_ui_showcase --bench-v1 <scroll|zoom|radius|smooth> --size <1920x1080|native> --repeat <1|2|3> --report <absolute-new-file>
sdf_ui_stress --bench-v1 <count-distribution-motion|match-NN|diag-ID> --size <1920x1080|native> --repeat <1|2|3> --report <absolute-new-file>
```

Counts are positive decimal integers. Distribution is spread100, dense100 or dense50. Motion is static or animated. Example IDs include 100000-dense50-animated and match-03. Only 1000, 10000 and 100000 count toward the fixed matrix. Refuse invalid arguments, unavailable dimensions or overwriting evidence. Isolate benchmark selection, clock, camera and edits from interactive state on success, failure and cancellation. No additional build profile or target is authorized.

Use one physical output of width W and height H. Native means actual physical drawable dimensions at the display’s native mode. Record both dimensions, backing scale and any mismatch. An unavailable native mode stays unverified. For equal dimensions reuse an identical report with both labels. Use top-left origin, x right, y down, clockwise degrees, centered pivots, one logical unit per output pixel after scale compensation, transparent UI over opaque linear RGB (0.03,0.03,0.03), one view, SDR, no postprocessing, no multisampling, edge antialiasing on. Hide diagnostic overlays. Record effective output format and actual antialias settings.

Use ascending zero-based item index i as back-to-front order. Cycle opaque linear RGB (0.85,0.15,0.1), (0.1,0.55,0.95), (0.2,0.8,0.4) by i modulo 3. Apply distribution opacity once per item. Geometry uses Euclidean distance with exact interior mode. Disable optional effects and inherited opacity changes unless listed.

## CHK019 · Fixed source sequence

Time t is seconds since the start of the measured portion. Warm-up uses −5 ≤ t < 0 and measurement uses 0 ≤ t < 30, with a common clock origin reset per repeat. Use elapsed monotonic time independently of frame count. A recording captures the actual sample times. For matched correctness comparisons, sample the same absolute phases at t = j/60 for j = 0…1799, separately from timing. Use the same continuous time functions and initial conditions for timed comparisons. Never advance motion by one fixed increment per completed frame. Define u(t) = (1 − cos(2πt/10))/2.

### Shape keys

The shape order is FR-002. In a unit square centered on zero, use the following unrotated templates. Unspecified closed shapes have solid fill only. Open paths use round caps, stroke width 0.1, no fill. Normalize the resulting painted bounds before placement, including the stroke, excluding the antialias fringe. Translate the bounding-box center to zero and scale uniformly so the longer **initial** side is exactly the assigned diameter D. Angles start on +x unless noted.

| Index | Geometry |
|---|---|
| 0 | Circle radius 0.5 |
| 1 | Ellipse radii 0.5, 0.3 |
| 2 | Rectangle 1 × 0.75, radii clockwise from top left 0.05, 0.10, 0.15, 0.20 |
| 3 | Capsule with centers (±0.3, 0), radius 0.2 |
| 4 | Segment from (−0.45,0) to (0.45,0) |
| 5 | Same segment, painted intervals [0,0.15], [0.25,0.40], [0.50,0.65], [0.75,0.90] measured from start |
| 6 | Triangle (0,−0.5), (0.5,0.5), (−0.5,0.5) |
| 7 | Regular hexagon radius 0.5 |
| 8 | Five-point star, alternating outer 0.5 and inner 0.25, top tip |
| 9 | Full ring with outer radius 0.5 and inner radius 0.3 |
| 10 | Q22 round-ended arc with centerline radius 0.45 and band width 0.1 from 0° through 270°, solid band fill and no additional stroke |
| 11 | Pie sector radius 0.5 from 0° through 120° |
| 12 | Quadratic Bézier (−0.45,0.25), (0,−0.5), (0.45,0.25) |

### Stress sequence

Assign type i modulo 13. For each type with m items, floor (0.6m, 0.3m, 0.1m) and assign remaining units to largest fractional remainders, smaller diameter first on ties. Use exact integer tenths. The expected total counts by diameter (8, 24, 64) are (598, 299, 103), (5,996, 3,003, 1,001) and (59,999, 30,004, 9,997) respectively for the three reference counts. Per-type rounding accounts for the departures from exact global percentages. In ascending per-type rank assign these blocks to D = 8, 24 and 64 respectively.

Use fixed seed 42. For each item initialize x = (42 + i) modulo 2³². Advance x = (1664525x + 1013904223) modulo 2³² eight times. The fourth, sixth and eighth outputs divided by 2³² are a, b and c. Preserve these values across counts for the same index. For spread centers use (80 + a(W−160), 80 + b(H−160)). For dense centers use (W/4 + 16 + a(W/2−32), H/4 + 16 + b(H/2−32)). Reject dimensions with either side ≤160 or insufficient room for the declared comparison. Pair dense variants exactly except alpha 1 versus 0.5.

Static uses t = 0 for geometry throughout. For animated cases let θ = 2πt/10 and φ = 2πc. Translate centers by 6 times (cos(θ+φ)−cos φ, sin(θ+φ)−sin φ) pixels, rotate by θ radians and scale by 1 + 0.25 sin θ. Initial pose equals static. Translation stays within 12 pixels per axis. The largest enclosing radius is at most 64 × √2 × 1.25 / 2 ≈ 56.57 pixels, leaving over 11 pixels for the fringe in the spread case. Dense centers stay within the middle half of each axis. Assert positive coverage and no clipping for every item on every measured frame. A failure invalidates the run.

For distribution validation at matched times t = 0, 2.5, 5 and 7.5, define overlap as total pre-occlusion shape–pixel incidences divided by the number of distinct covered pixels. Use positive geometric area excluding fringe and paint opacity. Record both counts and ratio outside timing. Dense must exceed spread at each matched phase. A tie or reversal invalidates the fixture for those dimensions. Do not select another seed after examining performance.

### Showcase sequence

Use a separate scene of 146 entries. Lay out row-major on 13 columns and 12 rows, starting at i = 0, with center ((column + 0.5)W/13, (row + 0.5)H/12). Define D = 0.70 min(W/13,H/12). The θ used throughout is 2πt/10 radians. Convert authored degrees to radians at the fixture boundary. Items 0…129 follow the table in order, repeated ten times. Items 130…145 are pairs followed by nested groups for each operation in this order: hard union, intersection, subtraction, XOR, then their quadratic smooth counterparts. Each operation has two entries. Use two disks of radius 0.3D centered at (±0.16D,0), left child first, right child second. In subtraction the right child is last and therefore supplies the base. In nested entries replace the second child with its hard union with a disk of radius 0.14D centered at (0.16D,−0.25D). Use the entry fill for the result. Smooth cutoff width starts at 0.08D. Count groups as showcase entries, separately from stress primitive counts.

Reset every property before each script. Let C = (W/2,H/2). Each script changes only the named values.

| ID | Prescribed movement |
|---|---|
| scroll | Subtract (0, 0.25H × u(t)) from all screen positions. Viewport clipping here is intentional. |
| zoom | Map each position p to C + (p−C) × (1+3u(t)), scaling geometry with the view. |
| radius | For each type 2 shape in the first 130 entries replace its top-left radius with (0.05 + 0.25u(t))D. |
| smooth | Set the cutoff width of the outer operation on the four nested smooth entries to (0.08 + 0.12u(t))D. |

## CHK023 · Separate stock comparisons

The clean stock baseline uses the exact upstream revision underlying the candidate, recorded by full SHA. Use an external scene adapter against the clean tree without editing upstream. Use the same stimulus for candidate and stock, with identical scene IDs, layout constraints, entity counts, timing boundaries, output and feature settings except the SDF feature under study. Capture binaries’ identities before switching builds. The candidate uses SDF visuals alone. Stock uses ordinary UI visuals alone. Reuse the current macOS debug target sequentially. If the clean baseline is unavailable, report the comparison unverified.

Use 130 items in the showcase grid’s first ten rows, same D and palette. Center each 1 × 0.75 rectangle scaled by D in its grid cell. Use flat fill and square corners unless specified. Round authored physical sizes and positions to nearest pixel, ties upward, identically on both sides before motion. Use zero padding and margins. Stock references are [UI geometry](../../../crates/bevy_ui/src/ui_node.rs), [gradient semantics](../../../crates/bevy_ui/src/gradients.rs), [coverage](../../../crates/bevy_ui_render/src/ui.wesl) and [shadow handling](../../../crates/bevy_ui_render/src/box_shadow.rs).

| Case | Equivalent stock and candidate content |
|---|---|
| match-01 | Solid rectangles. |
| match-02 | Rounded rectangles with uniform radius 0.15D. |
| match-03 | D × D node with all radii 50% versus a circle of diameter D. |
| match-04 | Square rectangle with a 2 px inward border and no fill. Match outer and inner contours, compensating for centered stroke placement. |
| match-05 | Left-to-right linear gradient. |
| match-06 | Centered circular radial gradient ending at radius 0.375D. |
| match-07 | Centered clockwise conic gradient starting upward. |
| match-08 | Same as match-02, black shadow opacity 0.3, offset (2,3) px, zero spread and blur radius 3 px. Conditional on equivalent blur and extent. |
| match-09 | Same as match-02 with center-pivot clockwise rotation 360° × t/10, translation (4 sin θ, 3 sin θ) px and scale 1 + 0.1 sin θ. |
| match-10 | Same as match-02 in two nested axis-aligned clips per item. Outer clip size D × D. Inner clip size 0.7D × 0.6D. Both centered at the cell center. Translate each item horizontally by 0.25D sin θ. Preserve identical parent hierarchy. |

Use linear RGBA interpolation for match-05 through match-07, stops at 0%, 50%, 100% in palette order, or 0, π and 2π for conic. Every pair must first pass SC-002 and CHK016 at matched phases. A mismatch is an open difference, never a parity pass. Record the explanation before excluding a genuinely unmatched scene. Smooth operations, arbitrary polygons, shape-only effects, the complete showcase and mixed stress matrices have no assumed stock counterpart. Compare these separately against the correct untuned SDF version. Do not substitute stock screenshots, approximating meshes or lower-quality variants.

## Supplementary diagnostic fixtures (A3)

These are additional controls, separate from the 18 cases per size. Accept the following IDs in the stress CLI and capture interface. Apply the same dimensions, color, index order, timing, repeat, reporting and timeout conventions as above. Use seed 42 and the same independent per-index sequence. Unless overridden, use static spread centers, no optional effects and alpha 1. Index from zero. Keep the fixtures versioned with the primary matrix. Record count, bounds, geometry digest and frame phase before comparing. The four overlap sample phases also serve as diagnostic pose anchors. Do not include correctness readback in timings.

| ID | Deterministic scene |
|---|---|
| diag-sparse | 1,000 static FR-002 shapes cycling through the 13 templates, each D = 8. Use a 40 × 25 row-major grid at cell centers. Preserve the same geometry in the empty-region comparison. |
| diag-dense | 5,000 shapes in dense-center order, D = 64, cycling through the 13 templates. Even indices opaque, odd indices 50% opaque. Use the stress animation including the per-index phase. |
| diag-panels | 200 shape groups in a 20 × 10 row-major grid at cell centers. Let S = min(W/20,H/10). Each panel is a centered rounded rectangle 0.8S × 0.6S with radius 0.1S, minus a centered disk of radius 0.1S, cutter first. Give the result the indexed fill, a 1 px centered stroke in the next palette color, a black shadow at 0.3 opacity with offset (2,3) and softness 3 px and a white 8 px glow at intensity 0.25. Only panel 0 changes. Its hole radius is S(0.1 + 0.05u(t)). No widgets. |
| diag-lines | 10,000 connectors with spread centers. Cycle straight, dashed, quadratic and three-point polyline equally. Endpoints (−28,0) and (28,0), control or middle vertex (0,20), local pixels. Use 2 px round strokes. Dashed intervals have length 6, gap 4 and phase 0. Even indices opaque and odd indices 50%. Apply the stress animation around each center. |
| diag-zoom | 50,000 shapes using stress allocation and spread centers. Scale the entire scene around (W/2,H/2) by 1 − 0.75u(t), including strokes. Leave AA spread in physical pixels. No other motion. The scale goes from 1 to 0.25 and back every ten seconds. |

All diagnostic geometry stays on screen. Reject an unsupported size if the sparse cells cannot contain the 8 px shapes with a 1 px fringe or the panel cells cannot contain the stroked panels. Viewport crop of an effect fringe is allowed only in these supplementary scenes. Include the same crop in both controls.

## Reduced gate B

The initial baseline uses one shared 600-second wall-clock budget from the stop request, including setup, profiles, warm-ups, retries, waits and stalls. Keep the original deadline on interruption. Reuse earlier complete runs and the frozen controls. Use the existing 1080p scroll sequence plus one 1080p attempt each for diag-sparse and diag-dense first. Then sample representative primary scenes if time permits. Never shorten the 5 + 30 second intervals to fit. A single completed repeat is descriptive only.

Record an interrupted attempt as cancelled and an unstarted repeat as deferred. A full 60 seconds without completion remains a timeout if it occurs before the shared deadline. None of these outcomes supports a performance claim. Preserve O01 attribution and all actual results. After this reduced gate proceed to the optimization tasks unless output or execution failed. Reserve exhaustive measurements, matched three-repeat decisions and full sweeps for later verification. The rules below describe that full protocol wherever it differs from this exception.

## Routine optimization budget

From O04 onward, routine development timing has a **hard 180-second ceiling per optimization step**, shared by setup, process launches, the immediate control, all alternatives, warm-ups, stalls and retries. The clock starts when the timing runner starts. Charge earlier timing attempts on the same step against that budget. Tests, builds and untimed image comparisons stay separate. Do not restart the allowance per mode, case or retry. Stop at the deadline, mark the interrupted attempt cancelled and remaining modes deferred.

Use [screen.py](../verification/screen.py) with one fixed representative 1920 × 1080 (Full HD) scene, the immediate control once, then each alternative once. Use scroll for O04. Record another fixed scene if necessary to exercise a later optimization. Each process runs one second of warm-up and three seconds of samples, with an eight-second no-progress timeout and the shared deadline taking precedence. The screen uses the existing continuous scene clock, sampled over a shorter interval. Keep complete frames, counters, all failures and image comparisons. The outcome `screened` cannot enter a formal pair, certify performance or select a production default. Inactive modes and missing data remain visible.

This replaces routine A4 timings and milestone sweeps. The formal schedule below, including full-resolution paired trials, requires an explicit request. It remains the standard for acceptance claims. The 60 Hz product goal and correctness thresholds are unchanged.

## Comparison schedule (A4)

For explicitly requested formal verification only, the minimum per implemented alternative is to use every named case in its row below at 1920 × 1080 on the reference Mac. The short names sparse, dense, panels, lines and reduced mean the five diag IDs above. Scroll, zoom, radius and smooth are the four showcase scripts. H means 100000-dense50-animated. B4 uses all 18 primary cases at this size. In addition, run the distinguishing checks in the [catalogue](../coverage.md#optimization-coverage), including all branch alternatives and edge cases. If a selected scene never engages the variant, add a versioned activating case with identical inputs for its controls. An inactive comparison cannot establish a speedup.

| IDs | Targeted cases per variant |
|---|---|
| O02–O07 | sparse, dense, scroll |
| O08–O13 | panels, scroll, zoom, reduced |
| O14–O20 | lines, dense, smooth, radius |
| O21–O26 | sparse, dense, H |
| O27–O34 | panels, lines, reduced, H |
| B1–B3 | sparse, dense, lines, smooth |
| B4 | All primary cases at 1920 × 1080, plus the moving-hole and removal correctness controls |

Use the same three paired repeats per timed comparison against untuned and immediate controls. When they are identical one comparison suffices. Keep quality, build conditions and stimulus fixed. Include total pass cost. Label hardware limitations or unavailable timings explicitly. Run a full sweep with the cumulative correct configuration after O07, O20 and O34, then with the final selected configuration after B1–B4. A sweep covers both sizes, all 36 local stress combinations, eight showcase combinations and the ten stock pairs per size where equivalent. Repeat applicable visual acceptance before timing. Retain the five diagnostics in later full baseline and final comparisons at both sizes, separately from the sweep totals. No default selection solely from targeted results. Do not require a full sweep per individual alternative.

## Evidence and decision rules

1. After visual correctness, profile O01 and collect the untuned baseline before optimization. Preserve all available baseline attempts, including failures. Do not time builds, startup, reference captures, diagnostic overlays or per-frame readbacks as production work.
2. On the reference Mac only, use the existing debug profile and Metal. Record hardware, OS, toolchain, revision, effective settings, display rate, profile, backend and scene version. Use 1920 × 1080 and native separately. This is 36 stress combinations, plus eight showcase and twenty matched combinations before repeats, if dimensions differ. Full five-platform support remains a separate goal.
3. For each case and size alternate control and candidate three times in order AB AB AB. Record all individual repeat results. Give both sides the same reset and warm-up. Isolate other applications’ activity and flag thermal or scheduling disruptions. Record frame times from update start through completion of all frame GPU work with identical synchronization. Include submission, preparation, effects and compositing. Report display rate separately. Mark display-limited results unverified if independent completion timing is unavailable.
4. Save one fresh JSON report per repeat with identification above, repeat, count requested and actual, minimum and maximum visible count, distribution, motion, opacity, overlap evidence, sample timestamps, all measured frame durations, stage costs where available, failures and missing instrumentation. Use temporary capture locations outside the build tree. Record source and binary digests. Preserve script metadata and frame phase for matched images. No report may silently exclude slow frames.
5. For each repeat use the middle sorted value for median, averaging the middle pair for even counts, and rank ceil(0.95 × sample count) for p95. Each of the four showcase interactions must independently meet the 1/60 s threshold on at least 95% of frames in **each** repeat. Stress has no FPS floor. A stall of 60 seconds without a completed frame, including the first frame, is a timeout. It yields no speedup claim. Resolve crashes and bad output before optimization. An attempted timed-out baseline does not waive final completion.
6. Compare medians and p95 separately by device, scene and size. For each metric take the middle stock repeat as reference R and the maximum absolute difference from R across its three repeats as margin E. If E > 0.05R, or results are unstable, report inconclusive. Otherwise candidate middle result ≤ R + E meets parity. Ties are within ±E. Choose among verified variants by p95 first, median second. Do not pool missing cases.
7. Follow [matched frame guidance](../../../docs/agents/rendering-verification.md) for metadata and pixel comparisons. The generic six-round runner addresses a different protocol. Its summaries alone cannot satisfy these three-repeat rules. The provisional geometry and color tolerances and missing-device policy in the specification still apply.

## Extended LOD

The development screen `lod-10000` uses 100 × 100 top-level results. Cycle through five equal categories of 2,000 each. Include simple primitives, complex polygons and stars, quadratic curves and polylines, nested Boolean differences with a visible hole, and painted shapes with halo effects. Each difference has four primitive operands. Report these 8,000 operands separately from 10,000 results. The workload has 16,000 input primitives including ordinary shapes.

Run full detail, the original automatic policy and extended automatic detail on identical continuous zoom inputs, 1920 × 1080 on macOS debug, within one 180-second ceiling including setup, stalls and retries. Preserve incomplete attempts and all failures. Record median, p95, transitions, activation by reduction, fallbacks and available work and traffic counters. Keep unobserved shader evaluations, iterations and hardware traffic unavailable. Validate reference pixels and motion separately. Keep formal and exhaustive timing deferred. The old 96-entry scene cannot establish complex-case coverage.

Use `o10-membership`, `o11-auto` and `o11-extended` in that order. The three modes share the same multi-draw execution with persistent pixel reuse disabled. Each result zooms about its own center at scale 1.2 − 0.45 cos(2πt/3). Centers stay fixed so the count remains constant. A three-second interval covers one nominal cycle. Report actual frame starts, since slow modes may sample different phases. A direction reversal between sampled frames is not an observed transition.

The 2,000 polygon results alternate eight-corner concave stars and octagons. Each edge has a redundant exact midpoint. The path results alternate stroked quadratic curves and polylines. Each compound cuts a center hole and then applies a second cutter made from a two-disk union. Every fifth second cutter intersects the base. The other 1,600 are disjoint. The final category uses a colored disk with glow. The test stresses these specific reductions and does not establish performance for arbitrary user geometry.

The extra counters in `reductions` give polygons reduced, polylines reduced, quadratic guards enabled, cutter subtrees rejected and vertices removed, per sampled frame. Guard eligibility does not measure solver invocations. `tiles.upload_bytes` includes the uploaded style and command buffers, including draw headers. It excludes device reads, driver padding and framebuffer traffic. Report hardware traffic and iteration counts as unavailable without independent measurement.

## Fixed-zoom compounds

Use Full HD macOS debug Metal with the selected backend. The eventual matrix crosses 100, 1,000 and 10,000 top-level results with static and animated inputs and full and reduced apparent sizes. A cell has four ordered modes: full geometry/full effects, reduced geometry/full effects, full geometry/reduced effects, both reduced. Keep scene version, phase, camera, order, target, cache policy, AA, precision and non-LOD settings identical. Animate edits at a constant zoom. Never pool different scales or animation phases. Record UI scale, display policy, actual physical footprint and effect/intermediate dimensions. Resolve apparent size as for O11. Unknown physical metadata uses physical pixels. Display simulations are separate from physical-device observations.

Each result is a clipped UI surface with a smooth union and two overlapping hole cutters. Apply a gradient, outlined holes and exterior, lighting, drop shadow, glow and surface blur to the completed compound. Keep all effects present at both detail levels. Check the same fixed-phase images against full detail before timing. Require unchanged topology, thin features, lighting, AA, effect support, clipping and compositing under SC-002. Verify active reductions per result, not just requested flags. Report actual activation and fallbacks in both dimensions, median and nearest-rank p95, frame counts, available CPU stages, storage and shader work, and unavailable counters. Compare geometry, effects and both against full, and both against each single path. Classify inactive or mismatched paths, failed visuals, missing data and fewer than 20 frames per mode as inconclusive. Single screens are descriptive only, even when sufficiently populated.

This is one development step with one shared 180-second timing allowance. Prioritize a complete four-way 100-result static cell at reduced size. Defer remaining cells explicitly. Never allocate a full target per effect-bearing result for large counts. Check adapter layer limits, batch or pack with matched overhead in all paths before attempting larger loads. Keep motion through thresholds outside steady-state timings.

## Repetition by count and zoom

This O13 extension isolates copy count using dots. The [mixed 40-placement probe](../evidence/variants.md#o13-procedural-backgrounds) remains a separate correctness and timing record. Do not combine its results with these comparisons or generalize dot results to other shapes.

| Authored placements | Columns × rows | Fixed 0.5× | Fixed 1× | Fixed 2× | Animated zoom |
|---:|---:|---|---|---|---|
| 10 | 5 × 2 | Deferred | All three | All three | All three |
| 100 | 10 × 10 | Deferred | All three | Deferred | Deferred |
| 1,000 | 40 × 25 | Deferred | Compact only | Deferred | Deferred |
| 10,000 | 125 × 80 | Deferred | Compact only | Deferred | Deferred |

[Development results](../evidence/variants.md#compact-domain-repetition) show completed paths only. Formal repeats are deferred in every cell.

Each cell compares explicit, hybrid and compact paths. Use the same binary and a single centered finite row-major array of solid circles with local radius 2 and pitch 6 on both axes. Center the array by translating the parent so local copy centers stay integral. One local unit equals one render pixel at 1×. Count placements, not ECS nodes, repeated fields or shader evaluations. The largest array spans 1,496 × 956 render pixels at 2× before AA. All copies should remain on screen. Independently count transformed circles intersecting the viewport after clipping, before occlusion, for every frame. Record the authored count and observed visible range. Reject mismatches.

Use independently constructed explicit transforms for the reference loop and the existing O13 hybrid that folds regular cells but retains explicit storage. Build the compact input directly from its parameters, with no explicit table at any point. Keep the candidate-list policy, scene, layout, camera, scale anchor, color, AA, target format, tile size, cache policy and other settings matched across all three. No witness shape. Verify execution even with zero rejected tiles. Record which representation was authored and evaluated, folded field counts, table or descriptor bytes, exceptions and fallback reasons. A silent switch between representations invalidates the comparison.

Record end-to-end frame statistics without profiling. Use separate matched O01 diagnostic samples under the same deadline for CPU preparation cost, payload and other available counters. Report placement-only bytes separately from total upload, including evidence for constant regular storage across counts. Label unavailable values and never substitute an estimate for a hardware measurement.

Run fixed scales in separate processes with no camera motion. Then animate about the viewport center with scale `1.25 − 0.75 cos(2πt / 3)`, where t is elapsed monotonic time in seconds from measurement start. This is one three-second cycle from 0.5× to 2× and back. Never advance by completed frame count. Record sample times and scales. Require samples in both directions and near both extrema (within 0.15 s of 0, 1.5 and 3 s) for an animated comparison. Keep animated results separate from fixed levels.

Before timing a complete comparison, compare matched Full HD RGBA8 captures at its fixed scale or at t = 0, 0.375, 0.75, 1.125, 1.5, 1.875, 2.25, 2.625 and 3 s for animation. Check finite ends, seams, dot visibility and loop closure against explicit evaluation under SC-002. Record maximum error and differing pixels. A failed image check blocks timing for the affected comparison.

Use the existing macOS debug target and Metal at 1920 × 1080. The [routine budget](#routine-optimization-budget) applies **once across this extension**, including startup, controls, warm-ups, stalls and retries. Prioritize complete comparisons at 1× and reserve time for a complete animated comparison. Defer remaining scales or counts that cannot fit. Run only a representative subset that fits. Guard against the cost of the explicit large arrays. Permit a separately validated compact-only sample when a large explicit run is unsafe or cannot fit. Never use a partial row to claim a crossover. Preserve partial records, mark interrupted attempts cancelled and unstarted comparisons deferred. No extra allowance per cell. Formal repeat runs require a separate request.

For every path and cell retain completed frame count, median and nearest-rank p95 end-to-end time, activation, visual result and status. Compare only complete matching pairs with at least 20 frames per path. A single development run is descriptive. For explicitly authorized formal runs use three paired repeats under A4 and measure variation per metric and cell using the corresponding control. Compare compact against explicit and hybrid independently and retain the hybrid versus explicit result. Require consistent wins beyond variation in all repeats. Report crossover intervals between adjacent tested counts at a fixed zoom, or adjacent fixed zooms at a fixed count, separately for median and p95. Report animated crossover by count separately. Do not interpolate a precise threshold. Distinguish no observed crossover in complete evidence from inconclusive evidence due to missing, inactive, noisy or inconsistent runs. Preserve the existing smoothness-first default policy.
