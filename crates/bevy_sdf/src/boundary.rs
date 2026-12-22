//! Hard Boolean boundary projection in a common Euclidean frame.
use bevy_math::{ops, Vec2};
use core::f32::consts::TAU;
/// One exposed line or circular span. Angles increase clockwise in UI space.
#[derive(Clone, Copy, Debug)]
pub enum Span {
    /// Closed segment.
    Line(Vec2, Vec2),
    /// Arc including its endpoints.
    Arc {
        /// Center in the projection frame.
        center: Vec2,
        /// Radius in the same frame.
        radius: f32,
        /// Start angle in radians.
        start: f32,
        /// Clockwise sweep in radians.
        sweep: f32,
    },
}
impl Span {
    /// Distance to the nearest point of this span, including limiting endpoints.
    pub fn distance(self, p: Vec2) -> f32 {
        match self {
            Self::Line(a, b) => {
                let axis = b - a;
                if axis == Vec2::ZERO {
                    return p.distance(a);
                }
                let t = ((p - a).dot(axis) / axis.length_squared()).clamp(0., 1.);
                p.distance(a + t * axis)
            }
            Self::Arc {
                center,
                radius,
                start,
                sweep,
            } => {
                let q = p - center;
                if sweep >= TAU
                    || q == Vec2::ZERO
                    || ops::rem_euclid(ops::atan2(q.y, q.x) - start, TAU) <= sweep
                {
                    (q.length() - radius).abs()
                } else {
                    q.distance(radius * Vec2::from_angle(start))
                        .min(q.distance(radius * Vec2::from_angle(start + sweep)))
                }
            }
        }
    }
}

use crate::{composition::Boolean, Shape};
use bevy_math::Affine2;

#[derive(Clone, Debug)]
enum Instruction {
    Disk(Vec2, f32),
    Polygon(Vec<Vec2>),
    Empty,
    Apply(Boolean),
}

