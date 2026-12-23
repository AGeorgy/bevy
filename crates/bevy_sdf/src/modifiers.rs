//! Geometry edits evaluated in authored order.
use crate::Shape;
use bevy_math::{ops, Rot2, Vec2, Vec4};
use core::f32::consts::TAU;
/// Validated input for an ordered domain or range operation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Modifier {
    kind: Operation,
    data: Vec4,
}
/// Coordinate transforms are evaluated from the outside in, then range edits
/// are evaluated in the opposite direction.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u32)]
pub enum Operation {
    /// Increase the field's occupied area.
    Offset,
    /// Band around the existing zero contour.
    Shell,
    /// Equally spaced distance bands.
    Bands,
    /// Reflection around a line through the origin.
    Mirror,
    /// Displacement along Y.
    Wave,
    /// Rotation proportional to radial distance.
    Twist,
    /// Rotation proportional to X.
    Bend,
    /// Centered repeating cells.
    Grid,
    /// Angular fold into a wedge.
    Polar,
    /// Repeat along the horizontal axis.
    Row,
    /// Fold to the first octant.
    Octants,
    /// Alternating reflection on both axes.
    MirroredGrid,
    /// Rotate about the origin.
    Rotation,
}
type Build = Result<Modifier, &'static str>;
impl Modifier {
    fn new(kind: Operation, data: [f32; 4]) -> Build {
        let [a, b, _, _] = data;
        let valid = match kind {
            Operation::Shell => a >= 0.,
            Operation::Bands => a > 0. && b >= 0. && b <= 0.5 * a,
            Operation::Wave => b > 0.,
            Operation::Grid | Operation::MirroredGrid => a > 0. && b > 0.,
            Operation::Row => a > 0.,
            Operation::Polar => a >= 1.,
            _ => true,
        };
        if valid && data.iter().all(|v| v.is_finite()) {
            Ok(Self {
                kind,
                data: data.into(),
            })
        } else {
            Err("Expected finite parameters")
        }
    }
    /// Expand by a signed local distance.
    pub fn offset(x: f32) -> Build {
        Self::new(Operation::Offset, [x, 0., 0., 0.])
    }
    /// Shell half-thickness.
    pub fn shell(x: f32) -> Build {
        Self::new(Operation::Shell, [x, 0., 0., 0.])
    }
    /// Repeated contour bands.
    pub fn bands(period: f32, half: f32, phase: f32) -> Build {
        Self::new(Operation::Bands, [period, half, phase, 0.])
    }
    /// Mirror about the given axis angle.
    pub fn mirror(angle: f32) -> Build {
        Self::new(Operation::Mirror, [angle, 0., 0., 0.])
    }
    /// A vertical wave with wavelength measured along X.
    pub fn wave(amplitude: f32, wavelength: f32, phase: f32) -> Build {
        Self::new(Operation::Wave, [amplitude, wavelength, phase, 0.])
    }
    /// Twist about the origin in radians per pixel.
    pub fn twist(rate: f32) -> Build {
        Self::new(Operation::Twist, [rate, 0., 0., 0.])
    }
    /// Bend by rotating the sample proportional to its X coordinate.
    pub fn bend(rate: f32) -> Build {
        Self::new(Operation::Bend, [rate, 0., 0., 0.])
    }
    /// Infinite identical grid with centered cells.
    pub fn grid(pitch: [f32; 2], origin: [f32; 2]) -> Build {
        Self::new(Operation::Grid, [pitch[0], pitch[1], origin[0], origin[1]])
    }
    /// Radial copies around the origin.
    pub fn polar(count: u32, start: f32) -> Build {
        Self::new(Operation::Polar, [count as f32, start, 0., 0.])
    }
    /// Operation identifier and checked scalar inputs.
    pub fn parameters(self) -> (Operation, Vec4) {
        (self.kind, self.data)
    }
}
impl Shape {
    /// Evaluate an ordered list of range and coordinate transformations.
    pub fn modified_distance(&self, p: [f32; 2], changes: &[Modifier]) -> Option<f32> {
        let mut p = Vec2::from(p);
        for &m in changes.iter().rev() {
            let (op, v) = m.parameters();
            match op {
                Operation::Mirror => {
                    let n = Vec2::from_angle(v.x).perp();
                    p -= 2. * p.dot(n).min(0.) * n;
                }
                Operation::Wave => p.y -= v.x * ops::sin(TAU * p.x / v.y + v.z),
                Operation::Twist => p = Rot2::radians(-v.x * p.length()) * p,
                Operation::Bend => p = Rot2::radians(-v.x * p.x) * p,
                Operation::Rotation => p = Rot2::radians(-v.x) * p,
                Operation::Octants => {
                    let q = p.abs();
                    p = Vec2::new(q.max_element(), q.min_element());
                }
                Operation::Row => {
                    let x = p.x - v.y;
                    let index = ops::floor(x / v.x + 0.5);
                    p.x = x - v.x * if v.z == 0. { index } else { index.max(0.) };
                }
                Operation::Grid | Operation::MirroredGrid => {
                    let pitch = Vec2::new(v.x, v.y);
                    p -= Vec2::new(v.z, v.w);
                    let cell = (p / pitch + 0.5).floor();
                    p -= pitch * cell;
                    if op == Operation::MirroredGrid {
                        if cell.x % 2. != 0. {
                            p.x = -p.x;
                        }
                        if cell.y % 2. != 0. {
                            p.y = -p.y;
                        }
                    }
                }
                Operation::Polar => {
                    let step = TAU / v.x;
                    let turn = ops::floor((ops::atan2(p.y, p.x) - v.y) / step + 0.5);
                    p = Rot2::radians(-v.y - step * turn) * p;
                }
                _ => {}
            }
        }
        let mut d = self.distance(p.into())?;
        for &m in changes {
            let (op, v) = m.parameters();
            match op {
                Operation::Offset => d -= v.x,
                Operation::Shell if v.x == 0. => return None,
                Operation::Shell => d = d.abs() - v.x,
                Operation::Bands if v.y == 0. => return None,
                Operation::Bands => {
                    d = (ops::rem_euclid(d - v.z + v.x * 0.5, v.x) - v.x * 0.5).abs() - v.y;
                }
                _ => {}
            }
        }
        Some(d)
    }
}

