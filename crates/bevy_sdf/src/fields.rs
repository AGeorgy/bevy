//! Field inspection. All maximum-axis queries use the axes of the target.
use crate::{boundary::Span, CornerProfile, Formula, PathKind, Shape};
use bevy_math::{ops, Affine2, Vec2};
use core::f32::consts::{FRAC_PI_2, PI, TAU};

/// A contour in the target frame. The harmonic form is center + u cos(t) + v sin(t).
#[derive(Clone, Copy, Debug)]
pub enum Trace {
    /// Segment with both endpoints included.
    Line(Vec2, Vec2),
    /// Transformed circular or elliptic arc.
    Harmonic {
        /// Center.
        center: Vec2,
        /// Cosine coefficient.
        u: Vec2,
        /// Sine coefficient.
        v: Vec2,
        /// Start angle.
        start: f32,
        /// Positive angular length.
        sweep: f32,
    },
    /// Quadratic in power basis, constant first. None denotes the whole parabola.
    Polynomial([Vec2; 3], Option<[f32; 2]>),
}
fn angle(v: Vec2) -> f32 {
    ops::atan2(v.y, v.x)
}
impl Trace {
    /// Transform a line or circular span into screen space.
    pub fn from_span(span: Span, t: Affine2) -> Self {
        match span {
            Span::Line(a, b) => Self::Line(t.transform_point2(a), t.transform_point2(b)),
            Span::Arc {
                center,
                radius,
                start,
                sweep,
            } => Self::Harmonic {
                center: t.transform_point2(center),
                u: t.matrix2.x_axis * radius,
                v: t.matrix2.y_axis * radius,
                start,
                sweep,
            },
        }
    }

