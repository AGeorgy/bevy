# Domain model and lifetime

[Specification](spec.md) · [Parameter domains](contracts/parameters.md) · [Composition](contracts/blending.md) · [View contract](contracts/interface.md)

| Entity or value | Identity, contents and relationships | Validity and lifetime |
|---|---|---|
| UI view | Main camera entity, target, physical viewport, backing scale, output format, SDF schedule and mode | One active mode per view. Rebind on target changes. Never key persistent resources by a temporary view index. |
| Layout node | Existing entity hierarchy, computed size, global affine, target camera, active clip chain, visibility and stack index | Belongs to the resolved target. No SDF visual required. Keep fixed roots and clip reset behavior. |
| Shape | One validated geometry value on a layout node, local placement, optional modifiers, fill and stroke | One leaf identity per entity, independent of geometry equality. Two identical operands can have different paints. Points and variable data belong to their leaf. |
| Grouping node | Ordinary children, optional explicit composition, fill override, group stroke, effects and opacity | No additional component for ordinary grouping. No cycles or simultaneous leaf and group role. A nested group contributes its result once. |
| Appearance | Paint enabled state, solid or gradient, stop order, interpolation, opacity, stroke width, alignment and scale policy | Disabled fill is distinct from absent override. Clear override restores provenance. Validate stops and all coupled parameters before replacement. |
| Influence | Visible extent plus AA, displacement, blend and effect reach, clipping and light dependencies | Track geometric and painted bounds separately. Unknown or unbounded influence stays eligible across the viewport. |
| Field sample | Signed or unsigned value, selected metric, valid gradient if unique, boundary provenance, paint contributions and empty state | A bound may inform rejection but must never masquerade as exact stroke distance. Ties in paint and missing gradient directions are independent. |
| Example state | Stable catalogue ID, example index, selection, edits, pan, zoom and current tool | Per interactive session. Stable selection survives scrolling. A benchmark owns a fresh state, never mutates the session. |
| Measurement | Fixture version, case, device, target dimensions, build and revision, variant, repeat, frame phases, counts, timing and outcome | Immutable report per attempt. Evidence outside the build tree. Failures remain in the record. |

## Ordered composition

A live operand may serve multiple groups without gaining additional layout parents. Each reference consumes the complete geometry at its actual hierarchy transform in the same camera. Source-only visibility clips stay with source paint. The receiving group’s active clips apply to the entire painted result. A cross-camera link is invalid. An operand edit invalidates every dependent expression, including old and new extents. A sibling’s movement does not move the cutter. Each use occupies its own position in the consuming hierarchy. The same ring can cut a rectangle in [ring, rectangle] and be the base in [star, ring]. Reject reference cycles before mutation.

Preserve authored composition order even if optimization sorts work. For subtraction [A,B,C] apply A then B to C. Resolve the last operand anew after every hierarchy edit, with no persistent roles. Ignore layout-only nodes as operands, preserve single-result wrappers, and retain every reference occurrence in order, even to the same source. Empty geometry still counts as an operand. Deleting a shared source removes its uses from every dependent hierarchy. Deleting one use leaves other uses intact. A nested result contributes once and its inputs are not independently painted unless explicitly requested. Preserve base paint coordinates. Else reduce left to right with explicit nesting first. Within ordinary layers retain the stock stack order. Treat a Boolean container as one item at its own stack position. A layout-only ancestor carries layout, not a second painted instance. An ordered subgroup used as a single Boolean operand needs an explicit geometry operation if it contains multiple independent shapes. Diagnose ambiguous operands rather than silently unioning them.

