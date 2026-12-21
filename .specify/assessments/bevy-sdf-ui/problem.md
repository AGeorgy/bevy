# Problem Definition: Desktop-first SDF shape rendering for Bevy

- **Slug**: bevy-sdf-ui
- **Created**: 2026-12-20
- **Inputs used**: [Intake](intake.md), [Research](research.md) and George’s scope clarifications

## Problem Statement

George needs to inspect SDF shapes and their Boolean combinations at different zoom levels and measure how rendering scales as more shapes overlap and move. He wants to retain existing Bevy UI transforms and Flexbox and has no matched desktop or mobile measurements for those workloads. [Research](research.md#data--constraints)

## Affected Users & Stakeholders

- **Primary user and decision maker** — George, the Bevy developer requesting this work, needs to judge whether shape rendering meets his visual and performance needs. [Intake](intake.md#restated)
- **Related users** — Bevy developers have requested geometric drawing within interfaces, including curved connectors and selection outlines. These requests establish interest in shapes. They do not establish demand for an independent UI system. [Research, D3–D4](research.md#users--demand)

## Goals

- **Rendering constraint** — George requires fullscreen SDF rendering for v1. The earlier comparison with bounded quads remains research context.
- **Visual showcase** — George can zoom and scroll through one area to inspect every supported v1 shape, every setting at representative values and edge cases, and examples of each Boolean operation on overlapping shapes. George can adjust settings interactively.
- **Original benchmark shapes** — Circles, ellipses, rectangles with per-corner radii, capsules, straight and dashed segments, triangles, polygons, stars, rings, arcs, pie sectors and quadratic Béziers.
- **Expanded v1 scope, 2026-12-21** — The [expanded v1 catalogue](../../../specs/008-bevy-sdf-ui/coverage.md) adds the linked 2D shapes, gradients, effects and techniques. All optimization comparisons follow baseline measurement.
- **Composition** — The showcase covers nested combinations of union, intersection, subtraction and exclusive OR (XOR), each in hard and smooth forms, including smooth XOR.
- **Separate stress-test application** — George can measure how performance changes with an adjustable number of varied shapes. The reference loads are 1,000, 10,000 and 100,000 visible shapes. Measure uncapped performance with no minimum FPS requirement. At each count, compare spread-out and heavily overlapping shapes, each static and animated. Spread-out cases are opaque. Heavy overlap runs at 100% and 50% opacity with otherwise identical inputs. Animation includes translation, rotation and scaling.
- **Platform coverage** — Use George’s Mac as the primary performance reference. V1 also targets Windows, Linux, iOS and Android. Both the interactive showcase and the separate stress-test application must run on all five platforms.
- Keep zooming and scrolling responsive in the showcase. Maintain usable interaction on the agreed mobile devices. [Research](research.md#data--constraints)
- Preserve legible shape boundaries and correct overlap and clipping as shapes move, resize and scale. [Research](research.md#prior-art)
- Let George author SDF shapes using the existing transforms and Flexbox layout in `bevy_ui`. [Intake](intake.md#restated)

## Non-Goals

- Removing the `bevy_ui` dependency or extracting a shared layout crate is outside v1. Dependency removal is scheduled for v3. The approach remains open.
- Interactive widgets move to v2. The showcase still supports zoom, scrolling and interactive adjustment of shape settings. V1 excludes widget input, focus, accessibility and hit testing.
- V4 introduces SDF text rendering. V1 excludes all text support, including labels, text entry, fonts, shaping, measurement and glyph rendering. [Intake](intake.md#restated)
- Start fresh. Reuse, migration and compatibility with earlier in-repository SDF work are excluded. [Intake](intake.md#restated)
- Building a whiteboard application remains outside this assessment. [Research](research.md#recovered-optimization-discussion)

## Success Metrics

| Outcome | Signal | Baseline |
|---|---|---|
| Showcase coverage | Compare the configurations and Boolean combinations visible in the showcase with the agreed v1 catalogue. Check for missing shapes, broken contours or incorrect overlap at different zoom levels and scroll positions. | Coverage has not yet been measured. |
| Stress-test scaling | Record median and tail frame times for all 18 reference cases (3 counts × 3 distributions × 2 motion states) on each of five platforms, for 90 platform and workload combinations per resolution. Keep the shape mix comparable across cases. | No measurements yet. |
| Showcase frame budget | At both resolutions, at least 95% of interactive frames finish within 1/60 second (about 16.67 ms) on every platform. Distinguish rendering throughput from displayed refresh rate. | Unmeasured. |
| Matched performance | Median and tail frame times during the same interactions at matched visual quality. Require at least parity within measurement noise for comparable scenes against clean upstream Bevy at the same revision, resolution, scale, backend and build profile. Report CPU and GPU time separately to explain differences. | Unknown for George’s workload. The historical button benchmark measures a different change. |
| Mobile responsiveness | Sustained median and tail frame times during the agreed mobile interactions, including any slowdown over time. | Unknown on target devices. |
| Rendering correctness | Compare reference images and inspect motion. Allow minor antialiasing differences at edges. Missing shapes, seams, incorrect Boolean results, clipping errors, flicker and stale frames fail. | Unknown for the selected shapes. |
| Bevy UI integration | Compare shape placement, size and transforms against equivalent stock UI layouts during resizing, scrolling and scaling. | Existing `bevy_ui` behavior is the reference. |
| Familiarity (qualitative) | George can express and predict the layout and transform behavior of a representative screen using his existing Bevy knowledge. | Stock Bevy conventions are the reference. No comparison yet. |

Compare performance at 1920 × 1080 and at each device’s native resolution. Use George’s Mac and available physical devices for the other platforms. Record device model, GPU, refresh rate and actual render dimensions. Mark missing device results unverified.

Measurement basis — [Research, Data & Constraints](research.md#data--constraints) and [current Bevy behavior](research.md#prior-art). No speedup is assumed.

## Cost of Inaction

George can continue using stock layout and rounded panels. For more complex shapes he would still need to evaluate other drawing options and measure their performance. There is no measured frame-time penalty or quantified cost of inaction for his workload. [Research, Market & Context](research.md#market--context)

## Open Questions

No unresolved questions for Define. Implementation choices within fullscreen SDF rendering remain open.
