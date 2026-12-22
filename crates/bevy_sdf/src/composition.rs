//! Binary signed fields and paint ownership.
use crate::Length;
/// Binary geometry operation. Subtraction takes the cutter first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum Boolean {
    /// Combine both interiors.
    #[default]
    Union,
    /// Keep the common interior.
    Intersection,
    /// Cut the first shape out of the second.
    Subtract,
    /// Keep points in exactly one interior.
    Xor,
}
/// Smooth join shape, parameterized by lowering at equal distances.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum Profile {
    /// Quadratic polynomial.
    #[default]
    Quadratic,
    /// Cubic polynomial.
    Cubic,
    /// Quartic polynomial.
    Quartic,
    /// Base-two exponential.
    Exponential,
    /// Square root.
    Root,
    /// Logistic response.
    Sigmoid,
    /// Circular segment.
    Circular,
    /// Polynomial approximation of the circular segment.
    CircularApproximation,
    /// Geometric circular join.
    Geometric,
}
/// Signed field with a separate contribution for the second paint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blend {
    /// Negative inside.
    pub distance: f32,
    /// Fraction of the second paint in linear premultiplied space.
    pub second: f32,
}
/// A zero strength uses the hard operation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Join {
    /// Geometry operation.
    pub operation: Boolean,
    /// Smooth profile.
    pub profile: Profile,
    /// Strength in local pixels.
    pub strength: Length,
}
impl Join {
    /// Evaluate two nonempty operands. Subtraction is cutter first.
    pub fn evaluate(self, a: f32, b: f32) -> Blend {
        match self.operation {
            Boolean::Union => self.union(a, b),
            Boolean::Intersection => Blend {
                distance: -self.union(-a, -b).distance,
                second: 0.,
            },
            Boolean::Subtract => Blend {
                distance: -self.union(a, -b).distance,
                second: 1.,
            },
            Boolean::Xor => self.union(-self.union(b, -a).distance, -self.union(a, -b).distance),
        }
    }

    /// Empty-set identities are applied before smoothing.
    pub fn combine(self, a: Option<f32>, b: Option<f32>) -> Option<Blend> {
        match (a, b) {
            (Some(x), Some(y)) => Some(self.evaluate(x, y)),
            (Some(distance), None) if matches!(self.operation, Boolean::Union | Boolean::Xor) => {
                Some(Blend {
                    distance,
                    second: 0.,
                })
            }
            (None, Some(distance)) if self.operation != Boolean::Intersection => Some(Blend {
                distance,
                second: 1.,
            }),
            _ => None,
        }
    }

    fn union(self, a: f32, b: f32) -> Blend {
        use bevy_math::ops;
        use core::f32::consts::FRAC_1_SQRT_2 as R;
        let k = self.strength.get();
        let m = a.min(b);
        if k == 0. {
            return Blend {
                distance: m,
                second: if a <= b { 0. } else { 1. },
            };
        }
        if a == b && self.profile != Profile::Geometric {
            return Blend {
                distance: a - k,
                second: 0.5,
            };
        }
        let d = (a - b).abs();
        let t = d / k;
        let c = 1. - R;
        let correction = match self.profile {
            Profile::Quadratic => {
                let h = (1. - t / 4.).max(0.);
                h * h
            }
            Profile::Cubic => {
                let h = (1. - t / 6.).max(0.);
                h * h * h
            }
            Profile::Quartic => {
                let h = (1. - 3. * t / 16.).max(0.);
                h * h * h * (4. - h) / 3.
            }
            Profile::Exponential => {
                let x = ops::exp2(-t);
                if x < 0.0001 {
                    x * core::f32::consts::LOG2_E
                } else {
                    ops::log2(1. + x)
                }
            }
            Profile::Root => 2. / (ops::hypot(t, 2.) + t),
            Profile::Sigmoid => {
                if t == 0. {
                    1.
                } else if !t.is_finite() {
                    0.
                } else {
                    t * ops::exp(-t) / -ops::exp_m1(-t)
                }
            }
            Profile::Circular => {
                let h = (1. - t * c).max(0.);
                h * h / (c * (1. + h + ops::sqrt(1. + 2. * h - h * h)))
            }
            Profile::CircularApproximation => {
                let h = (1. - t * c).max(0.);
                h * h * (3.25 - 4. * R + (0.75 - R) * h * (h - 4.)) / c
            }
            Profile::Geometric => {
                let radius = k / c;
                let x = (radius - a).max(0.);
                let y = (radius - b).max(0.);
                let second = if x + y > 0. {
                    y / (x + y)
                } else if a == b {
                    0.5
                } else if a < b {
                    0.
                } else {
                    1.
                };
                return Blend {
                    distance: radius.max(m) - ops::hypot(x, y),
                    second,
                };
            }
        };
        let losing = 0.5 * correction;
        Blend {
            distance: m - k * correction,
            second: if a <= b { losing } else { 1. - losing },
        }
    }
}
impl Join {
    /// Partial derivative of union with respect to the second distance.
    pub fn union_gradient_weight(self, a: f32, b: f32) -> Option<f32> {
        use bevy_math::ops;
        use core::f32::consts::FRAC_1_SQRT_2 as R;
        let k = self.strength.get();
        if k == 0. {
            return (a != b).then_some(if a < b { 0. } else { 1. });
        }
        if self.profile == Profile::Geometric {
            let r = k / (1. - R);
            let v = bevy_math::Vec2::new(r - a, r - b).max(bevy_math::Vec2::ZERO);
            if v == bevy_math::Vec2::ZERO {
                return (a != b).then_some(if a < b { 0. } else { 1. });
            }
            return Some(v.y / v.length());
        }
        let t = (a - b).abs() / k;
        let h = (1. - t * (1. - R)).max(0.);
        let weight = match self.profile {
            Profile::Quadratic => 0.5 * (1. - t / 4.).max(0.),
            Profile::Cubic => {
                let u = (1. - t / 6.).max(0.);
                0.5 * u * u
            }
            Profile::Quartic => {
                let u = (1. - 3. * t / 16.).max(0.);
                0.25 * u * u * (3. - u)
            }
            Profile::Exponential => 1. / (1. + ops::exp2(t)),
            Profile::Root => 0.5 * (1. - t / ops::hypot(t, 2.)),
            Profile::Sigmoid => {
                if t < 0.01 {
                    0.5 - t / 6.
                } else {
                    let e = ops::exp(-t);
                    e * (t - 1. + e) / ((1. - e) * (1. - e))
                }
            }
            Profile::Circular => 0.5 * (1. - (1. - h) / ops::sqrt(1. + 2. * h - h * h)),
            Profile::CircularApproximation => {
                2. * h * (3.25 - 4. * R) + (0.75 - R) * 4. * h * h * (h - 3.)
            }
            Profile::Geometric => unreachable!(),
        };
        Some(if a <= b { weight } else { 1. - weight })
    }
}

