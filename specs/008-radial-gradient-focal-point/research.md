# Research — Radial gradient focal points

The [specification](spec.md) selects interior focus with automatic centering and directional containment on resize. Implementation references below use `09695a8fb` (fork main). The assessment retains its historical source revision. Paths below are repository-relative.

## Authoring and compatibility

**Decision** — Use `focal_offset: UiPosition` as a displacement from the current gradient center. Zero is the default. The requester chose full UI element dimensions for percentage offsets. Preserve existing anchor, logical pixel, viewport and font sizing rules.

**Rationale** — `crates/bevy_ui/src/geometry.rs:1062–1226` defaults to CENTER and resolves a vector relative to the node center. Adding that vector to the gradient center gives the requested displacement without introducing a second state for automatic placement. At 1× scale, 25% of 200 pixels is 50 pixels even for a radius of 60. The [contract](contracts/radial-gradient.md) covers construction and migration. All six existing example literals use struct update syntax.

**Alternatives considered** — The previous optional absolute position allowed a node-anchored focus to stay behind as the gradient moved. That use case was an assumption. With a fixed offset the focus follows the center, as requested. Both approaches support `..default()` and both affect exhaustive literals. A plain vector loses responsive units. Sizing percentages against the gradient diameter or radius would give 30 or 15 pixels in the same example.

**Clipping and evidence** — Keep the full node’s dimensions through resolution. In `crates/bevy_ui_render/src/gradient.rs`, `prepare_gradient` clips geometry after gradient resolution. Keep local sample positions through clipping and account for edits while fully hidden. An opaque screenshot loses alpha information, so pair the visual baseline with transparent-target evidence. Treat screenshots alone as incomplete for SC-003.

## Layout and containment

**Decision** — Resolve the outer shape unchanged, then project only on-rim or exterior requests along the center-to-request ray into the ellipse. Use a half-physical-pixel inset capped at half the ray length. Preserve all interior requests and recompute from authored input on layout changes.

**Rationale** — `crates/bevy_ui_render/src/gradient.rs:343–368,548–602` already tracks computed node, target and gradient changes. `crates/bevy_ui/src/gradients.rs:607–658` returns two radii for all six sizing choices. Axis normalization handles eccentric ellipses and the inset meets SC-004 for untransformed nodes. For transformed content measure the inset in displayed pixels using the transformed ray length. See [geometry](data-model.md).

**Alternatives considered** — Bounding-box clamping admits exterior points near corners. Center fallback loses lighting direction. Storing the last valid focus introduces resize history. Insetting every point near the edge would violate strict interior placement.

## Distance and numerical conditioning

**Decision** — Evaluate the positive ray distance in horizontal-radius units, preserving the centered Euclidean distance. Use the rationalized expression on the cancellation-prone side. Pass the positive denominator coefficient from vertex preparation to avoid subtracting nearly equal rounded values per fragment.

**Rationale** — `gradient.rs:294–338,548–581` resolves stops against horizontal radius. `gradient.wesl:109–159,228–270` consumes a distance before applying stop ranges, hints and fill rules. The [derivation](data-model.md) gives the same distance at every point on the rim while allowing asymmetric transitions. Translating the existing distance would displace that rim.

**Alternatives considered** — Dividing by a normalized direction fails at the focus. Clamping the result to the rim would change stops beyond 100%. A single quadratic expression loses precision for rays pointing inward from near the rim.

**Arithmetic check** — In double precision, evaluated six (radii, requested offset) pairs in pixels: ((60,60),(-20,-10)), ((80,40),(30,-10)), ((80,40),(0,-39)), ((30,30),(24,18)), ((40,22.5),(24,18)), ((20,10),(24,18)). For each integer degree and fractions 0, 0.25, 0.5, 1 and 1.25 along the line from effective focus to rim, compared distance with fraction times horizontal radius. Maximum absolute error across 10,800 samples was 3.41 × 10⁻¹³ pixels (rounded). This checks the algebra only. Quantization, clipping, shader output and frame cost still need measurement.

## Transport and validation

**Decision** — Reuse the regular gradient UV attribute for a flat normalized focal offset. Keep regular vertex sizes, pipeline keys and batching unchanged. Use existing Rust, GPU pipeline and testbed infrastructure.

**Rationale** — `crates/bevy_ui_render/src/gradient.wesl:46–135` forwards UV without reading it in the fragment. The fragment uses the separate node-local point for coverage. `gradient.rs:147–184,775–790,890–965` shows the redundant second radial direction component and the 15-attribute layout. The pipeline selects 11 color spaces. Add validation for both antialias settings using this branch’s pipeline. `examples/testbed/ui.rs` accepts a scene name and uses a fixed window, so change node dimensions within a dedicated scene.

**Alternatives considered** — An extra attribute increases upload cost across regular gradients. A separate pipeline creates new permutations. Compiler-only tests cannot detect a mirrored offset or a seam between stops. Keep image checks separate from shader validation.

## Reference geometry and interactive controls

