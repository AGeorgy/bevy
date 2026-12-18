# Data model — Radial focus

## Authored gradient

`RadialGradient.focal_offset` is a `UiPosition` displacement from the current gradient center. Its default and reset value is `UiPosition::CENTER`. See the [public contract](contracts/radial-gradient.md) for sizing and migration.

Each `Gradient::Radial` in a background or border owns its existing `position`, `shape`, `stops` and `color_space` plus the [focal offset](contracts/radial-gradient.md). No new component, resource, identity or persistent cache. Changing a focus affects that layer alone. Preserve the existing empty and single-color paths.

## Resolved geometry

`ResolvedGradient::Radial.center` and `ResolvedGradient::Radial.size` are C and R below. The effective focus F is derived from these values and the authored offset.

All positions below are node-local physical coordinates relative to the node center. Resolve the offset Δ using the same scale, full node size, target size, em and rem as the gradient center. A 25% horizontal component with the center anchor uses one quarter of the node width. Clipping never changes this basis. Let C be the resolved gradient center and R = (rx, ry) its existing positive radii computed from C. Resolve stop lengths against rx, independently of focus. The requested point is P = C + Δ. Keep only the resolved rendering payload alongside C and R. Zero displacement places F at C.

| State | Condition | Result |
|---|---|---|
| Centered | Δ = 0, including default and reset | Original distance at C. Retain the authored value for future layout changes. |
| Interior | q = Δ / R has length below 1 and is nonzero | Effective focus F = P |
| Constrained | Length of q is at least 1 | Place F just inside the rim as below |
| Degenerate | No positive finite radii, invalid focal input or collapsed ray | Use the centered fallback with f = 0 and a = 1 |

Division by R is componentwise. Check radii before division. Extraction retains the authored gradient and render target. During preparation, use the current node size, font metrics and transform from `ExtractedUiLayout` with the target scale and viewport. Resolve the focal offset from the full node size before clipping, including when only the layout changes. Never write a constrained point into the authored offset. Resolve the latest layout, offset and stops before the first visible frame after full clipping. The clip intersects the transformed border or background without altering local gradient coordinates. Preserve the same border coverage as the centered gradient under identical clipping. Color and opacity use the same distance, even for translucent stops.

To classify contact, set r = rx × ry and let M and m be the larger and smaller absolute components of (Δx × ry, Δy × rx). The sign of (r − M)(r + M) − m² distinguishes interior, contact and exterior. Factoring avoids rounding r² and the sum of two squares independently. Compute the rounding error of m² with a fused multiply-add. Subtract the rounded square in a second fused multiply-add, then subtract its error. This preserves the sign at rounded ties and improves precision near the rim. Use the same clearance for the rounded focus and the shader coefficient. There is no tolerance band around the rim.

For a constrained request let U = q / length(q). The local ray to the rim is V = R × U (componentwise). Measure L as the length of V transformed to physical display space without translation. For positive L set F = C + V × (1 − min(0.5 / L, 0.5)). This gives a half-pixel inset or half the available distance for tiny shapes. Skip this rule entirely for strictly interior points. Compute the explicit focal geometry with widened intermediates before rounding to the vertex payload. Reject nonfinite derived inputs before upload. After rounding F to the vertex precision, check whether rounding reached the rim. If so, step each changed component one representable value toward C. Derive f and the coefficient from this same representable F in double precision before narrowing them. This avoids disagreement between the absolute position and relative offset at large centers (see the 1000-unit center case). Use the centered payload if F collapses onto C or the coefficient is nonpositive.

## Regular vertex contract

The slot names below correspond to `UiGradientVertex.focal_offset` (formerly UV), `UiGradientVertex.g_start` and `UiGradientVertex.g_dir`. The renderer packs `RadialPayload.aspect_ratio` and `RadialPayload.focal_coefficient` into `g_dir` only when preparing vertex data. The vertex offset is normalized for shading. The authored offset keeps its original units.

| Existing slot | Centered radial | Independent radial |
|---|---|---|
| UV, input 1 → output 0 | Zero | Flat f = (F − C) / R |
| g_start | C | F |
| g_dir.x | Existing ratio rx / ry with existing zero-height guard | rx / ry |
| g_dir.y | a = 1 | Positive a = 1 − dot(f,f) |

The former UV field carries the same flat focal payload at every vertex of every stop segment. Keep the point for border and background coverage. Linear and conic use zero focal offset and unchanged start/direction semantics. Use a nonzero normalized offset to identify displaced gradients for exact-stop blending. Check 148 bytes per regular vertex and 15 attributes.

## Radial clipping

Resolve the focal geometry before the existing polygon clipper runs. Interpolate the local point at intersections as Bevy already does. Every vertex of a stop interval receives the same flat focal payload. No clipping data is added to the shader or render pass. Preserve the original linear fill for single-stop gradients.

## Distance contract

At a sample X let D = (X − F) × (1, rx / ry). In these scaled coordinates the end ellipse is a circle of radius rx. A rim point along the ray satisfies `|f + D / s| = 1` where s is the desired stop distance. Thus `a s² − 2 b s − c = 0` with b = dot(D,f) and c = dot(D,D).

- Set k = sqrt(b² + a c). For a centered or fallback gradient, f = 0, b = 0 and a = 1, so the same equation yields sqrt(c). At F the distance is zero.
- For b ≥ 0 return (k + b) / a. For b < 0 return c / (k − b). Use conditional control flow to avoid evaluating an invalid denominator.
- At the rim s = rx. Halfway to it s = rx / 2. Continue beyond the rim. Preserve stop interpolation, hints, transparency, clipping and fill rules.

Validate the narrowed payload near contact and on very eccentric ellipses against the independent geometric samples in [research](research.md). Keep any loss beyond the [specified tolerance](spec.md#measurable-outcomes) open.
