//! Signed distance geometry.
//!
//! Raw values cannot bypass the checked conversion.
//! ```compile_fail
//! use bevy_sdf::Length;
//! let invalid = Length(-1.0);
//! ```
//! ```compile_fail
//! use bevy_sdf::{Fraction, Length};
//! let radius: Length = Fraction::try_from(0.5).unwrap();
//! ```
//! ```compile_fail
//! use bevy_sdf::RingSize;
//! let incomplete = RingSize::new(50.0);
//! ```

extern crate alloc;
mod validation;
pub use validation::*;

mod distance;
mod shape;
pub use shape::*;
pub mod boundary;
pub mod composition;
mod fields;
pub use fields::Trace;

mod primitives;
pub use primitives::{CornerProfile, Formula, PolygonRadius, Primitive};

mod bounds;
mod paths;
pub use bounds::{cubic_bounds, quadratic_bounds};
pub use paths::Polyline;

pub mod modifiers;
pub use fields::FieldSample;
