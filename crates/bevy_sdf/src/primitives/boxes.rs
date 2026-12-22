use super::*;
use core::f32::consts::{FRAC_2_PI, SQRT_2};

/// Corner curve and its natural setback.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(u32)]
pub enum CornerProfile {
    /// Quarter circle.
    #[default]
    Circular,
    /// Quadratic profile.
    Parabolic,
    /// Raised cosine.
    Cosine,
    /// Cubic with zero curvature at the join.
    Cubic,
}
impl CornerProfile {
    /// Convert a diagonal offset in the comparison frame into a tangent setback.
    pub fn setback(self, offset: Length) -> Result<Length, &'static str> {
        let ratio = match self {
            Self::Circular => SQRT_2 - 1.,
            Self::Parabolic => 0.5,
            Self::Cosine => FRAC_2_PI,
            Self::Cubic => 2. / 3.,
        };
        (offset.get() / ratio).try_into()
    }
    pub(crate) fn corner(self, q: Vec2, r: f32) -> f32 {
        if r == 0. || self == Self::Circular {
            let v = q + r;
            return v.max(Vec2::ZERO).length() + v.max_element().min(0.) - r;
        }
        let x = (q.x - q.y).abs() / r;
        let y = 1. + (q.x + q.y) / r;
        if x - y >= 1. {
            return q.max_element();
        }
        let curve = |t: f32| match self {
            Self::Parabolic => (1. - t * t) * 0.5,
            Self::Cosine => FRAC_2_PI * ops::cos(t / FRAC_2_PI),
            _ => 2. / 3. - t * t + t * t * t / 3.,
        };
        let dist = |t: f32| Vec2::new(t - x, curve(t) - y).length_squared();
        let (mut lo, mut hi) = (0., 1.);
        for _ in 0..28 {
            let step = (hi - lo) / 3.;
            if dist(lo + step) < dist(hi - step) {
                hi -= step;
            } else {
                lo += step;
            }
        }
        let d = ops::sqrt(dist((lo + hi) * 0.5)) * r / SQRT_2;
        if x <= 1. && y < curve(x) {
            -d
        } else {
            d
        }
    }
}
impl Shape {
    /// Clip equal lengths off every corner of a rectangle.
    pub fn chamfer_box(width: f32, height: f32, cut: f32) -> Build {
        lengths(&[width, height, cut])?;
        let (x, y) = (width * 0.5, height * 0.5);
        if cut > x.min(y) {
            return Err("Cut exceeds half the short side");
        }
        if cut == 0. {
            return Self::rectangle(width, height);
        }
        Self::polygon(&[
            [-x + cut, -y],
            [x - cut, -y],
            [x, -y + cut],
            [x, y - cut],
            [x - cut, y],
            [-x + cut, y],
            [-x, y - cut],
            [-x, -y + cut],
        ])
    }
    /// A box between two end-edge midpoints.
    pub fn oriented_box(a: [f32; 2], b: [f32; 2], thickness: f32) -> Build {
        Length::try_from(thickness)?;
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        let n = (b - a).normalize_or_zero().perp() * thickness * 0.5;
        Self::polygon(&[
            (a - n).into(),
            (b - n).into(),
            (b + n).into(),
            (a + n).into(),
        ])
    }
    /// Rhombus with horizontal and vertical diagonals.
    pub fn rhombus(w: f32, h: f32) -> Build {
        lengths(&[w, h])?;
        Self::polygon(&[[w * 0.5, 0.], [0., h * 0.5], [-w * 0.5, 0.], [0., -h * 0.5]])
    }
    /// Centered trapezoid, with zero top width giving a triangle.
    pub fn trapezoid(top: f32, base: f32, height: f32) -> Build {
        lengths(&[top, base, height])?;
        let (a, b, y) = (top * 0.5, base * 0.5, height * 0.5);
        Self::polygon(&[[-a, -y], [a, -y], [b, y], [-b, y]])
    }
    /// Slanted box with signed top offset relative to its base.
    pub fn parallelogram(width: f32, height: f32, offset: f32) -> Build {
        lengths(&[width, height])?;
        let (w, h, d) = (width * 0.5, height * 0.5, offset * 0.5);
        Self::polygon(&[[-w + d, -h], [w + d, -h], [w - d, h], [-w - d, h]])
    }
    /// Upward triangle with the specified base and height.
    pub fn isosceles(base: f32, height: f32) -> Build {
        Self::trapezoid(0., base, height)
    }
    /// Upward triangle with three equal sides.
    pub fn equilateral(side: f32) -> Build {
        Self::isosceles(side, side * ops::sqrt(3.) * 0.5)
    }
    /// Convex hull of two disks, including containment.
    pub fn uneven_capsule(a: [f32; 2], b: [f32; 2], ra: f32, rb: f32) -> Build {
        lengths(&[ra, rb])?;
        if ra == rb {
            return Self::capsule(a, b, ra);
        }
        Primitive::build(
            Formula::UnevenCapsule,
            [a[0], a[1], b[0], b[1]],
            [ra, rb, 0., 0.],
        )
    }
}
pub(super) fn hull(p: Vec2, a: Vec2, b: Vec2, ra: f32, rb: f32) -> f32 {
    let span = b - a;
    let length = span.length();
    let dr = rb - ra;
    if length <= dr.abs() {
        return (p.distance(a) - ra).min(p.distance(b) - rb);
    }
    let n = span / length;
    let slope = dr / length;
    let x = (p - a).dot(n);
    let y = (p - a).perp_dot(n).abs();
    let t = (x + slope * y / ops::sqrt(1. - slope * slope)).clamp(0., length);
    p.distance(a + t * n) - (ra + slope * t)
}