    // On each monotone piece the maximum of the two absolute coordinates
    // can attain its minimum only at an endpoint, a stationary coordinate,
    // or a crossing with a diagonal through the sample.
    pub(crate) fn candidates(self, p: Option<Vec2>, mut emit: impl FnMut(Vec2)) {
        match self {
            Self::Line(a, b) => {
                emit(a);
                emit(b);
                if let Some(p) = p {
                    for n in [Vec2::ONE, Vec2::new(1., -1.)] {
                        let t = n.dot(p - a) / n.dot(b - a);
                        if t > 0. && t < 1. {
                            emit(a.lerp(b, t));
                        }
                    }
                }
            }
            Self::Harmonic {
                center,
                u,
                v,
                start,
                sweep,
            } => {
                let at = |t: f32| center + u * ops::cos(t) + v * ops::sin(t);
                emit(at(start));
                emit(at(start + sweep));
                let mut add = |t: f32| {
                    if ops::rem_euclid(t - start, TAU) <= sweep {
                        emit(at(t));
                    }
                };
                for i in 0..2 {
                    let t = ops::atan2(v[i], u[i]);
                    add(t);
                    add(t + PI);
                }
                if let Some(p) = p {
                    for n in [Vec2::ONE, Vec2::new(1., -1.)] {
                        let w = Vec2::new(n.dot(u), n.dot(v));
                        let ratio = n.dot(p - center) / w.length();
                        if ratio.abs() <= 1. {
                            let t = angle(w);
                            let h = ops::acos(ratio);
                            add(t + h);
                            add(t - h);
                        }
                    }
                }
            }
            Self::Polynomial([a, b, c], interval) => {
                let mut add = |t: f32| {
                    if t.is_finite() && interval.is_none_or(|[lo, hi]| t >= lo && t <= hi) {
                        emit(a + t * (b + t * c));
                    }
                };
                if let Some([l, h]) = interval {
                    add(l);
                    add(h);
                }
                for i in 0..2 {
                    if c[i] != 0. {
                        add(-b[i] / (2. * c[i]));
                    }
                }
                if let Some(p) = p {
                    for n in [Vec2::ONE, Vec2::new(1., -1.)] {
                        let (u, v, w) = (n.dot(c), n.dot(b), n.dot(a - p));
                        if u == 0. {
                            if v != 0. {
                                add(-w / v);
                            }
                            continue;
                        }
                        let disc = v * v - 4. * u * w;
                        if disc >= 0. {
                            let d = ops::sqrt(disc);
                            add((-v + d) / (2. * u));
                            add((-v - d) / (2. * u));
                        }
                    }
                }
            }
        }
    }
    /// Closest target-frame point and unsigned Chebyshev distance.
    /// The first candidate wins a tie along a flat edge.
    pub fn maximum_projection(traces: &[Self], p: Vec2) -> Option<crate::boundary::Projection> {
        if !p.is_finite() {
            return None;
        }
        let mut best = crate::boundary::Projection {
            point: p,
            distance: f32::INFINITY,
        };
        for trace in traces {
            trace.candidates(Some(p), |q| {
                let distance = (p - q).abs().max_element();
                if q.is_finite() && distance < best.distance {
                    best = crate::boundary::Projection { point: q, distance };
                }
            });
        }
        best.distance.is_finite().then_some(best)
    }
    /// Unsigned Chebyshev distance to this contour.
    pub fn maximum_distance(self, p: Vec2) -> f32 {
        Self::maximum_projection(&[self], p).map_or(f32::INFINITY, |hit| hit.distance)
    }
}
fn arc(center: Vec2, radius: f32, start: f32, sweep: f32) -> Span {
    Span::Arc {
        center,
        radius,
        start,
        sweep,
    }
}
fn disk(c: Vec2, r: f32) -> Span {
    arc(c, r, 0., TAU)
}
fn cycle(points: &[Vec2]) -> Vec<Span> {
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .filter(|(a, b)| a != b)
        .map(|(&a, &b)| Span::Line(a, b))
        .collect()
}
impl Shape {
    /// Geometric contour pieces for inspection. None means unavailable or empty.
    pub fn traces(&self, t: Affine2) -> Option<Vec<Trace>> {
        if !t.is_finite() || t.matrix2.determinant() == 0. {
            return None;
        }
        let z = Vec2::ZERO;
        let pieces = match self {
            Self::Circle(r) if r.get() > 0. => vec![disk(z, r.get())],
            Self::Ellipse(x, y) if x.get() > 0. && y.get() > 0. => {
                return Some(vec![Trace::Harmonic {
                    center: t.translation,
                    u: t.matrix2.x_axis * x.get(),
                    v: t.matrix2.y_axis * y.get(),
                    start: 0.,
                    sweep: TAU,
                }])
            }
            Self::Rectangle(w, h) if w.get() > 0. && h.get() > 0. => {
                let (x, y) = (w.get() * 0.5, h.get() * 0.5);
                cycle(&[
                    Vec2::new(-x, -y),
                    Vec2::new(x, -y),
                    Vec2::new(x, y),
                    Vec2::new(-x, y),
                ])
            }
            Self::RoundedBox(r)
                if r.profile() == CornerProfile::Circular && r.size().min_element() > 0. =>
            {
                let mut out = Vec::new();
                let mut ends = Vec::new();
                for (i, s) in [
                    Vec2::NEG_ONE,
                    Vec2::new(1., -1.),
                    Vec2::ONE,
                    Vec2::new(-1., 1.),
                ]
                .into_iter()
                .enumerate()
                {
                    let radius = r.radii()[i];
                    let c = s * (0.5 * r.size() - radius);
                    let start = PI + i as f32 * FRAC_PI_2;
                    if radius > 0. {
                        out.push(arc(c, radius, start, FRAC_PI_2));
                    }
                    ends.push((
                        c + radius * Vec2::from_angle(start),
                        c + radius * Vec2::from_angle(start + FRAC_PI_2),
                    ));
                }
                for i in 0..4 {
                    out.push(Span::Line(ends[i].1, ends[(i + 1) % 4].0));
                }
                out
            }
            Self::Polygon(v) if !v.is_collinear() => cycle(v.vertices()),
            Self::Polyline(line) if line.radius() == 0. => line
                .points()
                .windows(2)
                .map(|v| Span::Line(v[0], v[1]))
                .collect(),
            Self::Path(path) => {
                let [a, b] = path.endpoints();
                let r = path.radius();
                match path.kind() {
                    PathKind::Line if r == 0. => vec![Span::Line(a, b)],
                    PathKind::Line if a == b => vec![disk(a, r)],
                    PathKind::Line => {
                        let n = (b - a).normalize().perp();
                        vec![
                            Span::Line(a + n * r, b + n * r),
                            Span::Line(a - n * r, b - n * r),
                            arc(a, r, angle(n), PI),
                            arc(b, r, angle(-n), PI),
                        ]
                    }
                    PathKind::Quadratic(c) if r == 0. => {
                        return Some(vec![Trace::Polynomial(
                            [
                                t.transform_point2(a),
                                t.matrix2 * (2. * (c - a)),
                                t.matrix2 * (b - 2. * c + a),
                            ],
                            Some([0., 1.]),
                        )])
                    }
                    _ => return None,
                }
            }
            Self::Sweep(s) if s.width() > 0. => {
                let start = s.start();
                let end = start + s.angle();
                let outer = if s.round() {
                    s.radius() + s.width() * 0.5
                } else {
                    s.radius()
                };
                let inner = (outer - s.width()).max(0.);
                let mut out = vec![arc(z, outer, start, s.angle())];
                if inner > 0. {
                    out.push(arc(z, inner, start, s.angle()));
                }
                if s.angle() < TAU {
                    if s.round() {
                        if s.angle() == 0. {
                            out = vec![disk(Vec2::from_angle(start) * s.radius(), s.width() * 0.5)];
                        } else {
                            out.push(arc(
                                Vec2::from_angle(start) * s.radius(),
                                s.width() * 0.5,
                                start + PI,
                                PI,
                            ));
                            out.push(arc(
                                Vec2::from_angle(end) * s.radius(),
                                s.width() * 0.5,
                                end,
                                PI,
                            ));
                        }
                    } else {
                        if s.angle() == 0. {
                            return None;
                        }
                        for t in [start, end] {
                            let n = Vec2::from_angle(t);
                            out.push(Span::Line(inner * n, outer * n));
                        }
                    }
                }
                out
            }
            Self::Primitive(s) => {
                let (k, v, e) = s.parameters();
                let (a, b) = (v.x, v.y);
                match k {
                    Formula::Parabola => {
                        return Some(vec![Trace::Polynomial(
                            [t.translation, t.matrix2.x_axis, t.matrix2.y_axis * a],
                            None,
                        )])
                    }
                    Formula::CutDisk => {
                        let w = ops::sqrt((a - b) * (a + b));
                        let u = ops::atan2(b, w);
                        vec![
                            arc(z, a, PI - u, PI + 2. * u),
                            Span::Line(Vec2::new(-w, b), Vec2::new(w, b)),
                        ]
                    }
                    Formula::Vesica => {
                        let c = Vec2::new(a, b);
                        let axis = Vec2::new(v.z, v.w);
                        let offset = (e.x - e.y) * (e.x + e.y) / (2. * e.y);
                        let half = ops::atan2(e.x, offset);
                        [axis.perp(), -axis.perp()]
                            .map(|n| arc(c - offset * n, offset + e.y, angle(n) - half, 2. * half))
                            .to_vec()
                    }
                    Formula::Moon => {
                        let c = Vec2::new(v.z, v.w);
                        let l = c.length();
                        if l + b <= a {
                            vec![disk(z, a), disk(c, b)]
                        } else {
                            let alpha =
                                ops::acos(((a * a + l * l - b * b) / (2. * a * l)).clamp(-1., 1.));
                            let beta =
                                ops::acos(((b * b + l * l - a * a) / (2. * b * l)).clamp(-1., 1.));
                            vec![
                                arc(z, a, angle(c) + alpha, TAU - 2. * alpha),
                                arc(c, b, angle(-c) - beta, 2. * beta),
                            ]
                        }
                    }
                    Formula::Egg => {
                        let r = v.w;
                        let y = ((r - b) * (r - b) - (r - v.z) * (r - v.z) + a * a) / (2. * a);
                        let x = ops::sqrt(((r - b) * (r - b) - y * y).max(0.));
                        let top = ops::atan2(-y, x);
                        let bottom = ops::atan2(a - y, x);
                        vec![
                            arc(Vec2::new(-x, y - a * 0.5), r, top, bottom - top),
                            arc(Vec2::new(x, y - a * 0.5), r, PI - bottom, bottom - top),
                            arc(Vec2::new(0., -a * 0.5), b, PI - top, PI + 2. * top),
                            arc(Vec2::new(0., a * 0.5), v.z, bottom, PI - 2. * bottom),
                        ]
                    }
                    Formula::Heart => {
                        let r = a * 0.5 * core::f32::consts::FRAC_1_SQRT_2;
                        let bottom = Vec2::Y * 0.5 * a;
                        vec![
                            arc(Vec2::new(-0.25, -0.25) * a, r, PI * 0.75, PI),
                            arc(Vec2::new(0.25, -0.25) * a, r, PI * 1.25, PI),
                            Span::Line(bottom, Vec2::X * a * 0.5),
                            Span::Line(bottom, -Vec2::X * a * 0.5),
                        ]
                    }
                    _ => return None,
                }
            }
            _ => return None,
        };
        Some(pieces.into_iter().map(|s| Trace::from_span(s, t)).collect())
    }

