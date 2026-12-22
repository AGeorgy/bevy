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

impl crate::Shape {
    /// Tight target-frame bounds. None denotes an unbounded, empty or unsupported contour.
    pub fn geometric_bounds(&self, t: bevy_math::Affine2) -> Option<Rect> {
        let mut min = Vec2::splat(f32::INFINITY);
        let mut max = -min;
        for trace in self.traces(t)? {
            if matches!(trace, crate::Trace::Polynomial(_, None)) {
                return None;
            }
            trace.candidates(None, |p| {
                min = min.min(p);
                max = max.max(p);
            });
        }
        (min.is_finite() && max.is_finite()).then_some(Rect { min, max })
    }
}
impl crate::Shape {
    /// Conservative influence after domain or distance edits.
    pub fn modified_bounds(
        &self,
        t: bevy_math::Affine2,
        edits: &[crate::modifiers::Modifier],
    ) -> Option<Rect> {
        use crate::modifiers::Operation::*;
        let mut r = self.geometric_bounds(t)?;
        let m = t.matrix2;
        let scale = Vec2::new(m.row(0).length(), m.row(1).length());
        for edit in edits {
            let (op, v) = edit.parameters();
            let extra = match op {
                Offset => scale * v.x.max(0.),
                Shell => scale * v.x,
                Wave => m.y_axis.abs() * v.x.abs(),
                Grid | MirroredGrid | Bands | Row => return None,
                _ => {
                    // Rigid rotations, folding and position-dependent rotation
                    // preserve the distance to the local pivot.
                    let local = t.inverse();
                    let radius = [
                        r.min,
                        r.max,
                        Vec2::new(r.min.x, r.max.y),
                        Vec2::new(r.max.x, r.min.y),
                    ]
                    .into_iter()
                    .map(|p| local.transform_point2(p).length())
                    .fold(0., f32::max);
                    r = Rect {
                        min: t.translation - scale * radius,
                        max: t.translation + scale * radius,
                    };
                    continue;
                }
            };
            r.min -= extra;
            r.max += extra;
        }
        Some(r)
    }
}
