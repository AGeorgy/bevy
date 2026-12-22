macro_rules! scalar {
    ($name:ident, $doc:literal, $valid:expr) => {
        #[doc=$doc]
        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
        pub struct $name(f32);
        impl $name {
            /// Returns the validated scalar.
            pub const fn get(self) -> f32 {
                self.0
            }
        }
        impl TryFrom<f32> for $name {
            type Error = &'static str;
            fn try_from(value: f32) -> Result<Self, Self::Error> {
                if !value.is_finite() || !($valid)(value) {
                    return Err(concat!("Expected ", $doc));
                }
                Ok(Self(value))
            }
        }
    };
}
scalar!(
    Length,
    "Nonnegative length in local logical pixels.",
    |v: f32| v >= 0.
);
scalar!(
    Fraction,
    "Unit interval including both endpoints.",
    |v: f32| (0.0..=1.0).contains(&v)
);

/// Dimensions of a ring, with thickness measured inward.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingSize {
    radius: Length,
    thickness: Length,
}
impl RingSize {
    /// Constructs both dimensions together.
    pub fn new(radius: f32, thickness: f32) -> Result<Self, &'static str> {
        if thickness > radius {
            return Err("Ring thickness exceeds the outer radius");
        }
        Ok(Self {
            radius: radius.try_into()?,
            thickness: thickness.try_into()?,
        })
    }
    /// Replaces both dimensions or keeps the previous pair.
    pub fn replace(&mut self, radius: f32, thickness: f32) -> Result<(), &'static str> {
        *self = Self::new(radius, thickness)?;
        Ok(())
    }
    /// Outer radius.
    pub fn radius(self) -> Length {
        self.radius
    }
    /// Band width.
    pub fn thickness(self) -> Length {
        self.thickness
    }
}

scalar!(
    ScreenPixels,
    "Nonnegative width in physical render pixels.",
    |v: f32| v >= 0.
);
