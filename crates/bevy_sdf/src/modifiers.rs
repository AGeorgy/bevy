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
}
type Build = Result<Modifier, &'static str>;
impl Modifier {
    fn new(kind: Operation, data: [f32; 4]) -> Build {
        let [a, b, _, _] = data;
        let valid = match kind {
            Operation::Shell => a >= 0.,
            Operation::Bands => a > 0. && b >= 0. && b <= 0.5 * a,
            Operation::Wave => b > 0.,
            Operation::Grid => a > 0. && b > 0.,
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
                Operation::Grid => {
                    let pitch = Vec2::new(v.x, v.y);
                    p -= Vec2::new(v.z, v.w);
                    p -= pitch * (p / pitch + 0.5).floor();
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
