//! Connected paths and unbounded fields.
use crate::{Formula, Length, Primitive, Shape};
use alloc::sync::Arc;
use bevy_math::Vec2;

/// An open chain. Adjacent spans share one coverage calculation.
#[derive(Clone, Debug, PartialEq)]
pub struct Polyline {
    points: Arc<[Vec2]>,
    radius: Length,
}
impl Polyline {
    /// Vertices in trace order.
    pub fn points(&self) -> &[Vec2] {
        &self.points
    }
    /// Geometric radius before painting.
    pub fn radius(&self) -> f32 {
        self.radius.get()
    }
    pub(crate) fn distance(&self, p: Vec2) -> f32 {
        self.points
            .windows(2)
            .map(|w| crate::distance::segment(p, w[0], w[1]))
            .fold(f32::INFINITY, f32::min)
            - self.radius()
    }
}
impl Shape {
    /// Four-sided closed shape, in boundary order.
    pub fn quad(points: [[f32; 2]; 4]) -> Result<Self, &'static str> {
        Self::polygon(&points)
    }
    /// Open polyline, thickened by its geometric radius.
    pub fn polyline(points: &[[f32; 2]], radius: f32) -> Result<Self, &'static str> {
        if points.len() < 2 || !points.iter().flatten().all(|v| v.is_finite()) {
            return Err("Expected at least two finite vertices");
        }
        Ok(Self::Polyline(Polyline {
            points: points.iter().copied().map(Vec2::from).collect(),
            radius: radius.try_into()?,
        }))
    }
    /// Half-plane with a clockwise normal angle.
    pub fn half_plane(origin: [f32; 2], angle: f32) -> Result<Self, &'static str> {
        Self::planes(Formula::HalfPlane, origin, angle)
    }
    /// Intersection of two perpendicular half-planes.
    pub fn corner(origin: [f32; 2], angle: f32) -> Result<Self, &'static str> {
        Self::planes(Formula::Corner, origin, angle)
    }
    fn planes(kind: Formula, origin: [f32; 2], angle: f32) -> Result<Self, &'static str> {
        let axis = Vec2::from_angle(angle);
        Primitive::build(kind, [origin[0], origin[1], axis.x, axis.y], [0.; 4])
    }
}
impl Shape {
    /// Trace a cubic with a specified local flatness tolerance.
    pub fn cubic(points: [[f32; 2]; 4], tolerance: f32) -> Result<Self, &'static str> {
        if !tolerance.is_finite()
            || tolerance <= 0.
            || !points.iter().flatten().all(|v| v.is_finite())
        {
            return Err("Expected finite controls and a positive tolerance");
        }
        let mut pending = vec![points.map(Vec2::from)];
        let mut trace = vec![points[0]];
        while let Some([a, b, c, d]) = pending.pop() {
            // The curve is contained in the convex hull of these four
            // points. Both interior controls must lie in the chord capsule.
            let error = crate::distance::segment(b, a, d).max(crate::distance::segment(c, a, d));
            if error <= tolerance {
                trace.push(d.to_array());
                continue;
            }
            let mid = |u: Vec2, v: Vec2| u * 0.5 + v * 0.5;
            let (ab, bc, cd) = (mid(a, b), mid(b, c), mid(c, d));
            let (abc, bcd) = (mid(ab, bc), mid(bc, cd));
            let q = mid(abc, bcd);
            if [a, ab, abc, q] == [a, b, c, d]
                || [q, bcd, cd, d] == [a, b, c, d]
                || !error.is_finite()
            {
                return Err("Cubic flatness exceeds available precision");
            }
            pending.extend([[q, bcd, cd, d], [a, ab, abc, q]]);
        }
        Self::polyline(&trace, 0.)
    }
}
