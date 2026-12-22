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

mod validation;
pub use validation::*;

mod shape;
pub use shape::Shape;