/// Closed contours and membership in the same frame.
#[derive(Clone, Debug)]
pub struct Boundary {
    edges: Vec<Span>,
    program: Vec<Instruction>,
}
impl Boundary {
    /// Identity of an empty operand.
    pub fn empty() -> Self {
        Self {
            edges: Vec::new(),
            program: vec![Instruction::Empty],
        }
    }
    /// Build a projection source when a closed analytic solution is available.
    pub fn new(shape: &Shape, transform: Affine2) -> Option<Self> {
        let mut edges = Vec::new();
        let instruction = match shape {
            Shape::Sweep(s) if s.angle() == TAU => {
                if s.width() == 0. {
                    return Some(Self::empty());
                }
                let outer = if s.round() {
                    s.radius() + s.width() * 0.5
                } else {
                    s.radius()
                };
                let inner = (outer - s.width()).max(0.);
                let disk = |r| Self::new(&Shape::circle(r).ok()?, transform);
                return Some(disk(outer)?.apply(disk(inner)?, Boolean::Subtract));
            }
            Shape::Circle(radius) => {
                let x = transform.matrix2.x_axis;
                let y = transform.matrix2.y_axis;
                if !transform.is_finite() || x.length() != y.length() || x.dot(y) != 0. {
                    return None;
                }
                let r = radius.get() * x.length();
                if r == 0. {
                    return Some(Self::empty());
                }
                let c = transform.translation;
                edges.push(Span::Arc {
                    center: c,
                    radius: r,
                    start: 0.,
                    sweep: TAU,
                });
                Instruction::Disk(c, r)
            }
            Shape::Rectangle(..) | Shape::Polygon(_) => {
                let vertices = match shape {
                    Shape::Rectangle(w, h) => {
                        if w.get() == 0. || h.get() == 0. {
                            return Some(Self::empty());
                        }
                        let half = Vec2::new(w.get(), h.get()) * 0.5;
                        vec![
                            -half,
                            Vec2::new(half.x, -half.y),
                            half,
                            Vec2::new(-half.x, half.y),
                        ]
                    }
                    Shape::Polygon(p) if !p.is_collinear() => p.vertices().to_vec(),
                    _ => return Some(Self::empty()),
                };
                let vertices: Vec<_> = vertices
                    .into_iter()
                    .map(|p| transform.transform_point2(p))
                    .collect();
                for (&a, &b) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
                    if a != b {
                        edges.push(Span::Line(a, b));
                    }
                }
                Instruction::Polygon(vertices)
            }
            _ => return None,
        };
        Some(Self {
            edges,
            program: vec![instruction],
        })
    }
    /// Combine with the next operand. For subtraction self is the base.
    pub fn apply(mut self, other: Self, op: Boolean) -> Self {
        self.edges.extend(other.edges);
        self.program.extend(other.program);
        self.program.push(Instruction::Apply(op));
        self
    }
    /// Exposed spans for nearest-distance evaluation.
    pub fn exposed(&self) -> Vec<Span> {
        let mut spans = Vec::new();
        for &edge in &self.edges {
            let mut cuts = vec![0., 1.];
            for &other in &self.edges {
                edge.crossings(other, &mut cuts);
            }
            cuts.sort_by(f32::total_cmp);
            for pair in cuts.windows(2) {
                let (lo, hi) = (pair[0], pair[1]);
                if lo >= hi {
                    continue;
                }
                let (mid, normal, extent, piece) = match edge {
                    Span::Line(a, b) => {
                        let v = b - a;
                        (
                            a.lerp(b, (lo + hi) * 0.5),
                            v.perp().normalize(),
                            v.length() * (hi - lo),
                            Span::Line(a.lerp(b, lo), a.lerp(b, hi)),
                        )
                    }
                    Span::Arc { center, radius, .. } => {
                        let n = Vec2::from_angle(TAU * (lo + hi) * 0.5);
                        (
                            center + radius * n,
                            n,
                            radius * (hi - lo),
                            Span::Arc {
                                center,
                                radius,
                                start: lo * TAU,
                                sweep: (hi - lo) * TAU,
                            },
                        )
                    }
                };
                // Sample on each side inside this interval, never at a crossing.
                let noise = 8. * f32::EPSILON * mid.abs().max_element().max(extent);
                let separation = self
                    .edges
                    .iter()
                    .map(|s| s.distance(mid))
                    .filter(|&d| d > noise)
                    .fold(extent, f32::min);
                let delta = normal * (separation * 0.25);
                if self.inside(mid + delta) != self.inside(mid - delta) {
                    spans.push(piece);
                }
            }
        }
        spans
    }

    /// Interior of the complete hard expression.
    pub fn inside(&self, p: Vec2) -> bool {
        let mut stack = Vec::new();
        for step in &self.program {
            let value = match step {
                Instruction::Empty => false,
                Instruction::Disk(c, r) => p.distance(*c) < *r,
                Instruction::Polygon(vertices) => {
                    crate::distance::polygon(p, vertices).is_some_and(|d| d < 0.)
                }
                Instruction::Apply(op) => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    match op {
                        Boolean::Union => a || b,
                        Boolean::Intersection => a && b,
                        Boolean::Subtract => a && !b,
                        Boolean::Xor => a != b,
                    }
                }
            };
            stack.push(value);
        }
        stack[0]
    }
}

