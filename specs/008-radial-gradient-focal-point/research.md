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

**Arithmetic check** — In double precision, evaluated six (radii, requested offset) pairs in pixels: ((60,60),(-20,-10)), ((80,40),(30,-10)), ((80,40),(0,-39)), ((30,30),(24,18)), ((40,22.5),(24,18)), ((20,10),(24,18)). For each integer degree and fractions 0, 0.25, 0.5, 1 and 1.25 along the line from effective focus to rim, compared distance with fraction times horizontal radius. Maximum absolute error across 10,800 samples was 3.41 × 10⁻¹³ pixels (rounded). This checks the algebra only. See the [verification record](tasks.md#focal-point-only-scope) for rendered and timing evidence.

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

The feature therefore reuses `clip_polygon` and the existing render pass. The custom clipping prototypes and shared antialiasing investigation are recorded in the earlier version of this document at `b2133086b`. They are outside the current feature. See the [matched timing results](tasks.md#focal-point-only-scope).
