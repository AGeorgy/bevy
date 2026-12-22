//! Light attenuation in shape space.
/// Distance response for a local light.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Falloff {
    /// Linear to zero at range.
    Linear,
    /// Square the linear response.
    #[default]
    Squared,
    /// Unbounded with finite intensity at the source.
    Inverse,
}
impl Falloff {
    /// Relative intensity at a normalized distance.
    pub fn intensity(self, d: f32) -> f32 {
        let d = d.max(0.);
        let factor = (1. - d).max(0.);
        match self {
            Self::Linear => factor,
            Self::Squared => factor * factor,
            Self::Inverse => 1. / (1. + d),
        }
    }
}

use crate::SdfFill;
use bevy_ecs::prelude::*;

/// Local point or disk emitter. Ambient emitters have no attenuation.
#[derive(Clone, Copy, Debug)]
pub struct SdfLight {
    color: SdfFill,
    intensity: f32,
    center: [f32; 2],
    radius: f32,
    range: f32,
    /// Response outside the source.
    pub falloff: Falloff,
}
impl SdfLight {
    /// Uniform illumination.
    pub fn ambient(color: SdfFill, intensity: f32) -> Result<Self, &'static str> {
        if !intensity.is_finite() || intensity < 0. {
            return Err("Expected nonnegative finite intensity");
        }
        Ok(Self {
            color,
            intensity,
            center: [0.; 2],
            radius: 0.,
            range: 0.,
            falloff: Falloff::default(),
        })
    }
    /// A zero radius creates a point light.
    pub fn disk(
        color: SdfFill,
        intensity: f32,
        center: [f32; 2],
        radius: f32,
        range: f32,
        falloff: Falloff,
    ) -> Result<Self, &'static str> {
        if !center.iter().all(|v| v.is_finite())
            || !radius.is_finite()
            || radius < 0.
            || !range.is_finite()
            || range <= 0.
        {
            return Err("Expected a finite light position, nonnegative radius and positive range");
        }
        Ok(Self {
            center,
            radius,
            range,
            falloff,
            ..Self::ambient(color, intensity)?
        })
    }
    /// Local center, source radius and range. Ambient range is zero.
    pub fn geometry(self) -> [f32; 4] {
        [self.center[0], self.center[1], self.radius, self.range]
    }
    /// Incident linear RGB before attenuation.
    pub fn radiance(self) -> [f32; 3] {
        let c = self.color.color();
        [c.red, c.green, c.blue].map(|v| v * self.intensity * c.alpha)
    }
}
/// Combination of independent light contributions.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum LightBlend {
    /// Sum all contributions before modulation.
    #[default]
    Add,
    /// Keep the strongest contribution per channel.
    Maximum,
}
/// Lights affecting the finished shape. Removing the component restores unlit paint.
#[derive(Component, Clone, Debug, Default)]
pub struct SdfLighting {
    /// Ordered sources.
    pub lights: Vec<SdfLight>,
    /// How incident light is accumulated.
    pub blend: LightBlend,
}

/// Circular occluder in the receiver's local frame, including offscreen positions.
#[derive(Clone, Copy, Debug)]
pub struct Blocker([f32; 3]);
impl Blocker {
    /// Specify a center and nonzero geometric radius.
    pub fn disk(center: [f32; 2], radius: f32) -> Result<Self, &'static str> {
        if !radius.is_finite() || radius <= 0. || !center.iter().all(|v| v.is_finite()) {
            return Err("Expected finite center and positive radius");
        }
        Ok(Self([center[0], center[1], radius]))
    }
    /// Center followed by radius.
    pub fn geometry(self) -> [f32; 3] {
        self.0
    }
}

/// Optional local blockers for direct and ambient illumination.
#[derive(Component, Default, Clone, Debug)]
pub struct SdfOcclusion {
    /// Geometry used to test visibility.
    pub blockers: Vec<Blocker>,
    /// Source softness, zero for a hard shadow.
    pub softness: bevy_sdf::Length,
    /// Reach of local ambient occlusion, zero disables it.
    pub ambient_radius: bevy_sdf::Length,
    /// Maximum loss of ambient light.
    pub strength: bevy_sdf::Fraction,
}

/// Comparison modes for local light evaluation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Component)]
pub enum LightMode {
    /// Modulate the surface with each contribution.
    #[default]
    Direct,
    /// Sum illumination before multiplying by surface color.
    Accumulated,
    /// Accumulate consecutive groups of lights separately.
    Grouped(core::num::NonZeroU32),
}
impl LightMode {
    /// Number of nonempty batches for the authored light count.
    pub fn groups(self, count: u32) -> u32 {
        match self {
            Self::Direct => count,
            Self::Accumulated => count.min(1),
            Self::Grouped(n) => n.get().min(count),
        }
    }
}
