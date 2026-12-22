//! Scalar fields for geometry inspection.
use crate::{Path, PathKind, RoundedBox, Sweep};
use bevy_math::{ops, Vec2};
use core::f32::consts::TAU;

pub(crate) fn segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    if ab == Vec2::ZERO {
        return p.distance(a);
    }
    let along = (p - a).dot(ab);
    if along <= 0. {
        return p.distance(a);
    }
    if along >= ab.length_squared() {
        return p.distance(b);
    }
    // Keep an exactly collinear sample on the edge. Reconstructing the
    // projected point with a rounded fraction can leave a residual.
    (p - a).perp_dot(ab).abs() / ab.length()
}

pub(crate) fn ellipse(p: Vec2, axes: Vec2) -> f32 {
    let (p, r) = if axes.x >= axes.y {
        (p.abs(), axes)
    } else {
        (Vec2::new(p.y, p.x).abs(), Vec2::new(axes.y, axes.x))
    };
    let gap = (r.x - r.y) * (r.x + r.y);
    if gap == 0. {
        return p.length() - r.x;
    }
    let n = p * r;
    let unit = if p.y == 0. {
        let c = (n.x / gap).min(1.);
        Vec2::new(c, ops::sqrt(1. - c * c))
    } else {
        let mut lo = n.y;
        let mut hi = n.length();
        for _ in 0..40 {
            let t = (lo + hi) * 0.5;
            if (n / Vec2::new(t + gap, t)).length_squared() > 1. {
                lo = t;
            } else {
                hi = t;
            }
        }
        n / Vec2::new(hi + gap, hi)
    };
    let d = p.distance(r * unit);
    if (p / r).length_squared() < 1. {
        -d
    } else {
        d
    }
}

pub(crate) fn rounded(p: Vec2, r: RoundedBox) -> f32 {
    let half = r.size() * 0.5;
    let q = p.abs() - half;
    let mut d = q.max(Vec2::ZERO).length() + q.max_element().min(0.);
    // Intersect four independently rounded corner constraints. A large
    // radius can reach across the center, so the point's quadrant is insufficient.
    for (sign, radius) in [
        Vec2::NEG_ONE,
        Vec2::new(1., -1.),
        Vec2::ONE,
        Vec2::new(-1., 1.),
    ]
    .into_iter()
    .zip(r.radii())
    {
        d = d.max(r.profile().corner(sign * p - half, radius));
    }
    d
}

pub(crate) fn polygon(p: Vec2, points: &[Vec2]) -> Option<f32> {
    let mut a = *points.last()?;
    let mut inside = false;
    let mut d = f32::INFINITY;
    for &b in points {
        if a != b {
            d = d.min(segment(p, a, b));
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
                inside = !inside;
            }
        }
        a = b;
    }
    Some(if inside { -d } else { d })
}

pub(crate) fn sweep(p: Vec2, s: Sweep) -> Option<f32> {
    if s.width() == 0. || (!s.round() && s.angle() == 0.) {
        return None;
    }
    let a = Vec2::from_angle(s.start());
    let b = Vec2::from_angle(s.start() + s.angle());
    let r = s.radius();
    let inner = r - s.width();
    let in_angle = ops::rem_euclid(ops::atan2(p.y, p.x) - s.start(), TAU) <= s.angle();
    let radial = p.length();
    if s.round() {
        let d = if in_angle {
            (radial - r).abs()
        } else {
            p.distance(r * a).min(p.distance(r * b))
        };
        return Some(d - 0.5 * s.width());
    }
    let mut d = if inner == 0. {
        radial - r
    } else {
        (radial - r).max(inner - radial)
    };
    if s.angle() < TAU {
        let ends = segment(p, a * inner, a * r).min(segment(p, b * inner, b * r));
        if !in_angle {
            d = ends;
        } else if d < 0. {
            d = d.max(-ends);
        }
    }
    Some(d)
}

pub(crate) fn path(p: Vec2, path: Path) -> Option<f32> {
    let [a, b] = path.endpoints();
    let d = match path.kind() {
        PathKind::Line => segment(p, a, b),
        PathKind::Quadratic(control) => quadratic(p, a, control, b),
        PathKind::Dashed(dash, gap, phase) => {
            let len = a.distance(b);
            if len == 0. {
                return Some(p.distance(a) - path.radius());
            }
            let axis = (b - a) / len;
            let x = (p - a).dot(axis).clamp(0., len);
            let period = dash + gap;
            let base = phase + ops::floor((x - phase) / period) * period;
            let mut d = f32::INFINITY;
            for start in [base, base + period] {
                let end = (start + dash).min(len);
                if end >= start.max(0.) {
                    d = d.min(segment(p, a + axis * start.max(0.), a + axis * end));
                }
            }
            if !d.is_finite() {
                return None;
            }
            d
        }
    };
    Some(d - path.radius())
}

// Stationary squared distances are roots of a cubic. Its derivative partitions
// [0,1] into monotone intervals, including for a reversing collinear curve.
pub(crate) fn quadratic(p: Vec2, a: Vec2, c: Vec2, b: Vec2) -> f32 {
    let mut d = f32::INFINITY;
    quadratic_points(p, a, c, b, |q| d = d.min(p.distance(q)));
    d
}
pub(crate) fn quadratic_points(p: Vec2, a: Vec2, c: Vec2, b: Vec2, mut emit: impl FnMut(Vec2)) {
    let u = a - 2. * c + b;
    let v = c - a;
    let w = a - p;
    let aa = u.length_squared();
    if aa == 0. {
        let t = if a == b {
            0.
        } else {
            ((p - a).dot(b - a) / a.distance_squared(b)).clamp(0., 1.)
        };
        emit(a.lerp(b, t));
        return;
    }
    let bb = 3. * u.dot(v);
    let cc = u.dot(w) + 2. * v.length_squared();
    let dd = v.dot(w);
    let f = |t: f32| ((aa * t + bb) * t + cc) * t + dd;
    let root = ops::sqrt((bb * bb - 3. * aa * cc).max(0.));
    emit(a);
    emit(b);
    let mut from = 0.;
    for to in [(-bb - root) / (3. * aa), (-bb + root) / (3. * aa), 1.] {
        let to = to.clamp(0., 1.);
        if to > from && f(from) <= 0. && f(to) >= 0. {
            let (mut lo, mut hi) = (from, to);
            for _ in 0..32 {
                let t = (lo + hi) * 0.5;
                if f(t) < 0. {
                    lo = t;
                } else {
                    hi = t;
                }
            }
            emit(a + hi * (2. * v + hi * u));
        }
        from = to;
    }
}
