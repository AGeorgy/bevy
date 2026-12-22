//! Field inspection in local coordinates.
use crate::Shape;
use bevy_math::Vec2;
impl Shape {
    /// Analytic gradient, absent at singularities and for unsupported fields.
    pub fn gradient(&self, p: [f32; 2]) -> Option<[f32; 2]> {
        let p = Vec2::from(p);
        let direction = match self {
            Self::Circle(r) if r.get() > 0. => p.try_normalize()?,
            Self::Rectangle(w, h) if w.get() > 0. && h.get() > 0. => {
                let q = p.abs() - 0.5 * Vec2::new(w.get(), h.get());
                if q.max_element() > 0. {
                    q.max(Vec2::ZERO).normalize() * p.signum()
                } else if q.x == q.y {
                    return None;
                } else if q.x > q.y && p.x != 0. {
                    Vec2::X * p.x.signum()
                } else if q.y > q.x && p.y != 0. {
                    Vec2::Y * p.y.signum()
                } else {
                    return None;
                }
            }
            _ => return None,
        };
        Some(direction.into())
    }
}
