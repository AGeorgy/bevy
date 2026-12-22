//! Surface and silhouette effects.
use crate::SdfFill;
use bevy_ecs::prelude::*;
use bevy_sdf::{Fraction, Length};

/// Additive halo around a contour.
#[derive(Clone, Copy, Debug)]
pub struct Halo {
    /// Halo color and opacity.
    pub color: SdfFill,
    /// Reach in logical pixels.
    pub radius: Length,
    /// Linear intensity.
    pub intensity: Length,
}
/// Offset silhouette painted behind the surface.
#[derive(Clone, Copy, Debug)]
pub struct Shadow {
    offset: [f32; 2],
    /// Straight shadow color.
    pub color: SdfFill,
    /// Transition radius in logical pixels.
    pub softness: Length,
}
impl Shadow {
    /// Construct a complete shadow with finite local offset.
    pub fn new(offset: [f32; 2], color: SdfFill, softness: Length) -> Result<Self, &'static str> {
        if !offset.iter().all(|v| v.is_finite()) {
            return Err("Expected finite shadow offset");
        }
        Ok(Self {
            offset,
            color,
            softness,
        })
    }
    /// Local translation.
    pub fn offset(self) -> [f32; 2] {
        self.offset
    }
}
/// Independent appearance controls applied to a completed shape.
#[derive(Component, Default, Debug, Clone, Copy)]
pub struct SdfEffects {
    /// Surface grid overlay.
    pub grid: Option<Grid>,
    /// Local atmospheric tint.
    pub fog: Option<Fog>,
    /// Paint behind the silhouette.
    pub shadow: Option<Shadow>,
    /// Additional surface edge softness in logical pixels.
    pub blur: Length,
    /// Contour glow.
    pub glow: Option<Halo>,
    /// Bright-surface halo.
    pub bloom: Option<Halo>,
    /// Optional local lens.
    pub lens: Option<Lens>,
}
/// Local feathered softness mask.
#[derive(Clone, Copy, Debug)]
pub struct Lens {
    center: [f32; 2],
    radius: f32,
    /// Feather in logical pixels.
    pub feather: Length,
    /// Additional edge spread.
    pub softness: Length,
    /// Mask strength.
    pub strength: Fraction,
}
impl Lens {
    /// A positive radius is required even if the lens is disabled.
    pub fn new(
        center: [f32; 2],
        radius: f32,
        feather: Length,
        softness: Length,
    ) -> Result<Self, &'static str> {
        if radius <= 0. || !radius.is_finite() || !center.iter().all(|v| v.is_finite()) {
            return Err("Expected finite center and positive radius");
        }
        Ok(Self {
            center,
            radius,
            feather,
            softness,
            strength: 1_f32.try_into().unwrap(),
        })
    }
    /// Center, radius and feather.
    pub fn geometry(self) -> [f32; 4] {
        [
            self.center[0],
            self.center[1],
            self.radius,
            self.feather.get(),
        ]
    }
}

/// Optional local diagnostic grid over the shaded surface.
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    spacing: [f32; 2],
    phase: [f32; 2],
    width: f32,
    /// Line color and alpha.
    pub color: SdfFill,
}
impl Grid {
    /// Grid periods and width are local pixel lengths.
    pub fn new(
        spacing: [f32; 2],
        phase: [f32; 2],
        width: f32,
        color: SdfFill,
    ) -> Result<Self, &'static str> {
        if !spacing
            .iter()
            .all(|&x| x.is_finite() && x > 0. && x >= width)
            || !phase.iter().all(|v| v.is_finite())
            || !width.is_finite()
            || width < 0.
        {
            return Err("Expected finite grid coordinates and width within the shorter period");
        }
        Ok(Self {
            spacing,
            phase,
            width,
            color,
        })
    }
    /// Grid periods, shifts and stroke width.
    pub fn geometry(self) -> ([f32; 2], [f32; 2], f32) {
        (self.spacing, self.phase, self.width)
    }
}
/// Local distance fog with the same response curves as lighting.
#[derive(Clone, Copy, Debug)]
pub struct Fog {
    center: [f32; 2],
    range: f32,
    /// Color including maximum opacity.
    pub color: SdfFill,
    /// Attenuation of the unmodified surface.
    pub falloff: crate::Falloff,
}
impl Fog {
    /// Construct a fog field around a local origin.
    pub fn new(
        center: [f32; 2],
        range: f32,
        color: SdfFill,
        falloff: crate::Falloff,
    ) -> Result<Self, &'static str> {
        if !center.iter().all(|v| v.is_finite()) || !range.is_finite() || range <= 0. {
            return Err("Expected finite fog center and positive range");
        }
        Ok(Self {
            center,
            range,
            color,
            falloff,
        })
    }
    /// Origin and range in local units.
    pub fn geometry(self) -> [f32; 3] {
        [self.center[0], self.center[1], self.range]
    }
}

/// A row-major linear RGBA mask stretched over the node.
/// Red and green drive coordinate displacement, blue drives field displacement.
/// The midpoint 0.5 leaves displacement unchanged.
#[derive(Component, Clone, Debug)]
pub struct SdfMask {
    size: [u32; 2],
    texels: Vec<SdfFill>,
    /// Weight of the mask color and opacity on the finished surface.
    pub strength: Fraction,
    displacement: [f32; 3],
}
impl SdfMask {
    /// The dimensions must describe exactly the supplied texels.
    pub fn new(size: [u32; 2], texels: Vec<SdfFill>) -> Result<Self, &'static str> {
        if size.contains(&0)
            || size[0].checked_mul(size[1]).map(|n| n as usize) != Some(texels.len())
            || texels.iter().any(|t| {
                let c = t.color();
                [c.red, c.green, c.blue]
                    .iter()
                    .any(|x| !(0.0..=1.0).contains(x))
            })
        {
            return Err("Expected a complete normalized mask");
        }
        Ok(Self {
            size,
            texels,
            strength: Default::default(),
            displacement: [0.; 3],
        })
    }
    /// Replace all displacement amplitudes atomically.
    pub fn set_displacement(&mut self, values: [f32; 3]) -> Result<(), &'static str> {
        if !values.iter().all(|v| v.is_finite()) {
            return Err("Expected finite displacement");
        }
        self.displacement = values;
        Ok(())
    }
    /// Dimensions, texels and displacement amplitudes.
    pub fn data(&self) -> ([u32; 2], &[SdfFill], [f32; 3]) {
        (self.size, &self.texels, self.displacement)
    }
}