impl Span {
    // All incoming circular operands here are full disks. Parameters are
    // normalized to [0,1] before the common interval classification.
    fn crossings(self, other: Self, cuts: &mut Vec<f32>) {
        let mut record = |p: Vec2| {
            let t = match self {
                Self::Line(a, b) => (p - a).dot(b - a) / a.distance_squared(b),
                Self::Arc { center, .. } => {
                    ops::rem_euclid(ops::atan2(p.y - center.y, p.x - center.x), TAU) / TAU
                }
            };
            if t > 0. && t < 1. {
                cuts.push(t);
            }
        };
        match (self, other) {
            (Self::Line(a, b), Self::Line(c, d)) => {
                let u = b - a;
                let v = d - c;
                let determinant = u.perp_dot(v);
                if determinant == 0. {
                    if (c - a).perp_dot(u) == 0. {
                        record(c);
                        record(d);
                    }
                } else {
                    let t = (c - a).perp_dot(u) / determinant;
                    if (0.0..=1.).contains(&t) {
                        record(c + t * v);
                    }
                }
            }
            (
                Self::Arc {
                    center: a,
                    radius: r,
                    ..
                },
                Self::Arc {
                    center: b,
                    radius: s,
                    ..
                },
            ) => {
                let len = a.distance(b);
                if len == 0. || len > r + s || len < (r - s).abs() {
                    return;
                }
                let n = (b - a) / len;
                let along = ((r - s) * (r + s) + len * len) / (2. * len);
                let offset = n.perp() * ops::sqrt(((r - along) * (r + along)).max(0.));
                record(a + n * along + offset);
                record(a + n * along - offset);
            }
            (Self::Line(a, b), Self::Arc { center, radius, .. })
            | (Self::Arc { center, radius, .. }, Self::Line(a, b)) => {
                let n = (b - a).normalize();
                let along = (center - a).dot(n);
                let q = a + along * n;
                let h2 = radius * radius - center.distance_squared(q);
                if h2 < 0. {
                    return;
                }
                let h = ops::sqrt(h2);
                for t in [along - h, along + h] {
                    if (0.0..=b.distance(a)).contains(&t) {
                        record(a + t * n);
                    }
                }
            }
        }
    }
}

impl Boundary {
    /// Signed Euclidean distance to the exposed contour.
    pub fn signed_distance(&self, p: Vec2) -> Option<f32> {
        self.exposed()
            .iter()
            .map(|edge| edge.distance(p))
            .reduce(f32::min)
            .map(|d| if self.inside(p) { -d } else { d })
    }
}
impl Boundary {
    /// Use the combined hard field only in the interior.
    pub fn approximate_interior(&self, p: Vec2) -> Option<f32> {
        let exact = self.signed_distance(p)?;
        if exact >= 0. {
            return Some(exact);
        }
        let mut stack = Vec::new();
        for step in &self.program {
            let d = match *step {
                Instruction::Empty => None,
                Instruction::Disk(c, r) => Some(p.distance(c) - r),
                Instruction::Polygon(ref v) => crate::distance::polygon(p, v),
                Instruction::Apply(operation) => {
                    let b = stack.pop()?;
                    let a = stack.pop()?;
                    let join = crate::composition::Join {
                        operation,
                        ..Default::default()
                    };
                    let (a, b) = if operation == Boolean::Subtract {
                        (b, a)
                    } else {
                        (a, b)
                    };
                    join.combine(a, b).map(|s| s.distance)
                }
            };
            stack.push(d);
        }
        stack.pop().flatten()
    }
}
impl Boundary {
    /// Signed maximum distance to exposed contours in the current frame.
    pub fn maximum_distance(&self, p: Vec2) -> Option<f32> {
        let distance = self
            .exposed()
            .into_iter()
            .map(|edge| crate::Trace::from_span(edge, Affine2::IDENTITY).maximum_distance(p))
            .reduce(f32::min)?;
        Some(if self.inside(p) { -distance } else { distance })
    }
}