    /// Signed maximum-axis distance in the target frame.
    pub fn maximum_distance(&self, p: Vec2, t: Affine2) -> Option<f32> {
        let traces = self.traces(t)?;
        let sign = self
            .distance(t.inverse().transform_point2(p).into())?
            .signum();
        let d = traces
            .iter()
            .map(|s| s.maximum_distance(p))
            .reduce(f32::min)?;
        d.is_finite().then_some(sign * d)
    }
}

impl Shape {
    /// Analytic gradient at a regular point. Equal nearest points with
    /// distinct normals and zero-distance open traces have no direction.
    pub fn gradient(&self, point: [f32; 2]) -> Option<[f32; 2]> {
        let p = Vec2::from(point);
        let d = self.distance(point)?;
        if let Self::Circle(_) = self {
            return p.try_normalize().map(Into::into);
        }
        if let Self::Ellipse(a, b) = self {
            let r = Vec2::new(a.get(), b.get());
            if r.x == r.y {
                return p.try_normalize().map(Into::into);
            }
            let swap = r.y > r.x;
            let order = |v: Vec2| if swap { Vec2::new(v.y, v.x) } else { v };
            let q = order(p.abs());
            let axes = order(r);
            let gap = axes.x * axes.x - axes.y * axes.y;
            if q.y == 0. {
                if q.x * axes.x < gap {
                    return None;
                }
                return Some((order(Vec2::X) * p.signum()).into());
            }
            let n = q * axes;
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
            return Some((order((q / Vec2::new(hi + gap, hi)).normalize()) * p.signum()).into());
        }
        if let Self::Primitive(s) = self {
            let (kind, v, _) = s.parameters();
            if kind == Formula::Cross {
                let mut q = p.abs();
                let swap = q.y > q.x;
                if swap {
                    q = Vec2::new(q.y, q.x);
                }
                let z = q - Vec2::new(v.x, v.y);
                let m = z.max_element();
                if z.x == z.y || q.x == q.y {
                    return None;
                }
                let axis = if z.x > z.y { Vec2::X } else { Vec2::Y };
                let n = if m > 0. {
                    z.max(Vec2::ZERO).normalize()
                } else if m == 0. {
                    axis
                } else {
                    let t = (v.y - q.x).max(0.);
                    (Vec2::X * t - axis * m).normalize()
                };
                let n = if swap { Vec2::new(n.y, n.x) } else { n };
                if (p.x == 0. && n.x != 0.) || (p.y == 0. && n.y != 0.) {
                    return None;
                }
                return Some((n * p.signum()).into());
            }
            if kind == Formula::Parabola {
                let a = v.x;
                let mut lo = 0.;
                let mut hi = if a == 0. {
                    p.x.abs()
                } else {
                    p.x.abs().max(ops::sqrt((p.y / a).max(0.)))
                };
                for _ in 0..32 {
                    let x = (lo + hi) * 0.5;
                    if x - p.x.abs() + 2. * a * x * (a * x * x - p.y) < 0. {
                        lo = x;
                    } else {
                        hi = x;
                    }
                }
                if p.x == 0. && hi > 1e-6 {
                    return None;
                }
                return (p - Vec2::new(p.x.signum() * hi, a * hi * hi))
                    .try_normalize()
                    .map(Into::into);
            }
        }
        if d == 0. {
            if self.is_open() {
                return None;
            }
            // A regular zero has a normal even though the closest-point
            // displacement vanishes. Use the incident tangent and orient
            // it by membership, rejecting corners and coincident crossings.
            let mut normal: Option<Vec2> = None;
            for edge in self.traces(Affine2::IDENTITY)? {
                let n = match edge {
                    Trace::Line(a, b) if a != b && crate::distance::segment(p, a, b) == 0. => {
                        (b - a).normalize().perp()
                    }
                    Trace::Harmonic {
                        center,
                        u,
                        start,
                        sweep,
                        ..
                    } if (p - center).length() == u.length()
                        && ops::rem_euclid(angle(p - center) - start, TAU) <= sweep =>
                    {
                        (p - center).try_normalize()?
                    }
                    _ => continue,
                };
                if normal.is_some_and(|v| v.perp_dot(n).abs() > 1e-5) {
                    return None;
                }
                normal = Some(n);
            }
            let n = normal?;
            let off = n * (p.abs().max_element().max(1.) * 32. * f32::EPSILON);
            let plus = self.distance((p + off).into())?;
            let minus = self.distance((p - off).into())?;
            if plus.signum() == minus.signum() {
                return None;
            }
            return Some((n * plus.signum()).into());
        }
        let mut best = f32::INFINITY;
        let mut direction = None;
        let mut tied = false;
        let mut candidate = |q: Vec2| {
            let delta = p - q;
            let distance = delta.length();
            let epsilon = 8. * f32::EPSILON * distance.max(1.);
            if distance < best - epsilon {
                direction = delta.try_normalize();
                tied = false;
                best = distance;
            } else if (distance - best).abs() <= epsilon
                && direction
                    .zip(delta.try_normalize())
                    .is_some_and(|(a, b)| a.distance(b) > 0.001)
            {
                tied = true;
            }
        };
        if let Self::Path(path) = self
            && let PathKind::Quadratic(c) = path.kind()
        {
            let [a, b] = path.endpoints();
            crate::distance::quadratic_points(p, a, c, b, &mut candidate);
            return if tied {
                None
            } else {
                direction.map(Into::into)
            };
        }
        for trace in self.traces(Affine2::IDENTITY)? {
            match trace {
                Trace::Line(a, b) => {
                    let t = if a == b {
                        0.
                    } else {
                        ((p - a).dot(b - a) / a.distance_squared(b)).clamp(0., 1.)
                    };
                    candidate(a.lerp(b, t));
                }
                Trace::Harmonic {
                    center,
                    u,
                    start,
                    sweep,
                    ..
                } => {
                    let r = u.length();
                    let t = angle(p - center);
                    if ops::rem_euclid(t - start, TAU) <= sweep {
                        candidate(center + r * Vec2::from_angle(t));
                    }
                    candidate(center + r * Vec2::from_angle(start));
                    candidate(center + r * Vec2::from_angle(start + sweep));
                    if p == center {
                        candidate(center + r * Vec2::from_angle(start + sweep * 0.5));
                    }
                }
                Trace::Polynomial(..) => return None,
            }
        }
        if tied {
            return None;
        }
        Some((direction? * d.signum()).into())
    }
}

