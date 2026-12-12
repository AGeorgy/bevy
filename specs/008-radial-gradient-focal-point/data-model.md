# Data model — Radial focus

## Authored gradient

`RadialGradient.focal_offset` is a `UiPosition` displacement from the current gradient center. Its default and reset value is `UiPosition::CENTER`. See the [public contract](contracts/radial-gradient.md) for sizing and migration.

Each `Gradient::Radial` in a background or border owns its existing `position`, `shape`, `stops` and `color_space` plus the [focal offset](contracts/radial-gradient.md). No new component, resource, identity or persistent cache. Changing a focus affects that layer alone. Preserve the existing empty and single-color paths.

## Resolved geometry

`ResolvedGradient::Radial.center` and `ResolvedGradient::Radial.size` are C and R below. The effective focus F is derived from these values and the authored offset.

All positions below are node-local physical coordinates relative to the node center. Resolve the offset Δ using the same scale, full node size, target size, em and rem as the gradient center. A 25% horizontal component with the center anchor uses one quarter of the node width. Clipping never changes this basis. Let C be the resolved gradient center and R = (rx, ry) its existing positive radii computed from C. Resolve stop lengths against rx, independently of focus. The requested point is P = C + Δ. Keep only the resolved rendering payload alongside C and R. Zero displacement selects the original centered path.

| State | Condition | Result |
|---|---|---|
| Centered | Δ = 0, including default and reset | Original distance at C. Retain the authored value for future layout changes. |
| Interior | q = Δ / R has length below 1 and is nonzero | Effective focus F = P |
| Constrained | Length of q is at least 1 | Place F just inside the rim as below |
| Degenerate | No positive finite radii, invalid focal input or collapsed ray | Bypass focal math and preserve original centered behavior |

Division by R is componentwise. Check radii before division. Re-evaluate on every relevant extraction change, including transform, target scale, layout and focus edits. Never write a constrained point into the authored offset. Resolve the latest layout, offset and stops before the first visible frame after full clipping. The clip intersects the transformed border or background without altering local gradient coordinates. Preserve the rounded border opening. Color and opacity use the same distance, even for translucent stops.

To classify contact, set r = rx × ry and let M and m be the larger and smaller absolute components of (Δx × ry, Δy × rx). The sign of (r − M)(r + M) − m² distinguishes interior, contact and exterior. Factoring avoids rounding r² and the sum of two squares independently. When the two products round to the same f64, subtract their fused multiply-add residuals to recover the sign. Use the same clearance for the rounded focus and the shader coefficient. There is no tolerance band around the rim.

For a constrained request let U = q / length(q). The local ray to the rim is V = R × U (componentwise). Measure L as the length of V transformed to physical display space without translation. For positive L set F = C + V × (1 − min(0.5 / L, 0.5)). This gives a half-pixel inset or half the available distance for tiny shapes. Skip this rule entirely for strictly interior points. Compute the explicit focal geometry with widened intermediates before rounding to the vertex payload. Reject nonfinite derived inputs before upload. After rounding F to the vertex precision, check whether rounding reached the rim. If so, step each changed component one representable value toward C. Derive f and the coefficient from this same representable F in double precision before narrowing them. This avoids disagreement between the absolute position and relative offset at large centers (see the 1000-unit center case). Fall back to the original centered path if F collapses onto C or the coefficient is nonpositive.

## Regular vertex contract

The slot names below correspond to `UiGradientVertex.focal_offset` (formerly UV), `UiGradientVertex.g_start` and `UiGradientVertex.g_dir`. The vertex offset is normalized for shading. The authored offset keeps its original units.

| Existing slot | Centered radial | Independent radial |
|---|---|---|
| UV, input 1 → output 0 | Zero | Flat f = (F − C) / R |
| g_start | C | F |
| g_dir.x | Existing ratio rx / ry with existing zero-height guard | rx / ry |
| g_dir.y | Zero sentinel | Positive a = 1 − dot(f,f) |

Rename the unused UV field consistently in Rust and WESL. Emit the focal payload identically for every original corner and stop segment. Interpolate the local point across the original triangles. Keep the point for border and background coverage. Linear and conic use zero focal offset and unchanged start/direction semantics. Interpret the sentinel only inside the radial branch. Check 148 bytes per regular vertex and 15 attributes.

## Radial clipping

Compose each ancestor’s world-to-clip map with the node transform. Each row maps a local sample to one coordinate in the ancestor. The row’s absolute coefficients dotted with the node half-size give the maximum displacement on that axis. Discard fully excluded nodes and omit edges that contain the entire quad. Reject empty and collinear intersections before rounding scissor bounds. Each remaining inward-facing edge accepts a local point P when `dot(normal, P) + bias > 0`. At equality use a half-open convention in screen space. A plane with inward normal pointing down, or right when horizontal, owns the boundary. Opposite planes cannot both accept that sample, including after reflection.

Each RGBA32Float texel holds the normal, bias and two flags (bit 0 ends a list, bit 1 excludes equality). The frame shares a growable texture across draws. A flat, one-based list index travels through the spare z component of the existing position attribute. Zero bypasses edge reads. The vertex shader still projects with z = 0. Read successive texels until the first exclusion or the list terminator. This allows nested rectangles to contribute more than four edges without increasing the vertex stride. The frame can hold at most the smaller of the squared device dimension limit and 2²⁴ entries. This keeps every one-based f32 address exact. Bound both texture dimensions after rounding up. A list that cannot fit is rolled back in full. Earlier draws keep their addresses. The affected draw uses polygon clipping and the renderer warns once. This preserves the clip at the cost of possible interpolation differences near rounded edges during overflow. The next frame starts empty.

## Distance contract

At a sample X let D = (X − F) × (1, rx / ry). In these scaled coordinates the end ellipse is a circle of radius rx. A rim point along the ray satisfies `|f + D / s| = 1` where s is the desired stop distance. Thus `a s² − 2 b s − c = 0` with b = dot(D,f) and c = dot(D,D).

- Centered or degenerate case — return sqrt(c), the Euclidean length of the scaled displacement, before evaluating the focal terms.
- At F return zero. Otherwise set k = sqrt(b² + a c).
- For b ≥ 0 return (k + b) / a. For b < 0 return c / (k − b). Use conditional control flow to avoid evaluating an invalid denominator.
- At the rim s = rx. Halfway to it s = rx / 2. Continue beyond the rim. Preserve stop interpolation, hints, transparency, clipping and fill rules.

Validate the narrowed payload near contact and on very eccentric ellipses against the independent geometric samples in [research](research.md). Keep any loss beyond the [specified tolerance](spec.md#measurable-outcomes) open.