[AmanithVG’s radial gradient tutorial](https://www.amanithvg.com/docs/tut/003-radial-gradients.html) gives an independent geometric reference. For focal point F and sample X, let B be the forward intersection of the ray FX with the outer circle. The stop fraction is |X − F| / |B − F|, with 0 at F. Normalizing both axes extends the same rule to an ellipse. The shader returns this fraction multiplied by the horizontal radius. The test oracle uses a geometric search instead of the shader’s quadratic. The tutorial’s controls inspired the example handles. Our center drag preserves the authored offset, and the focus drag preserves the center.

[MDN’s center and focal point example](https://developer.mozilla.org/en-US/docs/Web/SVG/Tutorials/SVG_from_scratch/Gradients#center_and_focal_point) uses a 100 × 100 rectangle starting at (10, 10) in a 120 × 120 frame. The gradient’s outer center is (60, 60), its radius is 50, and its focus is (35, 35). The corresponding Bevy displacement is (−25%, −25%) of the rectangle. The reference uses red and blue in sRGB. The comparison concerns gradient geometry and stops, excluding SVG text, stroke and guide marks.

## Scope decision

The user chose existing Bevy clipping semantics and focal-point performance. The previous absolute crop test required a clipped rounded border to reproduce every pixel of a separately triangulated full border. The existing renderer already differs at some edge pixels when clipping changes the triangles. A new focus needs to preserve the same geometry and sampling coordinates under a given clip.

An isolated debug build used the UI and renderer from `0a077b635` and the same centered fixtures as the narrowed build. Both ran the previous 40 border comparisons at each of 1× and 2× on Apple M1 Pro Metal, with displacement disabled throughout because pre-feature Bevy has no independent focus. The 80 checks include repeated controls. In both builds the comparison to a separately rendered full shape flagged 61 pixels across 32 checks, including a missing opaque pixel at tile coordinate (186, 279) at 2×. Comparing the same render between builds instead yielded byte-identical RGBA for all 80 crop/reference pairs, 92,160,000 bytes in total. The feature adds no differences in these controls.

The feature therefore reuses `clip_polygon` and the existing render pass. The experiments below are historical. The shader edge list, custom scissor and shared UI antialiasing work are outside the current feature. Earlier diagnostic test names refer to the corresponding historical commits, not the current testbed.

## Full-quad clipping experiment — 2026-12-12

**Status** — Investigation only. The renderer still uses the shared 148-byte, 15-attribute layout. FR-006 and SC-005 remain open for the additional cases below.

Both prototypes preserve the original triangles. The CPU prototype intersects each horizontal line of pixel centers with the ancestor rectangles and groups identical consecutive spans into scissor rectangles. Each group redraws the quad. The shader prototype computes signed distances from each original corner to each ancestor edge that cuts the quad. The fragment shader interpolates those distances and returns transparent black outside any edge. Eligibility is independent of stop count. Both skip irrelevant enclosing edges. The shader prototype uses one extra four-float attribute on every gradient, increasing stride from 148 to 164 bytes. It has a hard experimental limit of four cutting edges across the entire ancestor chain.

**Method** — Apple M1 Pro, Metal, macOS debug, Rust 1.97.1. Offscreen 512 × 512 target, 64 rotated rounded borders with three stops and displaced focus. Each block warms 50 frames and measures 150 app updates including the blocking device wait. These are end-to-end frame times, not GPU timestamps. Each comparison ran prototype, current renderer, current renderer, prototype. The table reports the mean of the two block medians in milliseconds. One CPU comparison overlapped compilation, so treat that comparison as directional. A repeated logger initialization warning occurred between app instances outside timed sections.

| Workload | Current in shader comparison | Shader edges | Current in CPU comparison | CPU strips |
|---|---:|---:|---:|---:|
| Unclipped | 13.32 | 13.37 | 13.37 | 15.98 |
| Aligned | 13.81 | 13.25 | 13.84 | 13.85 |
| Fractional | 13.27 | 13.31 | 15.16 | 14.30 |
| Rotated 30° | 13.28 | 13.22 | 14.64 | 52.21 |

**Recommendation** — Reject per-strip redraws. Continue testing independent shader coverage. Before adoption, exercise deeply nested clips with more than four cutting edges, heavy overdraw and both web backends. Compare a separate per-draw edge list with the inline attribute prototype before changing the layout budget. A four-edge limit would be a regression for nested clips. The differences in the shader comparison are too small to establish a speedup or performance equivalence.

Local evidence is under `target/focal/quad/` (prototype sources, workload and visual comparator) and `target/focal/logs/{quad,planes}-blocks.log`. The timing workloads were separate from the image checks.

**Rendering comparison** — At each of 1× and 2×, compare the same 15° rounded border against its full image at identical coordinates. Include the initial crop, ordinary and scaled crops with AA on/off and centered/displaced focus, a redundant parent shifted 0.25 units with an inverse child translation, six fractional translations (0.001, 0.0625, 0.125, 0.25, 0.3, 0.375), seven rotations (1°, 5°, 10°, 12°, 20°, 30°, 45°), and white fills with one or two stops. The extra transforms and solid fills run with AA off. Of 50 cases the current renderer failed eight with ten retained-pixel mismatches, including one at 1×. Both prototypes passed all 50 with zero channel error, spill or mask errors. This comparison excludes the separate hide/reveal checks. Reports are in `target/focal/quad/target/focal/{original,strips,planes}/border-{1,2}.json`.

## Per-draw edge list — follow-up

The accepted direction keeps the quad and stores edges outside the vertex. The renderer composes the node and ancestor transforms on the CPU, skips noncutting edges and evaluates the remaining half-planes against the interpolated local point. A shared, unfiltered RGBA32Float texture supports WebGL2 and WebGPU without a storage buffer or an extra vertex attribute. The texture grows to accommodate the frame's lists. Each edge uses 16 bytes plus any row padding, and each processed fragment reads up to one texel per cutting edge. The zero index bypasses reads. An eight-edge GPU fixture and a 32-edge CPU comparison exercise nesting beyond the inline prototype.

### Clipping cost

Apple M1 Pro, Metal, Rust 1.97.1 macOS debug, 512 × 512 offscreen. Each workload used 64 displaced three-stop radial borders rotated 15°. Ordinary borders measured 56 × 32 with 36 × 64 parents. Fractional parents shifted 0.125 units and rotated parents turned 30°. The overdraw case used 192 × 192 borders under 4 × 64 parents rotated 30°. Each block had 35 warm-up frames and 100 measured updates including a blocking device wait. Values are means of the two block medians in milliseconds. Each workload retained 64 prepared draws, 64 separate batch ranges and one pipeline. Logger reinitialization warnings occurred outside timing between app instances.

| Workload | Previous renderer | Inline prototype | Edge list | Edge list repeat | Edge list with conservative scissor |
|---|---:|---:|---:|---:|---:|
| Unclipped | 13.185 | 13.276 | 13.180 | 13.248 | 13.299 |
| Aligned | 13.811 | 13.335 | 13.264 | 13.279 | 13.442 |
| Fractional | 13.286 | 13.290 | 13.171 | 13.263 | 13.376 |
| Rotated | 13.132 | 13.165 | 13.269 | 13.354 | 13.515 |
| Narrow opening | 13.133 | 13.482 | 14.400 | 14.562 | 14.002 |

The first three columns ran in forward and reverse order. The last two ran in a separate comparison, bounded first and last. The conservative scissor saved 0.56 ms on the narrow opening while ordinary clipped workloads increased by 0.11–0.16 ms against the unbounded list. It keeps overdraw bounded for large hidden regions. The 50% area cutoff is a heuristic. Polygon intersections supply only the outward-rounded bounds. Triangle positions, stop spacing and exact edge coverage remain independent of this optimization. All 18 story files matched the unbounded list byte for byte. The stress case still costs more than the earlier renderer. These short comparisons establish the trade-off on this machine only. See `target/focal/logs/edges-timing.log`, `target/focal/logs/edges-paired.log` and `target/focal/edges/radial_focus.rs`.

## Shared UI border antialiasing

**Open, separate from ancestor clipping.** A 64 × 64 node with border width 8, corner radius 12 and a horizontal translation of −0.25 units is centered in a transparent 128 × 128 target. Under a 2× UI transform the left inner boundary lies at x = 15.75. Pixel (16, 64) lies entirely in the opening. Its center is 0.75 displayed pixels from the boundary but only 0.375 units away in local space. The shared `antialias` function in `crates/bevy_ui_render/src/ui.wesl` computes 0.5 − 0.375 = 0.125 coverage, giving alpha 32. The 1× control has zero alpha.

On macOS debug Metal, a plain white BorderColor control and a radial gradient with two opaque white stops both produced RGBA (99, 99, 99, 32) at 2×. The unclipped gradient had 248 nontransparent pixels wholly inside the opening. The clipped version matched every retained pixel within the normal tolerance and left every excluded pixel transparent. The test maps all four pixel corners back to the rounded opening, including the magnification and translation. Local evidence is in `target/focal/logs/four-plain.log` and `target/focal/logs/four-aa.log`.

The outer check measures the minimum distance from the pixel footprint to the rectangle of corner centers. In local coordinates that rectangle has half-size 20 and the outer radius is 12. Subtract the pixel half-width on each axis before measuring the positive distance. This excludes only pixels entirely clear of the curve. At 2× pixel (8, 4) lies outside and its right neighbor intersects the curve. The Metal control at (8, 4) returned alpha 33 for both a plain border and a two-stop gradient. The expanded fixture counts 36 wholly exterior pixels with coverage at 2× and zero at 1×.

The two checks have different purposes. `magnified_border_clip_parity` detects changes introduced by clipping. `magnified_border_boundaries` tests the absolute zero-coverage rule. A separate shared UI fix should test solid and gradient borders, anisotropic transforms, fractional translations, rotations and smoothing on/off. Keep the strict reproduction until the shared behavior is resolved. No change to the shared shader or SC-005 is implied by passing the parity test.
