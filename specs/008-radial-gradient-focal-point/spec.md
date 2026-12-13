# Feature Specification: Independent focal points for Bevy UI radial gradients

**Feature Branch**: `feature/radial-gradient-focal-point` based on `speckit`.

**Created**: 2026-12-12

**Status**: Implemented. See [current verification](tasks.md#focal-point-only-scope) for the completed checks and their scope.

**Input**: [Assessment decision, Option B](../../.specify/assessments/radial-gradient-focal-point/decision.md)

## Scope

Add a performant, independent focal point to existing radial gradients. Reuse Bevy’s clipping, border smoothing and stop interpolation. Only regressions introduced by focal support belong here. Compare existing behavior against the same artwork rendered by pre-feature Bevy. Fixes for inherited rendering defects are separate work.

## Clarifications

### Session 2026-12-12

- Q: Where does a radial gradient start by default? → A: The focal point follows the gradient’s own center with zero offset by default.
- Q: What is the origin of a focal offset? → A: Measure it from the gradient’s own center. A fixed offset follows that center when it moves.
- Q: What stays visible when a parent clips the gradient? → A: Crop the current artwork, preserving full-shape placement even when the focus is hidden.
- Q: What variation is acceptable for unchanged artwork? → A: Allow up to one step per channel on a 0–255 scale with no visible change, gaps or leakage.
- Q: Which clipping changes belong here? → A: Prevent new regressions from focal support. Leave existing clipping and antialiasing behavior intact.
- Q: How is uncertain lighting direction judged? → A: Keep it open for independent reassessment. Incorrect directions fail.
- Q: Does the fade move with the focus? → A: Color and opacity move together within fixed geometric boundaries.
- Q: What size determines a percentage offset? → A: Use the full UI element’s width horizontally and height vertically, even when clipped.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Light a round button from one side (Priority: P1)

A UI author wants a highlight toward the upper left of a round button while the outer color transition stays aligned with its rim.

**Why this priority** — Moving the entire gradient shifts the rim. Independent placement solves that visible mismatch.

**Independent Test** — Use one circular gradient with a 60-pixel radius, a bright start, a distinct midpoint and a dark end. Move the focus 20 pixels left and 10 pixels up from the center.

**Acceptance Scenarios**

1. **Given** the reference button, **When** only the focus moves, **Then** the brightest point follows it and the outer circle keeps its center and diameter.
2. **Given** an offset focus, **When** the author inspects the transition toward the nearest and farthest edges, **Then** the midpoint falls halfway along each path and the dark end reaches both edges.
3. **Given** a translucent variant with a half-opacity midpoint over a contrasting layer, **When** the focus moves, **Then** the midpoint color and half-opacity occur together halfway to the rim on each ray. The underlying layer may show through differently while the shape and clip stay fixed.

---

### User Story 2 - Shade an oval without distorting its outline (Priority: P1)

A UI author wants the same control on a wide oval, including when its center sits away from the middle of the UI element.

**Why this priority** — The selected scope includes ellipses, where a horizontal shift and a vertical shift have different limits.

**Independent Test** — Use a 160 by 80 pixel ellipse with the same colors. Place the focus 30 pixels right and 10 pixels above the ellipse center.

**Acceptance Scenarios**

1. **Given** the oval, **When** the focus moves to the target, **Then** its highlight reaches that point while the four outer extrema stay fixed and the midpoint is halfway from the focus to each extremum.
2. **Given** a border showing only part of that gradient, **When** the focus moves, **Then** the visible band follows the same focal progression as the corresponding background gradient, with unchanged border coverage.
3. **Given** a focus one pixel inside the short axis endpoint, **When** the oval is displayed over a contrasting background, **Then** the short transition stays on that side and no gaps appear in an opaque gradient.
4. **Given** a rotated rounded border with opaque stops and a hidden focus, **When** the focus moves, **Then** visible colors change while pixel coverage stays the same as the centered border under the same clip.
5. **Given** a fully clipped gradient, **When** the offset changes and the parent reveals it, **Then** the first visible frame uses the updated offset.

---

### User Story 3 - Preserve existing artwork (Priority: P1)

An author can keep existing gradients or return a highlight to its original position without changing the artwork.

**Why this priority** — Compatibility applies even when the gradient itself is displaced.

**Independent Test** — Compare the existing centered and stacked gradient examples with their original appearance at identical sizes and display settings.

**Acceptance Scenarios**

1. **Given** either example without a separate focus, **When** displayed unchanged, **Then** the colors, shape, opacity and layer boundaries look identical to the original.
2. **Given** a gradient positioned away from the node center, **When** its focus is set to the gradient center or cleared, **Then** both results match its original appearance.
3. **Given** a new circle or ellipse with no separate focal point, **When** the author moves the gradient center 20 pixels to the right and then resizes the UI element, **Then** the focal point follows the gradient center at each step. Resetting the offset to zero restores this same behavior.
4. **Given** a circle of radius 60 with a focal offset of 20 pixels left and 10 pixels up, **When** its center moves 20 pixels right without resizing, **Then** the highlight also moves 20 pixels right and remains 20 pixels left and 10 pixels above the new center.
5. **Given** a 200 by 120 pixel element, a gradient of radius 60 and a horizontal offset of 25%, **When** the element width shrinks to 160 pixels, **Then** the requested offset changes from 50 to 40 pixels right of the gradient center. Clipping alone leaves it unchanged.

---

### User Story 4 - Keep the light on the same side during resizing (Priority: P1)

An author wants a highlight to stay on the same side of a shrinking button and recover its intended position when the button grows again.

**Why this priority** — A jump to the center would change the apparent lighting direction.

**Independent Test** — On both a circle and a wide ellipse sized to the UI element, request a focus 24 pixels right and 18 pixels above the center. Shrink each shape until the rim meets the focus, shrink further, then restore its original size.

**Acceptance Scenarios**

1. **Given** either shape over a contrasting layer, **When** its rim reaches or passes the requested focus, **Then** the highlight stays just inside the rim in the original direction, with no gaps in the opaque fill.
2. **Given** a constrained highlight, **When** the shape grows enough to contain the requested point again, **Then** the original position returns automatically, including after repeated resize cycles.
3. **Given** a shape that collapses to zero width or height, **When** displayed, **Then** it matches the same collapsed gradient without an independent focus and recovers the requested focus once it fits again.

### Edge Cases

- A point inside an ellipse’s bounding rectangle can lie outside the ellipse. The actual outline determines whether the focus is interior.
- If the shape has zero width or height, it has no interior. Preserve the existing appearance for that shape without a separate focus.
- A focus exactly on the rim follows the same rule as one beyond it. Any strictly interior request retains its position, even within one pixel of the rim.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001** UI authors MUST be able to specify a focal offset from the gradient center to place a focal point strictly inside a single circular or elliptical radial gradient on a background or border, including shapes sized relative to the UI element. Percentage offsets MUST use the full, unclipped element width for horizontal displacement and height for vertical displacement.
- **FR-002** Moving only the focus MUST preserve the outer shape’s center, width and height, the geometric boundaries of the background or border, the clip and the position of other layers. The amount of an underlying layer visible through translucent stops may change within those boundaries.
- **FR-003** Along each straight path from the focus to the rim, the color progression MUST start at the focus and reach the original rim color at the rim. Color and opacity MUST move together. Each intermediate stop retains its fraction of that path and its authored color and opacity, with existing blending rules.
- **FR-004** By default, the focal point MUST coincide with the gradient’s own center and follow it through repositioning and resizing. An omitted, explicitly zero or reset offset MUST give the same centered result through later movement and resizing. Moving the center alone MUST preserve the requested displacement, subject to FR-005.
- **FR-005** When the requested offset places the focus on or beyond the rim, the displayed focus MUST remain just inside the current outline on the ray from the gradient center toward the requested point. The authored offset MUST remain unchanged and take effect whenever it is strictly inside again. A shape with no interior MUST match its appearance without a separate focus.
- **FR-006** Resolve center, radii, focus and stop positions on the full element before applying existing ancestor clips. Moving the focus MUST preserve clipping geometry and the first visible frame MUST use current focal data. Preserve pre-feature behavior for the same centered artwork, including transformed borders.

### Key Entities

- **Outer contour** — The gradient’s ending circle or ellipse, independent of how much of it the UI element displays.
- **Focal offset** — The requested displacement from the full gradient’s center. Positive horizontal and vertical displacements point right and down in local space.
- **Focal point** — The position where the gradient’s color progression begins.
- **Color stop** — A color at a particular position in that progression.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001** In both reference shapes the highlight reaches its requested location within one displayed pixel per axis. The outer center, width and height remain unchanged, allowing one pixel of measurement uncertainty per value.
- **SC-002** For each reference shape, the halfway color stop lies within one pixel of the halfway point from the focus to each of the four outer extrema. For the complete, unmarked reference images in Stories 1 and 2, a reviewer must identify upper-left lighting on the circle and upper-right lighting on the ellipse. Both answers must be correct. An incorrect direction fails. An uncertain judgment remains open until an independent reviewer reassesses it under the same rule. Position measurements alone cannot settle uncertainty.
- **SC-003** Both existing examples MUST show no visible change against their original images at the same frame, size, scale, color space, background and device settings. At every corresponding pixel the absolute difference in each red, green, blue and opacity channel MUST be at most 1 on a 0–255 scale. A visible change fails even within that limit. Compare opacity before compositing onto an opaque background. The same channel limit applies to unchanged artwork under identical clips in FR-006. For both reference shapes, the default highlight stays within one displayed pixel per axis of the gradient center before and after repositioning and resizing. For Story 3’s displaced and percentage cases the highlight stays within one displayed pixel per axis of the center plus the resolved offset at each size. Border and near-rim cases obey SC-005.
- **SC-004** For both shapes at contact and after further shrinking, the displayed focus stays strictly inside and within one displayed pixel of the rim along the requested direction. Neither opaque fill develops gaps. After each of two shrink-and-grow cycles, the highlight returns to its requested position within one pixel without author intervention.
- **SC-005** At 1× and 2×, compare centered and displaced opaque borders under identical transforms and clips. Require unchanged pixel coverage and a visible color change when the focus moves. After editing a hidden offset, compare the first revealed frame to the same artwork at the same crop under SC-003. Compare a centered control to pre-feature Bevy if a clipping artifact is suspected. Inherited differences between clipped and unclipped edge pixels are outside this feature.

## Assumptions

- The circle and ellipse are the visual references. The one-pixel tolerance covers measurement of displayed images. Review depends on comparable before-and-after views at the same scale.
- The examples use opaque stops at the start, halfway point and rim with distinct colors. Other stop arrangements need not have a unique brightest point.
- Independent anchoring of the focus to the UI element, changes to whole-gradient positioning, deliberate rim or exterior effects, independently sized inner circles and full SVG compatibility are outside Option B. Broader demand and workaround costs remain unknown.

## Verification policy

This specification explicitly requests test-driven development (TDD) for each behavior change. For each story, identify an observable acceptance case. Plan a failing automated test before the corresponding implementation and rerun it afterward. For behavior that cannot be automated, agree on a reproducible check and document the exception in the plan.