/// Placement of a repeated instance, relative to the source origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CopyTransform {
    inverse: bevy_math::Affine2,
    scale: f32,
}
impl CopyTransform {
    /// A uniform scale preserves Euclidean distance after rescaling the field.
    pub fn new(
        offset: [f32; 2],
        rotation: f32,
        scale: f32,
        reflected: bool,
    ) -> Result<Self, &'static str> {
        let offset = Vec2::from(offset);
        if !offset.is_finite() || !rotation.is_finite() || scale <= 0. || !scale.is_finite() {
            return Err("Expected finite transform with positive scale");
        }
        let size = Vec2::new(if reflected { -scale } else { scale }, scale);
        let inverse =
            bevy_math::Affine2::from_scale_angle_translation(size, rotation, offset).inverse();
        if !inverse.is_finite() {
            return Err("Copy transform exceeds precision");
        }
        Ok(Self { inverse, scale })
    }
    /// Inverse mapping and distance multiplier.
    pub fn parameters(self) -> (bevy_math::Affine2, f32) {
        (self.inverse, self.scale)
    }
}

mod repetition;
pub use repetition::{Layout, Repetition};
impl Modifier {
    /// Repeat along X, optionally retaining only nonnegative cell indices.
    pub fn row(pitch: f32, origin: f32, one_sided: bool) -> Build {
        Self::new(
            Operation::Row,
            [pitch, origin, if one_sided { 1. } else { 0. }, 0.],
        )
    }
    /// Fold the plane into the first 45-degree wedge.
    pub fn octants() -> Self {
        Self {
            kind: Operation::Octants,
            data: Vec4::ZERO,
        }
    }
    /// Alternate reflected copies on both grid axes.
    pub fn mirrored_grid(pitch: [f32; 2]) -> Build {
        Self::new(Operation::MirroredGrid, [pitch[0], pitch[1], 0., 0.])
    }
    /// Rotate the resulting geometry clockwise in radians.
    pub fn rotate(angle: f32) -> Build {
        Self::new(Operation::Rotation, [angle, 0., 0., 0.])
    }
}
