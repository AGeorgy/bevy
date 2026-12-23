use crate::{SdfFill, SdfNode};
use bevy_ecs::prelude::*;
use bevy_sdf::Shape;

/// Local geometry. The node's entity supplies identity and its layout supplies placement.
#[derive(Component, Clone, Debug, PartialEq)]
#[require(SdfNode, SdfFill)]
pub struct SdfShape(pub Shape);

/// Geometry transformations, in the order they apply to the shape.
#[derive(Component, Default, Debug, Clone, PartialEq)]
pub struct SdfModifiers(pub Vec<bevy_sdf::modifiers::Modifier>);

/// Resolve a compact domain or explicitly placed copies into one field before applying paint.
#[derive(Component, Default, Clone, Debug)]
pub struct SdfCopies(pub bevy_sdf::modifiers::Repetition);

/// Replace a shape's paint with a diagnostic display in its node rectangle.
#[derive(Clone, Copy, Debug, Component, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum SdfInspection {
    /// Ordinary paint.
    #[default]
    Paint,
    /// Signed local distance, mapping −16 to 16 to black through white.
    Distance,
    /// Screen-axis maximum distance, mapping −16 to 16 pixels to black through white.
    Maximum,
    /// Normal direction. Magenta indicates an undefined direction.
    Direction,
    /// Local derivative magnitude, or target-frame magnitude for compounds.
    Magnitude,
    /// Ten-unit contour intervals.
    Bands,
    /// Geometric and painted bounds.
    Bounds,
    /// Nearest contour at the selected point.
    Probe,
}

/// Optional local sample point for the distance probe overlay.
#[derive(Clone, Copy, Debug, Component)]
pub struct SdfProbe(bevy_math::Vec2);
impl SdfProbe {
    /// Place the probe in local logical pixels.
    pub fn new(point: bevy_math::Vec2) -> Option<Self> {
        point.is_finite().then_some(Self(point))
    }
    /// Sample position.
    pub fn position(self) -> bevy_math::Vec2 {
        self.0
    }
}
