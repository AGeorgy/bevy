use crate::distance;
use crate::{Length, RingSize};
use alloc::sync::Arc;
use bevy_math::{ops, Vec2};
use core::f32::consts::{PI, TAU};

type Point = [f32; 2];
type Build = Result<Shape, &'static str>;

/// Validated geometry centered on the node.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    /// Disk with the given radius.
    Circle(Length),
    /// Axis-aligned box with full width and height.
    Rectangle(Length, Length),
    /// Horizontal and vertical radii.
    Ellipse(Length, Length),
    /// Per-corner circular arcs.
    RoundedBox(RoundedBox),
    /// An implicit closed contour, including triangles and regular stars.
    Polygon(Polygon),
    /// Circular sector, ring or round-ended arc.
    Sweep(Sweep),
    /// Open path or a path with explicit geometric thickness.
    Path(Path),
    /// A validated analytic field.
    Primitive(crate::Primitive),
    /// A connected, open sequence of line segments.
    Polyline(crate::Polyline),
}

/// Rounded box with validated adjacent radii.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoundedBox {
    size: Vec2,
    radii: [f32; 4],
    profile: crate::CornerProfile,
}
impl RoundedBox {
    /// Selected corner curve.
    pub fn profile(self) -> crate::CornerProfile {
        self.profile
    }
    /// Full dimensions.
    pub fn size(self) -> Vec2 {
        self.size
    }
    /// Clockwise starting at the top left.
    pub fn radii(self) -> [f32; 4] {
        self.radii
    }
}

/// Implicitly closed even-odd polygon.
#[derive(Debug, Clone, PartialEq)]
pub struct Polygon(Arc<[Vec2]>);
impl Polygon {
    /// Returns true if there is no non-collinear triple of vertices.
    pub fn is_collinear(&self) -> bool {
        let start = self.0[0];
        let Some(&next) = self.0.iter().find(|&&point| point != start) else {
            return true;
        };
        self.0
            .iter()
            .all(|&point| (next - start).perp_dot(point - start) == 0.)
    }
    /// Vertices in authored order.
    pub fn vertices(&self) -> &[Vec2] {
        &self.0
    }
}

/// A band with either radial cuts or round end caps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sweep {
    radius: f32,
    width: f32,
    start: f32,
    angle: f32,
    round: bool,
}
impl Sweep {
    /// Centerline radius for arcs or outer radius for rings and pies.
    pub fn radius(self) -> f32 {
        self.radius
    }
    /// Full band thickness.
    pub fn width(self) -> f32 {
        self.width
    }
    /// Starting direction in radians.
    pub fn start(self) -> f32 {
        self.start
    }
    /// Clockwise radians including a possible full turn.
    pub fn angle(self) -> f32 {
        self.angle
    }
    /// True for arcs.
    pub fn round(self) -> bool {
        self.round
    }
}

/// A traced path, optionally thickened before Boolean evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Path {
    a: Vec2,
    b: Vec2,
    radius: f32,
    kind: PathKind,
}
/// Read-only path parameters. Only validated paths can become shapes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathKind {
    /// Straight trace.
    Line,
    /// Dash, gap and phase in local pixels.
    Dashed(f32, f32, f32),
    /// Control point.
    Quadratic(Vec2),
}
impl Path {
    /// Start and end.
    pub fn endpoints(self) -> [Vec2; 2] {
        [self.a, self.b]
    }
    /// Radius independent of the paint stroke.
    pub fn radius(self) -> f32 {
        self.radius
    }
    /// Trace definition.
    pub fn kind(self) -> PathKind {
        self.kind
    }
}

fn point(p: Point) -> Result<Vec2, &'static str> {
    let p = Vec2::from(p);
    p.is_finite()
        .then_some(p)
        .ok_or("Expected finite coordinates")
}