/// Boundary treatments for an explicit pair of fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Treatment {
    /// Circular fillet.
    Round = 1,
    /// Straight bevel.
    Chamfer,
    /// Circular columns along the bevel.
    Columns,
    /// Equal steps along the bevel.
    Stairs,
    /// Finite soft join.
    Soft,
    /// Tube along the intersection.
    Pipe,
    /// V-shaped cut.
    Engrave,
    /// Rectangular channel.
    Groove,
    /// Raised rib.
    Tongue,
}
/// Parameters shared between the scalar and fragment evaluators.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Decoration {
    kind: Treatment,
    span: f32,
    depth: f32,
    count: u32,
}
impl Decoration {
    /// Span is the bevel radius or detail half-width. Depth applies to grooves and tongues.
    pub fn new(kind: Treatment, span: f32, depth: f32, count: u32) -> Result<Self, &'static str> {
        Length::try_from(span)?;
        Length::try_from(depth)?;
        if (kind == Treatment::Stairs && count == 0) || (kind == Treatment::Columns && count < 2) {
            return Err("Expected at least one stair or two columns");
        }
        if span == 0.
            && matches!(
                kind,
                Treatment::Pipe | Treatment::Engrave | Treatment::Groove | Treatment::Tongue
            )
        {
            return Err("Details need positive width");
        }
        if matches!(kind, Treatment::Groove | Treatment::Tongue) && depth == 0. {
            return Err("Expected positive detail depth");
        }
        Ok(Self {
            kind,
            span,
            depth,
            count,
        })
    }
    /// Return the treatment and its local parameters.
    pub fn parameters(self) -> (Treatment, f32, f32, u32) {
        (self.kind, self.span, self.depth, self.count)
    }
    /// Combine a base and the next operand in evaluation order.
    pub fn distance(self, op: Boolean, base: f32, next: f32) -> f32 {
        use bevy_math::{ops, Vec2};
        use core::f32::consts::FRAC_1_SQRT_2 as C;
        use Treatment::*;
        let r = self.span;
        match self.kind {
            Pipe => return ops::hypot(base, next) - r,
            Engrave => return base.max((base - next.abs() + r) * C),
            Groove => return base.max((base + self.depth).min(r - next.abs())),
            Tongue => return base.min((base - self.depth).max(next.abs() - r)),
            _ => {}
        }
        let (a, b, sign) = match op {
            Boolean::Union => (base, next, 1.),
            Boolean::Intersection => (-base, -next, -1.),
            Boolean::Subtract => (-base, next, -1.),
            Boolean::Xor => return base.max(-next).min(next.max(-base)),
        };
        let m = a.min(b);
        if r == 0. {
            return sign * m;
        }
        let d = match self.kind {
            Round => m.max(r) - Vec2::new(r - a, r - b).max(Vec2::ZERO).length(),
            Chamfer => m.min((a + b - r) * C),
            Soft => {
                let h = (r - (a - b).abs()).max(0.);
                m - h * h / (4. * r)
            }
            Stairs => {
                let step = r / self.count as f32;
                let wave = ops::rem_euclid(b - r - a + step, 2. * step) - step;
                m.min((a + b - r + wave.abs()) * 0.5)
            }
            Columns => {
                let half = r * C;
                let radius = half / self.count as f32;
                let along = (a - b) * C;
                let across = (a + b) * C - half;
                let i =
                    ops::floor((along + half) / (2. * radius)).clamp(0., self.count as f32 - 1.);
                let center = (2. * i + 1.) * radius - half;
                m.min(across)
                    .min(ops::hypot(along - center, across) - radius)
            }
            _ => unreachable!(),
        };
        d * sign
    }
}
