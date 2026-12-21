# Decision: Fullscreen SDF shape rendering in Bevy UI

- **Slug**: bevy-sdf-ui
- **Decided**: 2026-12-20
- **Verdict**: go
- **Artifacts reviewed**: [Intake](intake.md), [Research](research.md), [Problem](problem.md), [Concept](concept.md)

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | strong | George identified concrete inspection and scaling needs. Independent Bevy requests describe missing geometric drawing use cases. [Research, D3–D4](research.md#users--demand) |
| Evidence strength | adequate | Stock code, analytic formulas and spatial rendering precedents support the concept. No matched measurements demonstrate target performance. [Research](research.md#prior-art) |
| Value vs. inaction | adequate | Stock layout and panels remain useful, but leave the requested shape combinations and scaling comparisons unresolved. [Problem](problem.md#cost-of-inaction) |
| Feasibility / appetite | adequate | B offers a credible way to limit repeated work. Its medium exploration budget covers evaluation only. Delivery across five platforms remains uncosted. [Concept](concept.md#options) |
| Strategic fit | adequate | Reusing existing layout and limiting v1 to shapes aligns with the [constitution](../../memory/constitution.md) on scope, compatibility and observable outcomes. This assessment establishes no upstream commitment. |
| Risk posture | weak | Dense animated overlap can defeat filtering. Native-resolution throughput, mobile limits and smooth Boolean correctness remain unverified. [Concept](concept.md#assumptions-to-validate) |

## Verdict & Rationale

**Go to specification with option B.** The problem and evidence justify defining the work. Spatial filtering can reduce irrelevant evaluations in moving scenes as well as static ones. A direct scan could examine 207.36 billion pixel–shape pairs in one 1080p frame at the largest reference count. Reuse across frames adds correctness risks during zoom and animation. [Concept](concept.md#recommendation)

The weak risk score limits confidence in delivery. Dense overlap can leave nearly every shape relevant to the same pixels. Stress cases have no FPS floor, but must complete with the requested workload intact. A failure to render the full count, incorrect contours, or a missed showcase budget warrants revisiting feasibility. No target is measured yet.

## Handoff to `$speckit-specify`

- **Problem** — Inspect SDF shapes and nested combinations at different scales and understand how shape count, overlap and motion affect performance.
- **Chosen approach** — Carry option B, fullscreen SDF rendering with spatial filtering, into specification. Fullscreen rendering and existing `bevy_ui` transforms and Flexbox are required. Spatial filtering is the assessed recommendation. Detailed design remains open.
- **In scope** — The full [shape catalogue](problem.md#goals), hard and smooth union, intersection, subtraction and XOR with nesting, a zoomable and scrollable showcase with adjustable settings and edge cases, and a separate adjustable stress application. Both examples run on macOS, Windows, Linux, iOS and Android.
- **Excluded** — Text, interactive widgets, splitting layout into a separate crate, removal of `bevy_ui`, earlier SDF implementation reuse, a whiteboard application and unrelated effects. V2 adds standard interactive widgets. V3 removes the SDF UI’s dependency on `bevy_ui`. V4 adds SDF text rendering. George’s 2026-12-21 revision adds the [expanded v1 catalogue](../../../specs/008-bevy-sdf-ui/coverage.md) and all thread optimizations, including cross-frame reuse after baseline measurement. The original appetite covered exploration only.
- **Showcase** — At least 95% of interactive frames within 1/60 second (about 16.67 ms) on every platform at 1920 × 1080 and native resolution. Require parity or better within measured noise against matched clean upstream scenes with comparable output. Check reference images and motion. Allow minor edge antialiasing differences only. [Success metrics](problem.md#success-metrics)
- **Stress** — Measure uncapped at 1,000, 10,000 and 100,000 visible shapes, spread out and heavily overlapping, static and animated with translation, rotation and scaling. Spread-out cases are opaque. Heavy overlap runs at both 100% and 50% opacity with otherwise identical inputs. All 18 cases apply on each platform at both resolutions. Record median and tail times, CPU and GPU costs, sustained mobile behavior, model, GPU, refresh rate and actual dimensions. Keep untested devices explicitly unverified.
- **Questions carried forward** — What repeatable showcase sequence defines the 95th percentile? How are visible count and heavy overlap quantified? Which images establish expected smooth XOR and coincident-edge behavior? How are minor edge differences and timing noise distinguished from failures? Which physical devices are available, and can measured throughput be separated from display refresh limits?
