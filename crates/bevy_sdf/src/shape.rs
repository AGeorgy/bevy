use crate::Length;

/// Validated geometry centered on the node.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// Disk with the given radius.
    Circle(Length),
    /// Axis-aligned box with full width and height.
    Rectangle(Length, Length),
}
impl Shape {
    /// Creates a disk. Zero radius is empty.
    pub fn circle(radius: f32) -> Result<Self, &'static str> {
        Ok(Self::Circle(radius.try_into()?))
    }
    /// Creates a rectangle. Zero spans are empty.
    pub fn rectangle(width: f32, height: f32) -> Result<Self, &'static str> {
        Ok(Self::Rectangle(width.try_into()?, height.try_into()?))
    }
    /// Signed local distance, negative inside. Empty shapes have no contour.
    pub fn distance(self, [x, y]: [f32; 2]) -> Option<f32> {
        match self {
            Self::Circle(r) if r.get() > 0. => Some(bevy_math::ops::hypot(x, y) - r.get()),
            Self::Rectangle(w, h) if w.get() > 0. && h.get() > 0. => {
                let dx = x.abs() - w.get() * 0.5;
                let dy = y.abs() - h.get() * 0.5;
                Some(bevy_math::ops::hypot(dx.max(0.), dy.max(0.)) + dx.max(dy).min(0.))
            }
            _ => None,
        }
    }
}
