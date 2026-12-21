# Idea Intake: Desktop-first SDF rendering for Bevy 2D UI

- **Slug**: bevy-sdf-ui
- **Created**: 2026-12-20
- **Source**: pasted text
- **Type**: new-capability

## Idea (as captured)

> I want to create a new 2D UI for baby based on SDF rendering. I want to make it working for mobile and desktop. But my primal target is a desktop.

George confirmed that “baby” refers to Bevy.

## Restated

Create a new 2D user interface for Bevy using signed distance field (SDF) rendering. It should work on both desktop and mobile, with desktop as the primary target. George’s Mac is the performance reference. Windows, Linux, iOS and Android are also supported targets.

V1 requires fullscreen SDF rendering for shapes, with transforms and Flexbox for arranging them. Interactive widgets move to v2. All text support is out of scope, including labels, text input, font handling, shaping, measurement and glyph rendering.

V1 uses the existing `bevy_ui` dependency for familiar authoring, transforms and Flexbox. Keep that dependency through v2. Remove it in v3 and add SDF text support in v4. The SDF renderer starts fresh.

## Origin & Context

- **Raised by**: George on 2026-12-20
- **Trigger**: [NEEDS CLARIFICATION: What prompted the request for a new UI?]

The desktop workloads are a zoomable, scrollable showcase with adjustable settings and a separate stress-test application. See [the agreed catalogue and workloads](problem.md#goals). Both examples, including all 18 stress cases, must run on all five platforms.