/// Sample with derivative magnitude preserved. None indicates unavailable direction.
#[derive(Clone, Copy, Debug)]
pub struct FieldSample {
    /// Signed field value, or unsigned for open traces.
    pub distance: f32,
    /// Local partial derivatives.
    pub gradient: Option<Vec2>,
}
impl FieldSample {
    /// Sample the local field independently of paint.
    pub fn at(shape: &Shape, p: Vec2) -> Option<Self> {
        Some(Self {
            distance: shape.distance(p.into())?,
            gradient: shape.gradient(p.into()).map(Vec2::from),
        })
    }
    /// Combine the two samples using the selected minimum profile.
    pub fn union(self, b: Self, mut join: crate::composition::Join) -> Self {
        join.operation = crate::composition::Boolean::Union;
        let a = self.distance;
        let d = b.distance;
        let gradient = join
            .union_gradient_weight(a, d)
            .zip(join.union_gradient_weight(d, a))
            .and_then(|(wb, wa)| {
                let term = |w: f32, n: Option<Vec2>| {
                    if w == 0. {
                        Some(Vec2::ZERO)
                    } else {
                        n.map(|v| w * v)
                    }
                };
                Some(term(wa, self.gradient)? + term(wb, b.gradient)?)
            });
        Self {
            gradient,
            distance: join.evaluate(a, d).distance,
        }
    }
}
