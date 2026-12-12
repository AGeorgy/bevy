# Public contract — Bevy UI radial gradient

## Authoring

`bevy_ui::RadialGradient` gains `pub focal_offset: UiPosition`. The three-argument `RadialGradient::new(position, shape, stops)` and `Default` both use `UiPosition::default()` (zero offset). Preserve existing color-space and stop behavior.

```rust
use bevy::prelude::*;

let mut light = RadialGradient {
    position: UiPosition::CENTER.at_px(30.0, 0.0),
    shape: RadialGradientShape::Circle(Val::Px(60.0)),
    stops: vec![Color::WHITE.into(), Color::BLACK.into()],
    ..default()
};
// Initially centered on the gradient, 30 logical pixels right of the node center.
light.focal_offset = UiPosition::CENTER.at_px(-20.0, -10.0);
// The requested point is now (+10, -10) from the node center.
light.focal_offset = default();
```

The origin is the current gradient center. Keep the existing sizing rules of `UiPosition`. For a 200 × 120 element at 1× scale, `CENTER.at_percent(25., 0.)` requests (+50, 0), `RIGHT.at_px(10., 0.)` requests (+90, 0) and `TOP_LEFT` requests (−100, −60) **from the gradient center**, before containment. Positive offsets from right and bottom anchors point inward. Use CENTER for signed displacement along the local axes.

## Observable guarantees

- Circles, ellipses and all four existing automatic shape rules preserve their outer contour. Backgrounds and borders share focal behavior.
- The focal point starts the color progression. Each stop keeps its existing resolved fraction along each ray. Stops beyond the rim retain their existing meaning.
- At or beyond the rim, the displayed focus stays inside along the same direction. Growth restores valid requested positions without an author update. A collapsed shape renders as before. No exterior cone, new transparency rule or inner radius.
- Omission, reset and explicit zero all follow the gradient center. A fixed pixel offset travels with that center. Reevaluate responsive values on resize even if they previously resolved to zero.
- Color and opacity follow the same stop progression. Ancestor clips only restrict visibility. A hidden focus stays in place and the first visible frame uses the latest authored values. See [FR-006 and SC-005](../spec.md#functional-requirements).

## Migration and compatibility

Each non-final radial stop interval excludes its end. Compare the sample distance directly with the end distance before interpolation, even when the interpolation factor rounds to one. This corrects double blending at translucent stops for both centered and displaced gradients. A 50% opaque stop over transparent black gives alpha 128 ± 1 instead of about 191. Keep the existing SC-003 example comparisons and tolerances unchanged.

Keep reflection and feature-gated serialization. Default missing named fields to `UiPosition::default()` via `#[reflect(default)]` and feature-gated `serde(default)`. Test old named RON, zero and nonzero offset round trips, and constructing from a reflected value missing the field. Unversioned positional binary data may require migration. No promise of compatibility with older readers of new data.

Document the Rust source break in `_release-content/migration-guides/radial_gradient_focal_point.md` following the repository template. Exhaustive literals add `focal_offset: default()` or use `..default()` where appropriate. Exhaustive patterns include the field or `..`. Existing constructors and literals using struct update syntax require no edits. Document the field and default on the public type.
