//! Gradient authoring in node-local logical pixels.
use crate::SdfFill;
use bevy_ecs::prelude::*;
use bevy_sdf::Fraction;
use bevy_ui::InterpolationColorSpace;

/// Size of a radial ramp.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Extent {
    /// Nearest corner, matching Bevy UI.
    #[default]
    ClosestCorner,
    /// Farthest corner.
    FarthestCorner,
    /// Nearest side.
    ClosestSide,
    /// Farthest side.
    FarthestSide,
    /// Explicit local radii.
    Ellipse([f32; 2]),
}
/// Positions of centers are relative to the node's top left, in fractions of its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ramp {
    /// Clockwise angle from the top in radians.
    Linear(f32),
    /// Elliptical or circular gradient.
    Radial {
        /// Normalized center.
        center: [f32; 2],
        /// Size policy.
        extent: Extent,
    },
    /// Clockwise sweep from the top.
    Conic {
        /// Normalized center.
        center: [f32; 2],
        /// Starting angle in radians.
        start: f32,
    },
    /// Signed local distances for the first and last stops.
    Distance(f32, f32),
    /// Clockwise normal direction from positive X.
    Direction,
}
/// Position along the selected ramp.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum StopPosition {
    /// Distributed evenly between adjacent explicit positions.
    #[default]
    Auto,
    /// Fraction of ramp length.
    Fraction(f32),
    /// Local units or radians on an angular ramp.
    Absolute(f32),
}
/// A color and its interpolation midpoint, measured toward the following stop.
#[derive(Clone, Copy, Debug)]
pub struct Stop {
    /// Straight linear color before conversion into the selected color space.
    pub color: SdfFill,
    /// Stop coordinate.
    pub position: StopPosition,
    /// Position of half the color transition.
    pub hint: Fraction,
}
impl Stop {
    /// Automatically distributed color.
    pub fn auto(color: SdfFill) -> Self {
        Self {
            color,
            position: StopPosition::Auto,
            hint: 0.5_f32.try_into().unwrap(),
        }
    }
}
/// A complete gradient. Replace it atomically to edit its geometry or stops.
#[derive(Clone, Debug)]
pub struct SdfGradient {
    ramp: Ramp,
    stops: Vec<Stop>,
    /// Interpolation is independent of Boolean paint mixing.
    pub space: InterpolationColorSpace,
}
impl SdfGradient {
    /// Validate the complete ramp before assignment.
    pub fn new(ramp: Ramp, stops: Vec<Stop>) -> Result<Self, &'static str> {
        let finite = |v: [f32; 2]| v.into_iter().all(f32::is_finite);
        let valid = match ramp {
            Ramp::Linear(a) => a.is_finite(),
            Ramp::Radial { center, extent } => {
                finite(center)
                    && match extent {
                        Extent::Ellipse(r) => finite(r) && r[0] > 0. && r[1] > 0.,
                        _ => true,
                    }
            }
            Ramp::Conic { center, start } => finite(center) && start.is_finite(),
            Ramp::Distance(a, b) => a.is_finite() && b.is_finite() && a != b,
            Ramp::Direction => true,
        };
        if !valid {
            return Err("Invalid gradient axis or extent");
        }
        if stops.is_empty()
            || stops.iter().any(|stop| match stop.position {
                StopPosition::Auto => false,
                StopPosition::Absolute(v) | StopPosition::Fraction(v) => !v.is_finite(),
            })
        {
            return Err("Expected at least one stop and finite positions");
        }
        Ok(Self {
            ramp,
            stops,
            space: Default::default(),
        })
    }
    /// Ramp geometry.
    pub fn ramp(&self) -> Ramp {
        self.ramp
    }
    /// Resolved positions, relative to the length of the ramp.
    pub fn resolved(&self, length: f32) -> Vec<(f32, Stop)> {
        let mut result: Vec<_> = self
            .stops
            .iter()
            .map(|&stop| {
                let x = match stop.position {
                    StopPosition::Auto => f32::NAN,
                    StopPosition::Fraction(x) => x,
                    StopPosition::Absolute(x) => x / length.max(f32::EPSILON),
                };
                (x, stop)
            })
            .collect();
        let last = result.len() - 1;
        if result[0].0.is_nan() {
            result[0].0 = 0.;
        }
        if result[last].0.is_nan() {
            result[last].0 = 1.;
        }
        let mut start = 0;
        for end in 1..=last {
            if result[end].0.is_nan() {
                continue;
            }
            let a = result[start].0;
            let b = result[end].0.max(a);
            result[end].0 = b;
            for (i, entry) in result[start + 1..end].iter_mut().enumerate() {
                entry.0 = a + (b - a) * ((i + 1) as f32 / (end - start) as f32);
            }
            start = end;
        }
        result
    }
}
/// Independent overrides for the two coats.
#[derive(Component, Default, Clone, Debug)]
pub struct SdfGradients {
    /// Replaces the solid fill.
    pub fill: Option<SdfGradient>,
    /// Replaces the stroke paint while preserving width and alignment.
    pub stroke: Option<SdfGradient>,
}

impl TryFrom<bevy_ui::ColorStop> for Stop {
    type Error = &'static str;
    fn try_from(value: bevy_ui::ColorStop) -> Result<Self, Self::Error> {
        let position = match value.point {
            bevy_ui::Val::Auto => StopPosition::Auto,
            bevy_ui::Val::Percent(p) if p.is_finite() => StopPosition::Fraction(p / 100.),
            bevy_ui::Val::Px(x) if x.is_finite() => StopPosition::Absolute(x),
            _ => return Err("Expected auto, finite percentage or local pixel position"),
        };
        Ok(Self {
            position,
            hint: value.hint.try_into()?,
            color: SdfFill::solid(value.color.to_linear())?,
        })
    }
}
impl TryFrom<bevy_ui::AngularColorStop> for Stop {
    type Error = &'static str;
    fn try_from(value: bevy_ui::AngularColorStop) -> Result<Self, Self::Error> {
        if value.angle.is_some_and(|x| !x.is_finite()) {
            return Err("Expected a finite angle");
        }
        Ok(Self {
            position: value
                .angle
                .map_or(StopPosition::Auto, StopPosition::Absolute),
            hint: value.hint.try_into()?,
            color: SdfFill::solid(value.color.to_linear())?,
        })
    }
}