/// A nearest-point query whose requested precision cannot be guaranteed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrecisionError {
    /// This field has no certified variation bound.
    Unsupported,
    /// The query or error bound is invalid.
    Invalid,
    /// The search domain does not contain a verified closest point.
    Unresolved,
}
/// Witness and signed distance for a bounded field query.
#[derive(Clone, Copy, Debug)]
pub struct Projection {
    /// A point within tolerance of a zero crossing.
    pub point: Vec2,
    /// Distance from the sample, negative inside.
    pub distance: f32,
}
impl Shape {
    /// Look for the nearest contour within a square centered on the sample.
    pub fn refine_distance(
        &self,
        p: Vec2,
        edits: &[crate::modifiers::Modifier],
        radius: f32,
        tolerance: f32,
    ) -> Result<Projection, PrecisionError> {
        use crate::modifiers::Operation;
        use PrecisionError::*;
        if !p.is_finite()
            || !radius.is_finite()
            || !tolerance.is_finite()
            || radius <= 0.
            || tolerance <= 0.
        {
            return Err(Invalid);
        }
        // Restrict certification to base fields whose variation is bounded
        // by Euclidean displacement. Folding at a grid seam may be discontinuous.
        if !matches!(
            self,
            Shape::Circle(_)
                | Shape::Rectangle(..)
                | Shape::Polygon(_)
                | Shape::Ellipse(..)
                | Shape::Sweep(_)
                | Shape::Path(_)
                | Shape::Polyline(_)
        ) {
            return Err(Unsupported);
        }
        let mut reach = p.length() + core::f32::consts::SQRT_2 * radius;
        let mut bound = 1.;
        for edit in edits.iter().rev() {
            let (op, v) = edit.parameters();
            match op {
                Operation::Twist | Operation::Bend => bound *= 1. + v.x.abs() * reach,
                Operation::Wave => {
                    bound *= 1. + v.x.abs() * TAU / v.y;
                    reach += v.x.abs();
                }
                Operation::Grid
                | Operation::MirroredGrid
                | Operation::Row
                | Operation::Polar
                | Operation::Octants => return Err(Unsupported),
                _ => {}
            }
        }
        if !bound.is_finite() {
            return Err(Unresolved);
        }
        let field = |q: Vec2| {
            self.modified_distance(q.into(), edits)
                .filter(|x| x.is_finite())
                .ok_or(Unresolved)
        };
        let sample = field(p)?;
        if sample == 0. {
            return Ok(Projection {
                point: p,
                distance: 0.,
            });
        }
        let mut best = Projection {
            point: p,
            distance: f32::INFINITY,
        };
        let mut pending = vec![(p, radius)];
        let mut uncertain = f32::INFINITY;
        while let Some((mid, h)) = pending.pop() {
            let lower = ((p - mid).abs() - h).max(Vec2::ZERO).length();
            if lower >= best.distance - tolerance {
                continue;
            }
            let d = field(mid)?;
            if d.abs() > bound * (core::f32::consts::SQRT_2 * h + reach * f32::EPSILON * 8.) {
                continue;
            }
            if d == 0. || d.is_sign_negative() != sample.is_sign_negative() {
                // Keep a bracket; no monotonicity assumption is needed.
                let (mut a, mut b) = (p, mid);
                while a.distance(b) * bound > tolerance * 0.25 {
                    let c = a.lerp(b, 0.5);
                    if c == a || c == b {
                        return Err(Unresolved);
                    }
                    let v = field(c)?;
                    if v == 0. || v.is_sign_negative() != sample.is_sign_negative() {
                        b = c;
                    } else {
                        a = c;
                    }
                }
                let distance = p.distance(b);
                if distance < best.distance {
                    best = Projection { point: b, distance };
                }
            }
            if lower >= best.distance - tolerance {
                continue;
            }
            let half = 0.5 * h;
            if half * bound < tolerance / 32. || half <= mid.abs().max_element() * f32::EPSILON {
                uncertain = uncertain.min(lower);
                continue;
            }
            let mut children = [
                Vec2::ONE,
                Vec2::NEG_ONE,
                Vec2::new(1., -1.),
                Vec2::new(-1., 1.),
            ]
            .map(|s| mid + s * half);
            children.sort_by(|a, b| b.distance_squared(p).total_cmp(&a.distance_squared(p)));
            pending.extend(children.map(|center| (center, half)));
        }
        if best.distance > radius || best.distance > uncertain + tolerance {
            return Err(Unresolved);
        }
        best.distance *= sample.signum();
        Ok(best)
    }
}
