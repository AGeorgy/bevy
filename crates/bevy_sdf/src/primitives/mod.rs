//! Additional analytic geometry. Construction validates coupled parameters.
use crate::{Length, Shape};
use bevy_math::{ops, Vec2, Vec4};
mod boxes;
mod curves;
mod radial;
pub use boxes::CornerProfile;
type Build = Result<Shape, &'static str>;

/// A validated field with a fixed set of scalar parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Primitive {
    kind: Formula,
    data: Vec4,
    extra: Vec4,
}

/// Field family. Discriminants are shared with the WESL field dispatcher.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u32)]
#[expect(
    missing_docs,
    reason = "Each named formula is documented at its checked constructor."
)]
pub enum Formula {
    UnevenCapsule = 15,
    CutDisk,
    Horseshoe,
    Vesica,
    Moon,
    CircleCross,
    Egg,
    Heart,
    Cross,
    RoundedX,
    Parabola,
    BlobbyCross,
    Tunnel,
    QuadraticCircle,
    Hyperbola,
    CoolS,
    CircleWave,
    HalfPlane,
    Corner,
}
impl Primitive {
    pub(crate) fn build(kind: Formula, data: [f32; 4], extra: [f32; 4]) -> Build {
        if !data.iter().chain(&extra).all(|x| x.is_finite()) {
            return Err("Expected finite geometry parameters");
        }
        Ok(Shape::Primitive(Self {
            kind,
            data: data.into(),
            extra: extra.into(),
        }))
    }
    /// Formula and local coefficients for GPU evaluation.
    pub fn parameters(self) -> (Formula, Vec4, Vec4) {
        (self.kind, self.data, self.extra)
    }
    pub(crate) fn is_open(self) -> bool {
        matches!(
            self.kind,
            Formula::Parabola | Formula::Hyperbola | Formula::CircleWave
        )
    }
}
fn lengths(v: &[f32]) -> Result<(), &'static str> {
    for &x in v {
        Length::try_from(x)?;
    }
    Ok(())
}
pub use radial::PolygonRadius;
