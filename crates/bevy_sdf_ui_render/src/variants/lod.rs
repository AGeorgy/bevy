//! Projected diameter is measured in physical pixels. An exit threshold
//! 25% larger than the entry threshold prevents toggles near a boundary.
use bevy_math::{Affine2, Vec2};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    SimpleOnly,
    SilhouetteOnly,
    AggregateOnly,
    NegligibleOnly,
    Auto,
    Extended,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    #[default]
    Full,
    Simple,
    Silhouette,
    Aggregate,
    Negligible,
}

pub fn choose(policy: Policy, previous: Level, size: f32, paired: bool, empty: bool) -> Level {
    use Level::*;
    use Policy::*;
    if !size.is_finite() || size <= 0. {
        return Full;
    }
    let policy = if policy == Extended { Auto } else { policy };
    let enter =
        |level, threshold: f32| size <= threshold * if previous >= level { 1.25 } else { 1. };
    if empty && matches!(policy, Auto | NegligibleOnly) && enter(Negligible, 0.25) {
        Negligible
    } else if paired && matches!(policy, Auto | AggregateOnly) && enter(Aggregate, 4.) {
        Aggregate
    } else if matches!(policy, Auto | SilhouetteOnly) && enter(Silhouette, 12.) {
        Silhouette
    } else if matches!(policy, Auto | SimpleOnly) && enter(Simple, 32.) {
        Simple
    } else {
        Full
    }
}

// Only use the known pixel slope under the shader's similarity condition.
// The nearest point in the infinite pixel-center lattice bounds every sample
// in the viewport. Keep a roundoff margin before declaring zero coverage.
pub fn project(inverse: Affine2, radius: f32, aa: f32) -> Option<(f32, bool)> {
    let m = inverse.matrix2;
    let x = m.row(0);
    let y = m.row(1);
    let limit = x.length_squared().max(y.length_squared()) * 0.0000005;
    let scale = m.x_axis.length().recip();
    if !inverse.is_finite()
        || !(1e-4..=1e4).contains(&scale)
        || (x.length_squared() - y.length_squared()).abs() > limit
        || x.dot(y).abs() > limit
        || !radius.is_finite()
        || radius <= 0.
        || !aa.is_finite()
        || aa < 0.
    {
        return None;
    }
    let center = inverse.inverse().translation;
    let nearest = center.floor() + Vec2::splat(0.5);
    let r = radius * scale;
    let tolerance = (center.abs().max_element() + r + 1.) * 32. * f32::EPSILON;
    Some((2. * r, center.distance(nearest) > r + 0.5 * aa + tolerance))
}

/// Selection units only. Sampling and error checks stay in physical pixels.
#[derive(Debug, Default, Clone, Copy)]
pub enum DisplayPolicy {
    /// Conservative default when display information is unavailable.
    #[default]
    Pixels,
    /// Explicit physical pixels per UI unit.
    Logical {
        /// Measured UI scale, independent of physical density.
        pixels_per_unit: f32,
    },
    /// Measured pixels per inch and viewing distance in millimeters.
    Angular {
        /// Physical display pixels per inch.
        ppi: f32,
        /// Eye-to-screen distance in millimeters.
        distance_mm: f32,
    },
}
impl DisplayPolicy {
    /// Diameter at equal visual angle on a 96 ppi reference at 600 mm.
    pub fn size(self, pixels: f32) -> f32 {
        let valid = |v: f32| v.is_finite() && v > 0.;
        let size = match self {
            Self::Logical { pixels_per_unit } if valid(pixels_per_unit) => pixels / pixels_per_unit,
            Self::Angular { ppi, distance_mm } if valid(ppi) && valid(distance_mm) => {
                (f64::from(pixels) * 96. * 600. / (f64::from(ppi) * f64::from(distance_mm))) as f32
            }
            _ => pixels,
        };
        if valid(size) {
            size
        } else {
            pixels
        }
    }
}

// Zero contour displacement only. Use bounded dyadic coordinates so
// integer products in the collinearity test are exact in double precision.
pub fn simplify(points: &[Vec2]) -> Vec<Vec2> {
    let exact = |p: Vec2| p.abs().max_element() <= 8192. && (p * 1024.).fract() == Vec2::ZERO;
    let mut out: Vec<Vec2> = Vec::with_capacity(points.len());
    for &p in points {
        while let [.., a, b] = out.as_slice() {
            if !(exact(*a) && exact(*b) && exact(p)) {
                break;
            }
            let ab = b.as_dvec2() - a.as_dvec2();
            let bc = p.as_dvec2() - b.as_dvec2();
            if ab.perp_dot(bc) != 0. || ab.dot(bc) <= 0. {
                break;
            }
            out.pop();
        }
        out.push(p);
    }
    out
}

/// Maximum departure from the chord is attained at t=1/2.
pub fn deviation(a: Vec2, c: Vec2, b: Vec2) -> f32 {
    (c - 0.5 * (a + b)).length() * 0.5
}
// Exact bilinear collapse of the normalized 17-tap axis at 1/4 px spacing.
// The five nonzero texels retain the original two-pixel reach.
pub fn blur_weights() -> [f32; 5] {
    [0.022411946, 0.23205367, 0.49106878, 0.23205367, 0.022411946]
}
