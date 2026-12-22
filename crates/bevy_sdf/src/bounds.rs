//! Local geometric bounds, independent of painted influence.
use bevy_math::{ops, Rect, Vec2};
/// Bounds of a cubic Bézier from its endpoints and coordinate extrema.
pub fn cubic_bounds(points: [[f32; 2]; 4]) -> Option<Rect> {
    if !points.iter().flatten().all(|v| v.is_finite()) {
        return None;
    }
    let [a, b, c, d] = points.map(Vec2::from);
    let mut bounds = Rect::from_corners(a, d);
    let mut include = |t: f32| {
        if t > 0. && t < 1. {
            let m = b.lerp(c, t);
            let p = a.lerp(b, t).lerp(m, t).lerp(m.lerp(c.lerp(d, t), t), t);
            bounds.min = bounds.min.min(p);
            bounds.max = bounds.max.max(p);
        }
    };
    for i in 0..2 {
        let u = b[i] - a[i];
        let v = c[i] - b[i];
        let w = d[i] - c[i];
        let k = u - 2. * v + w;
        let h = u - v;
        if k == 0. {
            if h != 0. {
                include(u / (2. * h));
            }
        } else {
            let disc = h * h - u * k;
            if disc >= 0. {
                let s = ops::sqrt(disc);
                include((h + s) / k);
                include((h - s) / k);
            }
        }
    }
    Some(bounds)
}
/// Tight local bounds of a quadratic trace.
pub fn quadratic_bounds(points: [[f32; 2]; 3]) -> Option<Rect> {
    let [a, b, c] = points.map(Vec2::from);
    cubic_bounds([
        a.into(),
        a.lerp(b, 2. / 3.).into(),
        c.lerp(b, 2. / 3.).into(),
        c.into(),
    ])
}