impl Shape {
    /// Creates a disk. Zero radius is empty.
    pub fn circle(radius: f32) -> Build {
        Ok(Self::Circle(radius.try_into()?))
    }
    /// Creates a rectangle. Zero spans are empty.
    pub fn rectangle(width: f32, height: f32) -> Build {
        Ok(Self::Rectangle(width.try_into()?, height.try_into()?))
    }
    /// Creates an ellipse from its two radii.
    pub fn ellipse(x: f32, y: f32) -> Build {
        Ok(Self::Ellipse(x.try_into()?, y.try_into()?))
    }
    /// Circular corners in clockwise order from the top left.
    pub fn rounded_box(w: f32, h: f32, radii: [f32; 4]) -> Build {
        Self::profiled_box(w, h, radii, crate::CornerProfile::Circular)
    }
    /// Setbacks are clockwise from the top left and measured along each edge.
    pub fn profiled_box(w: f32, h: f32, radii: [f32; 4], profile: crate::CornerProfile) -> Build {
        Length::try_from(w)?;
        Length::try_from(h)?;
        for (i, side) in [w, h, w, h].into_iter().enumerate() {
            Length::try_from(radii[i])?;
            if radii[i] + radii[(i + 1) % 4] > side {
                return Err("Adjacent radii exceed the shared side");
            }
        }
        Ok(Self::RoundedBox(RoundedBox {
            size: Vec2::new(w, h),
            radii,
            profile,
        }))
    }
    /// Closed polygon using the even-odd fill rule.
    pub fn polygon(vertices: &[Point]) -> Build {
        if vertices.len() < 3 {
            return Err("Expected at least three vertices");
        }
        let points = vertices
            .iter()
            .copied()
            .map(point)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self::Polygon(Polygon(points.into())))
    }
    /// Triangle in either winding.
    pub fn triangle(v: [Point; 3]) -> Build {
        Self::polygon(&v)
    }
    /// Alternating outer and inner radii, first tip along positive x.
    pub fn star(tips: u32, outer: f32, inner: f32) -> Build {
        if tips < 3 || inner > outer {
            return Err("Expected at least three tips and inner radius <= outer radius");
        }
        Length::try_from(outer)?;
        Length::try_from(inner)?;
        if inner == 0. {
            return Self::circle(0.);
        }
        let mut v = Vec::new();
        let count = tips as usize * 2;
        v.try_reserve_exact(count)
            .map_err(|_| "Too many star vertices")?;
        for i in 0..count {
            let r = if i % 2 == 0 { outer } else { inner };
            v.push(Vec2::from_angle(PI * i as f32 / tips as f32) * r);
        }
        Ok(Self::Polygon(Polygon(v.into())))
    }
    fn sweep(radius: f32, width: f32, start: f32, angle: f32, round: bool) -> Build {
        Length::try_from(radius)?;
        Length::try_from(width)?;
        if !start.is_finite() || !(0.0..=TAU).contains(&angle) {
            return Err("Expected a finite start and sweep in [0, 2π]");
        }
        Ok(Self::Sweep(Sweep {
            radius,
            width,
            start: ops::rem_euclid(start, TAU),
            angle,
            round,
        }))
    }
    /// Band with radial end cuts, measured inward from the outer radius.
    pub fn ring(radius: f32, width: f32, start: f32, angle: f32) -> Build {
        RingSize::new(radius, width)?;
        Self::sweep(radius, width, start, angle, false)
    }
    /// Sector with clockwise sweep in radians.
    pub fn pie(radius: f32, start: f32, angle: f32) -> Build {
        Self::ring(radius, radius, start, angle)
    }
    /// Round-ended band with a centerline radius and full width.
    pub fn arc(radius: f32, width: f32, start: f32, angle: f32) -> Build {
        Self::sweep(radius, width, start, angle, true)
    }
    fn path(a: Point, b: Point, radius: f32, kind: PathKind) -> Build {
        Length::try_from(radius)?;
        Ok(Self::Path(Path {
            a: point(a)?,
            b: point(b)?,
            radius,
            kind,
        }))
    }
    /// Equal-radius capsule. Zero radius has no area.
    pub fn capsule(a: Point, b: Point, radius: f32) -> Build {
        let path = Self::segment(a, b, radius)?;
        if radius == 0. {
            Self::circle(0.)
        } else {
            Ok(path)
        }
    }
    /// Segment with an optional geometric radius. Zero keeps a strokeable trace.
    pub fn segment(a: Point, b: Point, radius: f32) -> Build {
        Self::path(a, b, radius, PathKind::Line)
    }
    /// A positive phase advances dashes toward the endpoint.
    pub fn dashed(a: Point, b: Point, dash: f32, gap: f32, phase: f32, radius: f32) -> Build {
        Length::try_from(gap)?;
        let period = dash + gap;
        if dash <= 0. || !period.is_finite() || !phase.is_finite() {
            return Err("Expected positive dash and finite period and phase");
        }
        if gap == 0. {
            return Self::segment(a, b, radius);
        }
        Self::path(
            a,
            b,
            radius,
            PathKind::Dashed(dash, gap, ops::rem_euclid(phase, period)),
        )
    }
    /// Quadratic Bézier trace with round endpoints.
    pub fn quadratic(a: Point, control: Point, b: Point, radius: f32) -> Build {
        Self::path(a, b, radius, PathKind::Quadratic(point(control)?))
    }

    /// True for a trace with no Boolean area.
    pub fn is_open(&self) -> bool {
        matches!(self,Self::Polyline(line) if line.radius()==0.)
            || matches!(self, Self::Path(path) if path.radius==0.)
            || matches!(self,Self::Primitive(p) if p.is_open())
    }

    /// Distance to a contour or an unsigned open trace. Empty shapes have no contour.
    pub fn distance(&self, point: Point) -> Option<f32> {
        let p = Vec2::from(point);
        match self {
            Self::Circle(r) if r.get() > 0. => Some(p.length() - r.get()),
            Self::Rectangle(w, h) if w.get() > 0. && h.get() > 0. => {
                let q = p.abs() - Vec2::new(w.get(), h.get()) * 0.5;
                Some(q.max(Vec2::ZERO).length() + q.max_element().min(0.))
            }
            Self::Ellipse(x, y) if x.get() > 0. && y.get() > 0. => {
                Some(distance::ellipse(p, Vec2::new(x.get(), y.get())))
            }
            Self::RoundedBox(r) if r.size.min_element() > 0. => Some(distance::rounded(p, *r)),
            Self::Polygon(v) if !v.is_collinear() => distance::polygon(p, v.vertices()),
            Self::Sweep(s) => distance::sweep(p, *s),
            Self::Polyline(line) => Some(line.distance(p)),
            Self::Primitive(s) => Some(s.distance(p)),
            Self::Path(path) => distance::path(p, *path),
            _ => None,
        }
    }
}
