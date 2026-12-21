# CHK010 · Independent blend references

[FR-003, FR-009, FR-013](../spec.md#functional-requirements) · [Quílez, Smooth Minimum, especially Mix factor and Gradients](https://iquilezles.org/articles/smin/) · [Premultiplied alpha](https://iquilezles.org/articles/premultipliedalpha/) · [Gamma](https://iquilezles.org/articles/gamma/)

## Normalization and derivation

Let a,b be signed distances in the same units, m their minimum, d their absolute difference and k a positive length. For the first eight profiles the union is m − L(d,k). At equality L(0,k) = k. Normalize the geometric lowering by its peak to obtain a dimensionless measure of overlap. Assign the farther operand weight **p = L/(2k)**, and the nearer one 1 − p. Thus ties mix equally, exchanging inputs exchanges weights and a vanishing correction restores hard ownership. This reproduces the article’s quadratic and cubic examples. Applying the same normalization to the other six is a **project proposal**, not a unique consequence of the geometry.

For compact profiles let h = max(0, 1 − d/w). Let c = 1 − √(1/2), r = √(1/2), t = d/k. The table gives independent check values for a = 0, b = 1, k = 1. The last column is b’s paint weight. The shape and paint results are distinct.

| Profile | Support w | Lowering L | Union | p |
|---|---|---|---:|---:|
| Quadratic | 4k | k h² | −0.562500 | 0.281250 |
| Cubic | 6k | k h³ | −0.578704 | 0.289352 |
| Quartic | 16k/3 | k h³(4−h)/3 | −0.569901 | 0.284950 |
| Exponential | infinite | k log₂(1 + 2^(−t)) | −0.584963 | 0.292481 |
| Root | infinite | 2k²/(√(d²+4k²)+d) | −0.618034 | 0.309017 |
| Sigmoid | infinite | d/(exp(t)−1), limit k at zero | −0.581977 | 0.290988 |
| Circular | k/c | w(1+h−√(1+2h−h²))/2 | −0.552344 | 0.276172 |
| Circular approximation | k/c | w h²(13/4−4r+(3/4−r)h(h−4)) | −0.549175 | 0.274587 |
| Circular geometric | two-input rule below | use direct union | −0.767327 | 0.414214 |

At k = 0 use hard operations and authored ties, without division. A negative k is invalid. If the interface exposes cutoff width w, convert it once using the table. At k=2 the quadratic and cubic cutoffs are 8 and 12. The sigmoid uses natural exponent after converting the article’s base-two scale. Evaluate small t via expm1 or its analytic limit, large t via exp(−t). Rationalize the circular expression near h=0 as w h²/(1+h+√(1+2h−h²)). Infinite tails have no exact cutoff. Never prune them using polynomial bounds.

## Circular geometric

Use R = k/c, x = max(R−a,0), y = max(R−b,0). The article’s union is max(R,m) − √(x²+y²). The diagonal zero crossing is at a=b=k. At a=b=0 the result is −√2 k, so a constant peak lowering of k would give invalid weights. Instead, normalize the two positive corner contributions. The **approved PLAN-03** weight for b is y/(x+y) when x+y is positive. These proportions follow from the two partial derivatives in the active corner divided by their sum. When both vanish, take the smaller distance, splitting positive-width ties equally. At (R,R) the direction is ambiguous. Do not treat this field as a conservative distance bound without proof.

## Composition and validation

- At a differentiable sample with a < b, the spatial gradient of m − L is (1 + ∂L/∂d)∇a − (∂L/∂d)∇b. Swap for b < a. For quadratic at d=w/2 the losing derivative weight is 1/4 while paint gets 1/8. Keep singular directions explicitly undefined. Use independent high-precision differences away from ties and compare the two components and magnitude.
- For each union use a linear-light premultiplied weighted sum of the two resolved paints, including alpha. With red and a disabled fill at a tie the result is (0.5,0,0,0.5) premultiplied. An opaque black/white tie encodes to about 188/255 sRGB. Evaluate explicit gradient styles first. A shared override wins. With mixing disabled select nearest paint with first-on-tie. Do not force infinite-support profiles to have an exactly pure region at finite d.
- Intersection is −U(−a,−b) and keeps the first fill. Cutter-first subtraction D(a,b) is −U(a,−b) and keeps b. For current children [A,B,C] use D(B,D(A,C)). Smooth XOR takes U(D(b,a),D(a,b)) with each difference retaining its base fill. Empty-set identities precede smoothing. Preserve nested order, stroke the resulting boundary only, apply compound effects once, then clip and apply group opacity.
- Reference authoring uses scalar f64 or higher precision separate from production evaluation, independently calculated values in the table, swapped operands, equal and separated samples, width approaching zero, both sides of finite support, remote tails and the geometric corner singularity. Capture independently generated images and review each profile before accepting it. Apply SC-002 and CHK016 at matched units. These calculations are reference anchors, not measured GPU results.
