# Implementation Plan: Fullscreen SDF shapes for Bevy UI

**Branch** `feature/bevy-sdf-ui` · **Date** 2026-12-21 · [Specification](spec.md) · [Catalogue](coverage.md)

**Input** — The existing 008 feature, all recorded clarifications and the [assessment handoff](../../.specify/assessments/bevy-sdf-ui/decision.md). Spec Kit reports the logical feature name `008-bevy-sdf-ui`. Git remains on the feature branch above.

## Summary

Build three feature-gated crates for fullscreen 2D shapes on existing UI layout. Deliver correct shapes, ordered groups, Boolean composition, gradients and effects in a text-free showcase. Supply a separate stress application. Verify appearance, measure the [time-limited untuned baseline](contracts/benchmarks.md#reduced-gate-b), then implement the full optimization catalogue. Spatial filtering is the leading proposal. No speed claim, performance test or source change is part of this planning phase.

### Decisions for task creation

Use the [current specification](spec.md#functional-requirements) and [pre-task decisions](checklists/pre-task.md#notes) when an older review differs.

- **Pre-task CHK013** — The last geometric operand in current hierarchy order supplies the subtraction base and its paint. Apply earlier operands as cutters in order. Recompute after hierarchy edits. Layout-only nodes contribute no operand. Repeated uses count separately.
- **Pre-task CHK014** — Skip and diagnose only incompatible visuals on either camera. Preserve layout, valid content and other views. Restore corrected visuals on the next updated frame.
- **Pre-task CHK037** — V1 reads computed layout for SDF drawing through its own extraction step. Splitting layout into a shared crate is outside v1 and remains only a possible v3 approach. Keep the existing UI drawing crate untouched.

### Four planning findings

| Alignment checklist ID | Planning disposition | Inspectable outcome |
|---|---|---|
| CHK003 | [Parameter catalogue](contracts/parameters.md) | Q01–Q44, additional geometry, diagnostics, composition, modifiers, paints, lighting and effects with defaults, units and coupled domains |
| CHK010 | [Field and material references](contracts/blending.md) | Nine profiles with derivation, limiting behavior, numeric anchors, color and gradient distinctions |
| CHK019 | [Versioned sequences](contracts/benchmarks.md#chk019--fixed-source-sequence) | Fixed shape mix, size allocation, motion, fully contained extents, overlap measure and four separate timed scripts |
| CHK023 | [Stock comparisons](contracts/benchmarks.md#chk023--separate-stock-comparisons) | Ten named equivalence candidates with separate untuned controls and eligibility rules |

The four contracts supply planning references. The later PLAN-01 through PLAN-04 decisions are incorporated in the [interface contract](contracts/interface.md#consumer-surface). Reviewer markers remain unchanged. The two sets of checklist numbers are scoped to their respective files.

## Technical Context

- **Language/version** — Rust 2024, workspace minimum Rust 1.100.0. Follow this checkout’s WESL conventions and WGSL target.
- **Primary dependencies** — Existing Bevy 0.20.0-dev ECS, app, math, color, camera, asset, image, shader, UI layout, core pipeline and render crates. Use the existing wgpu 31 integration. Taffy 0.16 stays behind stock layout. No new external runtime dependency proposed.
- **Storage** — ECS authoring data, per-view transient GPU resources and later versioned caches. No persistent user database. Store captures and timings in fresh directories under `.cargo/bevy-evidence/`, outside the mbx cache and Cargo output.
- **Testing** — Focused Rust tests with LLVM and mbx on the managed macOS debug target, deterministic scalar references, actual Metal frame captures, independent visual review, targeted comparison traces. [Quickstart](quickstart.md).
- **Target platform** — macOS, Windows, Linux, iOS and Android. Use the [managed macOS debug target](../../docs/agents/rust-tools.md#managed-targets) on George’s Mac for local checks. Do not create a simulator build, worktree build, release profile or second target directory. Local evidence cannot establish shipping performance elsewhere.
- **Project type** — Optional workspace crates with feature-gated default plugins and root examples. No upstream publication.
- **Performance** — 60 FPS showcase, 95% within 1/60 s per interaction in every repeat. Stock parity within measured noise where output matches. Prefer p95 then median. Stress has no FPS floor.
- **Constraints** — Fullscreen with unrestricted pass count, isolated UI mode per view, native transforms and Flexbox, no invalid public states, no hidden capacity truncation. Preserve the existing source and dependency boundaries outside the selected feature.
- **Scale** — 44 named source shapes plus extensions, 15 audit cases, 130 + 16 timed entries, 1,000–100,000 reference counts and adjustable counts, 18 stress cases per size. Two sizes yield 36 Mac combinations and 180 across five platforms.

## Constitution Check

| Principle | Before research | After design |
|---|---|---|
| I · Authority | Pass. Latest spec and user revisions govern. | Pass. Four findings mapped above. No task list or new product decisions assumed. |
| II · Clarification | Pass. Desktop priority, mixed views, paint and benchmark rules resolved. | Pass for planning. Proposed defaults and derivations are explicit. Revisit any behavior change before adoption. |
| III · Design | Pass. Reuse existing layout and compare alternatives. | Pass for planning. Three opt-in crates and an isolated camera path. Stock UI drawing stays unchanged. No default migration or new external dependency. Measure overhead before acceptance. |
| IV · Execution | Pass. TDD requested. | Pass for planning. Each story has a failing-first boundary below. Pair failures and reruns during task generation. |
| V · Verification | Pass. Matched stock revision and separate SDF control required. | Pass for planning. Hardware, image and timing verification remain open. Obtain independent standards and spec reviews before convergence. |
| VI · Scope | Pass. [Scope statement](spec.md#scope-statement) applies. | Pass. Later releases and unrelated fixes excluded. Carry unresolved evidence forward. |

## Project Structure

### Documentation (this feature)

- [research.md](research.md) — Phase 0 choices, citations, alternatives and risks.
- [data-model.md](data-model.md) — Entity ownership, relationships, transitions and validity.
- [contracts/interface.md](contracts/interface.md) — Proposed authoring, camera and error boundaries.
- [contracts/optimization.md](contracts/optimization.md) — Correctness control, complete optimization comparisons and safeguards.
- The four contracts above and [quickstart.md](quickstart.md) complete Phase 1. No tasks generated.

### Source Code (repository root)

Proposed future paths, none created in this phase.

```text
Cargo.toml                              feature forwarding, profile and example gates
crates/bevy_internal/                   optional dependencies, exports, default plugin gates
crates/bevy_sdf/                        typed geometry, fields, bounds and composition math
  tests/geometry.rs
crates/bevy_sdf_ui/                     ECS authoring, layout adapter, hierarchy and paint
  tests/composition.rs
crates/bevy_sdf_ui_render/              dedicated camera, extraction, passes and WESL
  tests/{views,catalogue,fixtures}.rs
examples/ui/sdf_ui_showcase.rs
examples/stress_tests/sdf_ui_stress.rs
examples/shared/sdf_ui/                 deterministic inputs
```

**Structure decision** — The agreed split allows geometry reuse without UI and authoring without GPU dependencies. The price is two additional manifests and typed boundaries. Keep shader resources private to the GPU crate. Neither modify nor depend on `bevy_ui_render`. Read-only stock comparisons remain necessary. [Camera and feature proposal](contracts/interface.md) supersedes the earlier stock-pass opt-out. Prove camera isolation first. If that path fails, report the concrete failure before proposing any stock change.

## Complexity Tracking

No constitution waiver requested. The material costs are a second UI drawing path, exact compound boundaries, diagnostic variants and persistent GPU history. Preserve exact mode as the comparison control and report approximate interior mode separately. Keep the first working control simple. Reuse existing stock infrastructure where compatible. A per-node material cannot meet the full-scene contract. Optimization complexity is explicitly requested, but a variant becomes a default only with evidence. A resource limit or insufficient precision is an open failure, never an implicit relaxation.

## Scope check

- **Stories 1 and 2, FR-001–005, FR-009–010 and FR-013** — Cover FR-017–018 and SC-009 first with a layout-only parent and a live-edited circle on a dedicated camera. Independent tests start with per-visual omission, diagnostics and retargeting on both camera types, then overlapping disk true-distance, authored-order paint and a two-hole cutter-first result. Preserve layout-only containers and ordinary cameras. Check a default stroke and fixed width through rotation. Keep the exact control and compare explicitly selected approximate interiors separately.
- **Story 4, FR-011–014 and FR-016** — Extend the same control to the complete catalogue. Require ordinary and limiting examples, independent profile references, effect and cache boundaries, text-free pointer and touch controls. The 15 source cases include both parts of case 4. A correct smaller subset is insufficient for full visual acceptance.
- **Story 3, FR-006–008 and FR-016** — Define the fixture tests before the stress app. First failure should expose a mismatched count, clipped animated shape or nondeterministic sequence. Build the examples before measuring. Compare matched frames, no performance data until visual readiness. Capture UI-only and ordinary controls in separate views or runs.
- **Story 5, FR-015, SC-003–008** — Start with an absent or incorrect report, then collect O01. Preserve failures and untuned evidence. Implement O02–O34 and B1–B4 against the [catalogue](coverage.md#optimization-coverage) with failing discriminating cases first. Review matched images. From O04, use one [three-minute development screen](contracts/benchmarks.md#routine-optimization-budget) per optimization step. Defer formal pairs and full sweeps until explicitly requested. Keep variant-level and end-to-end costs separate.
- **Compatibility and exclusions** — Freeze clean upstream at the [research revision](research.md) and preserve the unmodified ordinary path. Compare equal hierarchy, output and input sequence. No previous SDF implementation, widgets, text, dependency removal, general whiteboard or unrelated repairs. A later branch refresh requires remeasurement. Live visual judgment is the manual exception for perceived motion and approved images. Record the observer, sequence, frames and reason alongside automated comparisons.

## O11 extension

Keep the flat selectors as controls. Apply display normalization only to the selection thresholds. Use the existing physical coverage and damage tracking, keep unsupported input at full detail, and re-evaluate safety after edits. Share conservative curve tests with O14/O17/O18 and expression bounds with O15/O16. These first reductions do not close the later optimization matrix. Exercise all three input policies on simulated displays and compare the same 10,000-result zoom workload on macOS debug. See [the contract](contracts/benchmarks.md#extended-lod).

## Fixed-zoom compound experiment

T114a–c isolate geometry cost from effect cost in a matched four-way design. Use a single shared input generator and uncached output. Bound intermediate storage before allocation. Prioritize a complete 100-result set at reduced size. Retain the full-size comparison, scale simulations and larger workloads as explicit follow-ups when they cannot fit. Reuse O11 contour proofs. O15–16 own general expression and subtree changes. O27–29 own mask reuse, sampled field storage and resolution comparisons. Neither the old mixed zoom screen nor a single reduced-size run closes those tasks.

## O13 compact repetition

The original O13 hybrid recognized regularity after uploading explicit placements. Reopen O13 under FR-019 and FR-020. Keep domain math and checked constructors in bevy_sdf, the existing SdfCopies component in bevy_sdf_ui, and extraction, packing, conservative influence and field evaluation in bevy_sdf_ui_render. Share the distance and gradient selection rules. Derive cells only when evaluating a query. Preserve irregular inputs and the mixed 40-placement baseline. Keep the three-way fixture separate from the public authoring API. Follow the [representation](contracts/optimization.md#compact-domain-repetition) and [measurement](contracts/benchmarks.md#repetition-by-count-and-zoom) contracts. Verify against the starting revision with independent review before handoff.
