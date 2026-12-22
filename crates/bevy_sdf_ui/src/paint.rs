use bevy_color::LinearRgba;
use bevy_ecs::prelude::*;

/// Straight linear color, premultiplied only when composited.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SdfFill(LinearRgba);

impl SdfFill {
    /// Constructs a solid fill with finite channels and unit opacity.
    pub fn solid(color: LinearRgba) -> Result<Self, &'static str> {
        if ![color.red, color.green, color.blue]
            .into_iter()
            .all(f32::is_finite)
            || !(0.0..=1.0).contains(&color.alpha)
        {
            return Err("Expected finite linear color with opacity in [0,1]");
        }
        Ok(Self(color))
    }
    /// Current color, including opacity.
    pub fn color(&self) -> LinearRgba {
        self.0
    }
}
impl Default for SdfFill {
    fn default() -> Self {
        Self(LinearRgba::WHITE)
    }
}
