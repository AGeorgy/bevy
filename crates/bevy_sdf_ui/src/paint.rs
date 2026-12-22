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

use bevy_sdf::{Length, ScreenPixels};

/// Position of the stroke relative to the contour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StrokeAlignment {
    /// Entirely inside the contour.
    Inner,
    /// Half the width on either side.
    #[default]
    Center,
    /// Entirely outside the contour.
    Outer,
}

/// Scale the artwork or measure perpendicular to the transformed contour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StrokeWidth {
    /// Shape-local logical pixels.
    Scaled(Length),
    /// Physical render pixels.
    Fixed(ScreenPixels),
}

/// Optional outline drawn over the shape's fill.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SdfStroke {
    /// Independent stroke paint.
    pub paint: SdfFill,
    /// Full thickness.
    pub width: StrokeWidth,
    /// Offset from the contour.
    pub alignment: StrokeAlignment,
}

impl Default for SdfStroke {
    fn default() -> Self {
        Self {
            paint: SdfFill(LinearRgba::BLACK),
            width: StrokeWidth::Scaled(Length::try_from(2.).unwrap()),
            alignment: StrokeAlignment::Center,
        }
    }
}

/// Edge transition width. A zero width selects a hard threshold.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SdfAntialias(pub ScreenPixels);

impl Default for SdfAntialias {
    fn default() -> Self {
        Self(ScreenPixels::try_from(1.).unwrap())
    }
}

impl SdfFill {
    /// Disable this coat without changing the underlying geometry.
    pub const NONE: Self = Self(LinearRgba::NONE);
}
