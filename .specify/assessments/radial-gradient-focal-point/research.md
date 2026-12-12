# Idea Research: Independent focal point for Bevy UI radial gradients

- **Slug**: radial-gradient-focal-point
- **Created**: 2026-12-12
- **Evidence confidence (overall)**: medium — The geometry and precedents are documented. Demand rests on one request. [I, B, R, W, V]

## Users & Demand

- One requester wants independent focus control. The intake gives no motivating screen, failed attempt or frequency of use. This is stated interest. [I] (cited, confidence: high)
- Bevy’s examples show both a centered gradient and a circle positioned near the top left. The latter layers white and yellow over other gradients. These are authored demonstrations of placement, with no evidence that their authors needed a separate focus. [E] (cited, confidence: high)

## Prior Art

- Bevy’s original UI gradients work described one center. The current public type still has one position and an end shape. The default pairs the node center with ClosestCorner. [H, B] (cited, confidence: high)
- The SVG working draft distinguishes the start and end circles. It records that SVG 1.1 moved an exterior focus onto the boundary. SVG 2 allows it outside to align with Canvas, leaving areas outside the resulting cone unpainted. Its repeat example also distinguishes a focus exactly on the edge from one just inside. [W, lines 1034–1046 and 1070–1076] (cited, confidence: high)
- In Rust, resvg passes separate focal and end coordinates and radii to tiny-skia. Skia’s two-point conical gradient code distinguishes radial, strip and focal cases. Both precedents cover more geometry than the point requested here. [I, V, S] (cited, confidence: high)

## Market & Context

- Moving the existing center works for a displaced glow. It also moves the end shape and can change its size when the radius depends on a nearby edge. A single current radial gradient cannot hold that outline fixed while moving the origin of its color transitions. [B, R, E] (cited, confidence: high)
- An author reproducing an SVG highlight with a fixed circular outline and offset bright spot could encounter a visual mismatch. No affected Bevy asset or measured rework cost was supplied. [I, W, R] (ASSUMPTION about user impact, confidence: low)

## Data & Constraints

- Bevy exposes six shape choices, including explicit circles and ellipses and four size rules derived from the node. Extraction resolves the shape from the center and uses its horizontal extent for stop resolution. [B, R] (cited, confidence: high)
- The shader computes distance from one center after scaling the vertical offset by the axis ratio. Opposite points at equal offsets therefore get the same distance. For example, 20 pixels left and right both yield 20 regardless of the ratio. This is a source-level deduction, without a GPU capture. [R, G] (cited, confidence: high)
- A search for `RadialGradient {` under `examples/` found six literals across three files. This measures repository example coverage only. [E, T] (cited, confidence: high)

## Evidence Against the Idea

- The existing stacked example already achieves an off-center highlight by moving a circle. If that is the requester’s entire goal, the extra control may add little. The intake leaves that distinction open. [E, I] (ASSUMPTION about sufficiency, confidence: low)
- External precedent does not give a single answer for exterior focus behavior. The historical difference matters visually because some pixels can receive no gradient color. No Bevy-specific expectation is recorded. [W, I] (cited, confidence: high)
- The evidence reviewed contains no independent demand count, observed workaround cost or rendering benchmark. The renderer precedents establish capability alone. [I, E, V, S] (cited, confidence: medium)

## Gaps & Open Questions

- [NEEDS CLARIFICATION: Which UI element or reference image shows the desired effect? What should remain fixed when the focal point moves?]
- [NEEDS CLARIFICATION: What should appear when the focus touches or crosses a circle or ellipse, including areas that might otherwise show underlying layers?]
- [NEEDS CLARIFICATION: Which users have encountered this limitation, how frequently, and what do they do today? No live issue count, interviews or usage telemetry were available in this review.]

## Sources

Local paths refer to checkout `0c68436ec` unless noted.

- I — [Intake](intake.md), user request dated 2026-12-12.
- H — Local Git commit `bf20c630a`, UI Node Gradients, objective and description of Position.
- B — `crates/bevy_ui/src/gradients.rs` lines 367–408 and 590–666.
- R — `crates/bevy_ui_render/src/gradient.rs` lines 700–730 and 1026–1030.
- G — `crates/bevy_ui_render/src/gradient.wesl` lines 95–100 and 135–142.
- E — `examples/ui/styling/gradients.rs` lines 176–181 and `examples/ui/styling/stacked_gradients.rs` lines 45–78.
- T — `examples/testbed/ui.rs` lines 2333, 3963, 4010 and 4025.
- W — [SVG Working Group, paint servers](https://github.com/w3c/svgwg/blob/master/master/pservers.html), revision 899b4bbc, lines 808–891 and 1034–1076 (host: github.com, policy: allowlisted).
- V — [resvg, path painting](https://github.com/linebender/resvg/blob/main/crates/resvg/src/path.rs), revision 8fbbdf20, lines 136–149 (host: github.com, policy: allowlisted).
- S — [Skia, conical gradients](https://github.com/google/skia/blob/main/src/shaders/gradients/SkConicalGradient.cpp), revision 89443a21, lines 92–105 and 247–290 (host: github.com, policy: allowlisted).

Retrieval limits (excluded from evidence)

- https://github.com/w3c/svgwg/blob/main/master/pservers.html (host: github.com, policy: allowlisted) — HTTP 404. The master branch above was readable.
- https://github.com/linebender/tiny-skia/blob/master/src/shaders/radial_gradient.rs (host: github.com, policy: allowlisted) — empty response. No redirect followed.
