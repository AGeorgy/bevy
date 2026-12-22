use super::*;
use crate::distance::{quadratic, segment};
use core::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2};

fn simple(kind: Formula, data: [f32; 4]) -> Build {
    Primitive::build(kind, data, [0.; 4])
}
impl Shape {
    /// Cross bounded by four concave circular arcs.
    pub fn circle_cross(scale: f32, concavity: f32) -> Build {
        Self::lobes(Formula::CircleCross, scale, concavity)
    }
    fn lobes(kind: Formula, scale: f32, h: f32) -> Build {
        Length::try_from(scale)?;
        if !(0. < h && h <= 1.) {
            return Err("Expected a shape factor in (0,1]");
        }
        if scale == 0. {
            return Self::circle(0.);
        }
        simple(kind, [scale, h, 0., 0.])
    }
    /// Two circular caps joined by tangent bulging arcs.
    pub fn egg(separation: f32, top: f32, bottom: f32, bulge: f32) -> Build {
        lengths(&[separation, top, bottom])?;
        if (top - bottom).abs() >= separation || !(0. < bulge && bulge <= 1.) {
            return Err("Invalid cap separation or bulge");
        }
        simple(
            Formula::Egg,
            [
                separation,
                top,
                bottom,
                (separation + top + bottom) / (2. * bulge),
            ],
        )
    }
    /// Heart with two circular lobes.
    pub fn heart(scale: f32) -> Build {
        Self::lobes(Formula::Heart, scale, 1.)
    }
    /// Equal orthogonal arms with an inward offset.
    pub fn cross(span: f32, thickness: f32, inset: f32) -> Build {
        lengths(&[span, thickness, inset])?;
        if thickness > span || inset > thickness * 0.5 {
            return Err("Invalid arm thickness or inset");
        }
        if thickness == 0. {
            return Self::circle(0.);
        }
        simple(Formula::Cross, [span * 0.5, thickness * 0.5, inset, 0.])
    }
    /// Two diagonals with round caps.
    pub fn rounded_x(side: f32, radius: f32) -> Build {
        lengths(&[side, radius])?;
        if radius == 0. {
            return Self::circle(0.);
        }
        simple(Formula::RoundedX, [side * 0.5, radius, 0., 0.])
    }
    /// Unbounded trace of y = curvature × x².
    pub fn parabola(curvature: f32) -> Build {
        simple(Formula::Parabola, [curvature, 0., 0., 0.])
    }
    /// Finite parabolic trace with its vertex at the origin.
    pub fn parabola_segment(width: f32, height: f32) -> Build {
        lengths(&[width, height])?;
        Self::quadratic(
            [-0.5 * width, height],
            [0., -height],
            [0.5 * width, height],
            0.,
        )
    }
    /// Cross with quadratic lobes.
    pub fn blobby_cross(scale: f32, bulge: f32) -> Build {
        Self::lobes(Formula::BlobbyCross, scale, bulge)
    }
    /// Semicircular roof over two straight walls.
    pub fn tunnel(width: f32, height: f32) -> Build {
        lengths(&[width, height])?;
        if width == 0. {
            return Self::circle(0.);
        }
        simple(Formula::Tunnel, [width * 0.5, height, 0., 0.])
    }
    /// Closed stepped ramp centered on its bounding box.
    pub fn stairs(count: u32, run: f32, rise: f32) -> Build {
        lengths(&[run, rise])?;
        if count == 0 {
            return Err("Expected at least one step");
        }
        if run == 0. || rise == 0. {
            return Self::circle(0.);
        }
        let half = count as f32 * 0.5;
        let mut v = Vec::new();
        v.try_reserve_exact(count as usize * 2 + 2)
            .map_err(|_| "Too many steps")?;
        v.push([-half * run, half * rise]);
        for i in 0..count {
            let x = (i as f32 - half) * run;
            let y = (half - i as f32 - 1.) * rise;
            v.extend([[x, y], [x + run, y]]);
        }
        v.push([half * run, half * rise]);
        Self::polygon(&v)
    }
    /// Four quadratic arcs tangent at the axes.
    pub fn quadratic_circle(scale: f32) -> Build {
        Self::lobes(Formula::QuadraticCircle, scale, 1.)
    }
    /// Finite hyperbolic trace in a frame rotated 45 degrees.
    pub fn hyperbola(scale: f32, product: f32, extent: f32) -> Build {
        lengths(&[scale, extent])?;
        if product <= 0. || scale == 0. {
            return Err("Expected positive scale and product");
        }
        simple(Formula::Hyperbola, [scale, product, extent, 0.])
    }
    /// Folded angular S silhouette.
    pub fn cool_s(scale: f32) -> Build {
        Self::lobes(Formula::CoolS, scale, 1.)
    }
    /// Alternating circular arcs repeating along the horizontal axis.
    pub fn circle_wave(radius: f32, aperture: f32) -> Build {
        if radius <= 0. || !(aperture > 0. && aperture <= FRAC_PI_2) {
            return Err("Invalid radius or half aperture");
        }
        simple(Formula::CircleWave, [radius, aperture, 0., 0.])
    }
}
impl Primitive {
    pub(crate) fn distance(self, p: Vec2) -> f32 {
        use Formula::*;
        let (kind, v, e) = self.parameters();
        let (a, b) = (v.x, v.y);
        let q = p.abs();
        match kind {
            UnevenCapsule => boxes::hull(p, Vec2::new(a, b), Vec2::new(v.z, v.w), e.x, e.y),
            CutDisk | Moon | Vesica | Horseshoe => radial::radial(kind, p, v, e),
            CircleCross => {
                let r = (b + 1. / b) * 0.5;
                let t = q / a;
                let c = Vec2::new(1., r);
                let d = if t.x <= 1. && t.y <= b + t.x * (r - b) {
                    r - t.distance(c)
                } else {
                    t.distance(Vec2::Y * b).min(t.distance(Vec2::X))
                };
                d * a
            }
            Egg => {
                let h = a;
                let r = v.w;
                let y = ((r - b) * (r - b) - (r - v.z) * (r - v.z) + h * h) / (2. * h);
                let x = ops::sqrt(((r - b) * (r - b) - y * y).max(0.));
                let t = Vec2::new(q.x, p.y + h * 0.5);
                let from_center = t - Vec2::new(-x, y);
                let along = from_center.y * x + from_center.x * y;
                if along > 0. && along < h * from_center.x {
                    from_center.length() - r
                } else {
                    (t.length() - b).min(t.distance(Vec2::Y * h) - v.z)
                }
            }
            Heart => {
                let t = Vec2::new(q.x, 0.5 * a - p.y);
                if t.x + t.y > a {
                    t.distance(Vec2::new(0.25, 0.75) * a) - a * 0.5 * FRAC_1_SQRT_2
                } else {
                    let d =
                        segment(t, Vec2::ZERO, Vec2::splat(a * 0.5)).min(t.distance(Vec2::Y * a));
                    if t.x < t.y {
                        -d
                    } else {
                        d
                    }
                }
            }
            Cross => {
                let t = Vec2::new(q.max_element(), q.min_element());
                let d = t - Vec2::new(a, b);
                let m = d.max_element();
                let result = if m > 0. {
                    d.max(Vec2::ZERO).length()
                } else {
                    -Vec2::new((b - t.x).max(0.), -m).length()
                };
                result + v.z
            }
            RoundedX => segment(q, Vec2::ZERO, Vec2::splat(a)) - b,
            Parabola => {
                if a == 0. {
                    return q.y;
                }
                let mut lo = 0.;
                let mut hi = q.x.max(ops::sqrt((p.y / a).max(0.)));
                for _ in 0..32 {
                    let x = (lo + hi) * 0.5;
                    if x - q.x + 2. * a * x * (a * x * x - p.y) < 0. {
                        lo = x;
                    } else {
                        hi = x;
                    }
                }
                Vec2::new(q.x - hi, p.y - a * hi * hi).length()
            }
            BlobbyCross => {
                let x = (q.x - q.y).abs() / a * FRAC_1_SQRT_2;
                let y = (1. - (q.x + q.y) / a) * FRAC_1_SQRT_2;
                // Clip the parabola to the first axis crossing. Beyond it
                // the folded continuation cannot bound the filled region.
                let end = (0.5 / b - FRAC_1_SQRT_2).clamp(0., FRAC_1_SQRT_2);
                let d = quadratic(
                    Vec2::new(x, y),
                    Vec2::Y * b,
                    Vec2::new(end * 0.5, b),
                    Vec2::new(end, b * (1. - 2. * end * end)),
                ) * a;
                if x < end && y > b * (1. - 2. * x * x) {
                    -d
                } else {
                    d
                }
            }
            Tunnel => {
                if p.y < 0. {
                    (p.length() - a).max(p.y - b)
                } else {
                    let t = Vec2::new(q.x - a, p.y - b);
                    t.max(Vec2::ZERO).length() + t.max_element().min(0.)
                }
            }
            QuadraticCircle => {
                let t = q / a;
                let d = quadratic(t, Vec2::X, Vec2::ONE, Vec2::Y) * a;
                if (t.x - t.y) * (t.x - t.y) * 0.5 + t.x + t.y < 1.5 {
                    -d
                } else {
                    d
                }
            }
            Hyperbola => {
                let t = q / a;
                let mut lo = 0.;
                let mut hi = v.z;
                for _ in 0..32 {
                    let y = (lo + hi) * 0.5;
                    if 2. * y - t.y - t.x * y / ops::sqrt(y * y + 2. * b) < 0. {
                        lo = y;
                    } else {
                        hi = y;
                    }
                }
                t.distance(Vec2::new(ops::sqrt(hi * hi + 2. * b), hi)) * a
            }
            CoolS => {
                let unit = a * 0.2;
                let x = q.x;
                let y = q.y - unit;
                let fold = (y - unit).abs() - 3. * unit;
                let mut d = segment(
                    Vec2::new(if p.y < 0. { -p.x } else { p.x }, -y),
                    Vec2::ZERO,
                    Vec2::splat(unit),
                );
                d = d.min(segment(
                    Vec2::new(x, -fold),
                    Vec2::ZERO,
                    Vec2::splat(2. * unit),
                ));
                d = d.min(
                    Vec2::new(x.min((x - 2. * unit).abs()), y - y.clamp(0., 2. * unit)).length(),
                );
                if 2. * x + fold + (fold + 2. * unit).abs() < 2. * unit {
                    -d
                } else {
                    d
                }
            }
            CircleWave => {
                let half = a * ops::sin(b);
                let base = a * ops::cos(b);
                let x = (ops::rem_euclid(p.x, 4. * half) - 2. * half).abs();
                let arc = |x: f32, y: f32| {
                    if base * x > half * y {
                        Vec2::new(x - half, y - base).length()
                    } else {
                        (Vec2::new(x, y).length() - a).abs()
                    }
                };
                arc(x, p.y + base).min(arc(2. * half - x, base - p.y))
            }
            HalfPlane | Corner => {
                let t = p - Vec2::new(a, b);
                let axis = Vec2::new(v.z, v.w);
                let d = Vec2::new(t.dot(axis), axis.perp_dot(t));
                if kind == HalfPlane {
                    d.x
                } else {
                    d.max(Vec2::ZERO).length() + d.max_element().min(0.)
                }
            }
        }
    }
}