Evaluate each operand at the common sample in a consistent metric. Apply local modifiers in authored order. Carry geometric membership separately from paint and opacity. Hard union picks the smaller operand field, first on equality. Hard intersections retain the first fill. Differences retain the base fill. XOR preserves each surviving side. An empty operand is handled before smoothing. Preserve first-on-tie ownership even when regrouping associative geometry. Geometry and paint are separate from visibility. Clip the completed painted contribution without inventing contours. Apply group opacity once, inner first. See [the approved examples](spec.md#user-story-2---inspect-compound-contours-priority-p1).

## Transitions and invalidation

- **Authoring** — Candidate → validate entire value → accepted or rejected unchanged. Reject nonfinite or conflicting fields. Creation failure yields no invalid component. Valid zero and singleton states follow FR-003 and Edge Cases. A malformed external hierarchy or device limit produces an explicit diagnostic for the affected view. No hidden truncation.
- **View** — Absent → selected → ready, unsupported or pending. A misdirected visual is skipped and diagnosed individually. Corrected targeting restores the visual on the next extraction. Removing the SDF camera releases its private resources without changing ordinary cameras. Inactive, despawned or reused camera identities cannot inherit prior content.
- **Frame** — Resolve current layout → extract a consistent per-view snapshot → resolve ordered groups and paints → evaluate coverage and effects → composite. Use full reconstruction for correctness first. No reuse before O01.
- **Optimized state** — A geometry revision invalidates affected ancestor groups and their old and new footprints. A paint-only revision can preserve shape masks unless it changes opacity, reach, occlusion or visibility. Reparent, reorder, change a clip, remove a shape, move a light, or change a view and invalidate dependencies even if the leaf is unchanged. History is advisory. If validity is uncertain, recompute.
- **Measurements** — Ready → warm-up → sample → complete, timed out, failed or cancelled. Unavailable capability and incomparable output are recorded separately. A failed trial cannot become a zero-cost sample. Restore interactive state for all exits.

## Constrained field index

Canonical conceptual names for task references. Each row inherits the validity and lifecycle rules of the corresponding entity above. Bundled values include all subparameters in the linked domain contract. These names do not prescribe Rust layouts.

- **UI view** — `UiView.camera`, `UiView.target`, `UiView.viewport`, `UiView.scale`, `UiView.format`, `UiView.schedule`, `UiView.mode`. See [domain constraints](contracts/interface.md) and the lifecycle above.

- **Layout node** — `LayoutNode.parent`, `LayoutNode.children`, `LayoutNode.size`, `LayoutNode.transform`, `LayoutNode.camera`, `LayoutNode.clips`, `LayoutNode.visibility`, `LayoutNode.stack`. See [domain constraints](contracts/interface.md) and the lifecycle above.

- **Shape** — `Shape.identity`, `Shape.geometry`, `Shape.points`, `Shape.placement`, `Shape.modifiers`, `Shape.fill`, `Shape.stroke`. See [domain constraints](contracts/parameters.md) and the lifecycle above.

- **Grouping node** — `GroupingNode.children`, `GroupingNode.composition`, `GroupingNode.references`, `GroupingNode.override`, `GroupingNode.stroke`, `GroupingNode.effects`, `GroupingNode.opacity`. See [domain constraints](contracts/interface.md) and the lifecycle above.

- **Appearance** — `Appearance.enabled`, `Appearance.paint`, `Appearance.stops`, `Appearance.interpolation`, `Appearance.opacity`, `Appearance.width`, `Appearance.alignment`, `Appearance.scalePolicy`. See [domain constraints](contracts/parameters.md) and the lifecycle above.

- **Influence** — `Influence.geometryBounds`, `Influence.paintBounds`, `Influence.aa`, `Influence.displacement`, `Influence.blendReach`, `Influence.effectReach`, `Influence.clips`, `Influence.lights`. See [domain constraints](contracts/optimization.md) and the lifecycle above.

- **Field sample** — `FieldSample.distance`, `FieldSample.metric`, `FieldSample.gradient`, `FieldSample.provenance`, `FieldSample.paint`, `FieldSample.empty`. See [domain constraints](contracts/blending.md) and the lifecycle above.

- **Example state** — `ExampleState.catalogueId`, `ExampleState.index`, `ExampleState.selection`, `ExampleState.edits`, `ExampleState.pan`, `ExampleState.zoom`, `ExampleState.tool`. See [domain constraints](contracts/benchmarks.md) and the lifecycle above.

- **Measurement** — `Measurement.version`, `Measurement.case`, `Measurement.device`, `Measurement.dimensions`, `Measurement.build`, `Measurement.revision`, `Measurement.variant`, `Measurement.repeat`, `Measurement.phases`, `Measurement.counts`, `Measurement.timing`, `Measurement.outcome`. See [domain constraints](contracts/benchmarks.md) and the lifecycle above.

## Domain repetition

An SDF shape owns one repetition description. Explicit irregular placements and procedural domains are separate representations. A grid carries an origin, pitch, index domains and orientation rules. A radial pattern carries its pivot, angular start, count and reflection rule. A sparse replacement has a unique cell key and an absolute placement in pattern space. A second edit at that key replaces the first. Restore removes the replacement and exposes the regular cell. Revalidate the domain, invalidate affected bounds and refresh shader data after changes. A placement count can be finite or unbounded. It does not imply ownership of a transform slice.
