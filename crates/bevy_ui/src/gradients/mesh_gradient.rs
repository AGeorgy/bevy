use super::{InColorSpace, InterpolationColorSpace};
use alloc::vec::Vec;
use bevy_color::Color;
use bevy_math::Vec2;
use bevy_reflect::{std_traits::ReflectDefault, Reflect};
#[cfg(feature = "serialize")]
use bevy_reflect::{ReflectDeserialize, ReflectSerialize};
use thiserror::Error;

/// The smallest supported mesh-gradient dimension.
pub const MIN_MESH_GRADIENT_DIMENSION: usize = 2;

/// The largest supported mesh-gradient dimension.
///
/// A mesh gradient can therefore contain at most 256 colored points. This bound
/// keeps the control grid within the WebGL2 uniform buffer budget.
pub const MAX_MESH_GRADIENT_DIMENSION: usize = 16;

/// A position and color in a [`MeshGradient`] control grid.
///
/// Positions use node-relative coordinates. `(0, 0)` is the node's top-left
/// corner and `(1, 1)` is its bottom-right corner. Finite positions outside that
/// range are supported within the numeric limits of the surface.
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(Clone, PartialEq, Debug)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    reflect(Serialize, Deserialize)
)]
pub struct MeshGradientPoint {
    /// The point's node-relative position.
    pub position: Vec2,
    /// The point's color.
    pub color: Color,
}

impl MeshGradientPoint {
    /// Creates a colored mesh-gradient point.
    pub const fn new(position: Vec2, color: Color) -> Self {
        Self { position, color }
    }
}

/// Controls how mesh-gradient colors are evaluated.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Hash, Reflect)]
#[reflect(Default, Clone, PartialEq, Debug, Hash)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    reflect(Serialize, Deserialize)
)]
pub enum MeshGradientColorInterpolation {
    /// Evaluate bilinear colors at tessellation vertices and let the rasterizer
    /// interpolate across each triangle. This is the mobile-friendly default.
    /// Hue-based spaces evaluate bilinear colors per fragment to preserve the
    /// selected hue path across the circular hue boundary.
    #[default]
    Vertex,
    /// Evaluate a tensor-product Catmull-Rom color surface per fragment. This
    /// gives smooth derivatives across cells at a higher fragment cost.
    /// Hue coordinates use the same continuous winding field as bilinear mode.
    /// Derived OKHSL saturation is clamped to `[0, 1]` before RGB conversion.
    Bicubic,
}

/// An error returned when constructing or editing a [`MeshGradient`].
#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum MeshGradientError {
    /// A dimension is smaller than two.
    #[error("mesh-gradient dimensions must both be at least 2 (got {width}x{height})")]
    DimensionsTooSmall {
        /// Number of columns supplied by the caller.
        width: usize,
        /// Number of rows supplied by the caller.
        height: usize,
    },
    /// Multiplying the dimensions overflowed `usize`.
    #[error("mesh-gradient dimensions overflow their point count ({width}x{height})")]
    DimensionsOverflow {
        /// Number of columns supplied by the caller.
        width: usize,
        /// Number of rows supplied by the caller.
        height: usize,
    },
    /// A dimension exceeds [`MAX_MESH_GRADIENT_DIMENSION`].
    #[error(
        "mesh-gradient dimensions exceed the {maximum}x{maximum} capacity (got {width}x{height})"
    )]
    CapacityExceeded {
        /// Number of columns supplied by the caller.
        width: usize,
        /// Number of rows supplied by the caller.
        height: usize,
        /// Largest supported dimension.
        maximum: usize,
    },
    /// The point count does not match the declared dimensions.
    #[error("mesh-gradient expected {expected} points but received {actual}")]
    PointCount {
        /// Required row-major point count.
        expected: usize,
        /// Supplied point count.
        actual: usize,
    },
}

/// A smooth two-dimensional UI gradient controlled by a colored grid.
///
/// Fixed-size arrays enforce the grid shape at compile time. Runtime buffers
/// and deserialized grids are checked for matching dimensions and point count.
/// Point edits take effect directly. The renderer skips a layer with unusable
/// numeric values until its points or transform are corrected.
///
/// Grids contain between 2 and 16 columns and rows, inclusive, and points are
/// supplied in row-major order. Positions are relative to the UI node: `(0, 0)`
/// is its top-left and `(1, 1)` is its bottom-right. The surface may cover only
/// part of the node, and any uncovered area remains transparent.
///
/// Geometry is a tensor-product Catmull-Rom surface represented as bicubic
/// Bézier patches. Boundary points are inferred by linear extrapolation.
/// Points may coincide or cross, folding the surface to create sharp color
/// transitions. The renderer omits locally reversed triangles.
///
/// RGB coordinates may be HDR. Colors are evaluated at tessellation vertices
/// from the four cell colors by default, then interpolated by the rasterizer.
/// For Cartesian spaces, this mode stays within the convex hull of each cell's
/// interpolation-space coordinates. Hue-based spaces choose a consistent
/// winding along the first grid column and then each row, using the selected
/// short or long hue path. Independent path choices around a two-dimensional
/// loop can conflict, so other vertical edges follow that continuous field.
/// Achromatic points borrow the nearest chromatic grid point's hue. Colors are
/// evaluated per fragment, and hue wraps only during final RGB conversion.
/// [`MeshGradientColorInterpolation::Bicubic`] instead evaluates the inferred
/// Catmull-Rom color surface per fragment for smooth derivatives;
/// it can overshoot the neighboring color coordinates. Derived alpha is
/// clamped by the renderer. Use finite positions and colors with alpha in
/// `[0, 1]`. Leave room for extrapolation, transforms and color conversion
/// in single precision. Ordinary HDR colors are supported.
/// Colors interpolate in linear RGB by default; all UI gradient spaces are
/// available through [`InterpolationColorSpace`]. Near saturated blue, OKHSL
/// meshes blend toward an Oklab surface derived from the same colored points
/// to avoid a gamut discontinuity while keeping colors in OKHSL's unit domain
/// intact. Derived OKHSL saturation is clamped to `[0, 1]` before RGB conversion.
/// Alpha always interpolates
/// separately from the color coordinates. The linear RGB default avoids
/// fragment color conversion and is the lowest-cost option.
///
/// The renderer chooses crack-free adaptive tessellation from patch-local
/// curvature, the transform, and physical on-screen size. Each bicubic patch
/// receives independent power-of-two subdivision counts for its two axes, so a
/// curved region can refine without increasing tessellation across a complete
/// row or column. Where adjacent patches use different counts, vertices on the
/// finer edge are evaluated along the coarser edge's piecewise-linear chords.
/// This keeps the surface connected while preserving local refinement.
///
/// The CPU selects and caches this parameter-space triangle topology. The
/// vertex shader evaluates surface positions and, in the default mode, colors
/// from the control points. Patches start with 2×2 subdivisions unless a
/// single cell suffices for both geometry and vertex color interpolation.
/// The default vertex-color path selectively refines patches whose bilinear
/// color field would reveal the triangle split, while cells that are already
/// subpixel stop refining. Adaptive tessellation allows up to four physical
/// pixels of geometric approximation error. Authors do not supply subdivision
/// counts. If those requirements exceed the renderer's bounded triangle budget,
/// Bevy renders the finest supported topology and emits a rate-limited
/// diagnostic.
#[derive(Debug, PartialEq, Reflect)]
#[reflect(opaque)]
#[reflect(Clone, PartialEq, Debug)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize),
    serde(rename(serialize = "SerializedMeshGradientRef")),
    reflect(Serialize, Deserialize)
)]
pub struct MeshGradient {
    width: usize,
    height: usize,
    points: Vec<MeshGradientPoint>,
    color_space: InterpolationColorSpace,
    color_interpolation: MeshGradientColorInterpolation,
}

impl Clone for MeshGradient {
    fn clone(&self) -> Self {
        Self {
            points: self.points.clone(),
            ..*self
        }
    }

    fn clone_from(&mut self, source: &Self) {
        // Reuse the point allocation when refreshing the render-world copy.
        self.points.clone_from(&source.points);
        *self = Self {
            points: core::mem::take(&mut self.points),
            ..*source
        };
    }
}

impl MeshGradient {
    /// Creates a linear RGB mesh from rows of explicitly positioned points.
    ///
    /// The outer array contains rows from top to bottom. Each row has the same
    /// number of columns. Both dimensions must be in `2..=16` at compile time.
    /// Points may coincide or cross. For runtime dimensions, use [`Self::try_from_vec`].
    ///
    /// ```compile_fail,E0308
    /// use bevy_ui::{MeshGradient, MeshGradientPoint};
    /// use bevy_math::Vec2;
    /// use bevy_color::Color;
    /// let p = MeshGradientPoint::new(Vec2::ZERO, Color::WHITE);
    /// let _ = MeshGradient::new([[p, p], [p]]);
    /// ```
    pub fn new<const W: usize, const H: usize>(rows: [[MeshGradientPoint; W]; H]) -> Self {
        Self::check_dimensions::<W, H>();
        Self::from_grid(W, H, rows.as_flattened().to_vec())
    }

    /// Creates a linear RGB mesh with colors spaced evenly across the node.
    ///
    /// The first row spans the top edge and the last row spans the bottom edge.
    /// Both dimensions must be in `2..=16` at compile time.
    ///
    /// ```
    /// use bevy_color::palettes::css::{RED, LIME, INDIGO, BLUE};
    /// use bevy_ui::MeshGradient;
    /// let mesh = MeshGradient::from_colors([[RED, LIME], [INDIGO, BLUE]]);
    /// ```
    pub fn from_colors<const W: usize, const H: usize>(rows: [[impl Into<Color>; W]; H]) -> Self {
        Self::check_dimensions::<W, H>();
        let mut points = Vec::with_capacity(W * H);
        for (row, colors) in rows.into_iter().enumerate() {
            let y = row as f32 / (H - 1) as f32;
            for (column, color) in colors.into_iter().enumerate() {
                let x = column as f32 / (W - 1) as f32;
                points.push(MeshGradientPoint::new(Vec2::new(x, y), color.into()));
            }
        }
        Self::from_grid(W, H, points)
    }

    fn check_dimensions<const W: usize, const H: usize>() {
        const {
            assert!(
                W >= MIN_MESH_GRADIENT_DIMENSION
                    && W <= MAX_MESH_GRADIENT_DIMENSION
                    && H >= MIN_MESH_GRADIENT_DIMENSION
                    && H <= MAX_MESH_GRADIENT_DIMENSION,
                "mesh gradients require 2 to 16 rows and columns",
            );
        }
    }

    /// Creates a linear RGB mesh from an owned, row-major buffer with runtime dimensions.
    ///
    /// # Errors
    ///
    /// Returns a [`MeshGradientError`] for invalid dimensions or a mismatched point count.
    pub fn try_from_vec(
        width: usize,
        height: usize,
        points: Vec<MeshGradientPoint>,
    ) -> Result<Self, MeshGradientError> {
        Self::validate_grid(width, height, &points)?;
        Ok(Self::from_grid(width, height, points))
    }

    fn from_grid(width: usize, height: usize, points: Vec<MeshGradientPoint>) -> Self {
        Self {
            width,
            height,
            points,
            color_space: InterpolationColorSpace::LinearRgba,
            color_interpolation: MeshGradientColorInterpolation::default(),
        }
    }

    /// Returns the number of point columns.
    pub const fn width(&self) -> usize {
        self.width
    }

    /// Returns the number of point rows.
    pub const fn height(&self) -> usize {
        self.height
    }

    /// Returns `(columns, rows)` for the point grid.
    pub const fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// Returns the row-major colored points.
    pub fn points(&self) -> &[MeshGradientPoint] {
        &self.points
    }

    /// Returns a point by row-major index.
    pub fn point(&self, index: usize) -> Option<&MeshGradientPoint> {
        self.points.get(index)
    }

    /// Returns a point by `(column, row)`.
    pub fn point_at(&self, column: usize, row: usize) -> Option<&MeshGradientPoint> {
        (column < self.width && row < self.height).then(|| &self.points[row * self.width + column])
    }

    /// Returns the mutable row-major points without allowing the grid to change size.
    pub fn points_mut(&mut self) -> &mut [MeshGradientPoint] {
        &mut self.points
    }

    /// Returns a mutable point by row-major index.
    pub fn point_mut(&mut self, index: usize) -> Option<&mut MeshGradientPoint> {
        self.points.get_mut(index)
    }

    /// Sets the interpolation color space.
    pub fn set_color_space(&mut self, space: InterpolationColorSpace) {
        self.color_space = space;
    }

    /// Returns the mesh's interpolation color space.
    pub const fn color_space(&self) -> InterpolationColorSpace {
        self.color_space
    }

    /// Returns the mesh's color interpolation mode.
    pub const fn color_interpolation(&self) -> MeshGradientColorInterpolation {
        self.color_interpolation
    }

    /// Changes color interpolation without rebuilding the control grid.
    pub fn set_color_interpolation(&mut self, interpolation: MeshGradientColorInterpolation) {
        self.color_interpolation = interpolation;
    }

    /// Returns this mesh gradient with the requested color interpolation mode.
    pub const fn with_color_interpolation(
        mut self,
        interpolation: MeshGradientColorInterpolation,
    ) -> Self {
        self.color_interpolation = interpolation;
        self
    }

    /// Replaces all points without changing the grid dimensions.
    ///
    /// # Errors
    ///
    /// Returns a [`MeshGradientError`] for a mismatched point count.
    pub fn try_replace_points(
        &mut self,
        points: Vec<MeshGradientPoint>,
    ) -> Result<(), MeshGradientError> {
        self.try_replace_grid_from_vec(self.width, self.height, points)
    }

    /// Replaces the grid with rows of points, preserving both interpolation settings.
    /// The dimensions follow the same compile-time limits as [`Self::new`].
    pub fn replace_grid<const W: usize, const H: usize>(
        &mut self,
        rows: [[MeshGradientPoint; W]; H],
    ) {
        Self::check_dimensions::<W, H>();
        self.points.clear();
        self.points.extend_from_slice(rows.as_flattened());
        self.width = W;
        self.height = H;
    }

    /// Replaces the grid from an owned row-major buffer, preserving both interpolation settings.
    ///
    /// # Errors
    ///
    /// Returns a [`MeshGradientError`] for invalid dimensions or a mismatched point
    /// count, leaving the previous grid intact.
    pub fn try_replace_grid_from_vec(
        &mut self,
        width: usize,
        height: usize,
        points: Vec<MeshGradientPoint>,
    ) -> Result<(), MeshGradientError> {
        Self::validate_grid(width, height, &points)?;
        self.width = width;
        self.height = height;
        self.points = points;
        Ok(())
    }

    fn validate_grid(
        width: usize,
        height: usize,
        points: &[MeshGradientPoint],
    ) -> Result<(), MeshGradientError> {
        let expected = width
            .checked_mul(height)
            .ok_or(MeshGradientError::DimensionsOverflow { width, height })?;
        if width < MIN_MESH_GRADIENT_DIMENSION || height < MIN_MESH_GRADIENT_DIMENSION {
            return Err(MeshGradientError::DimensionsTooSmall { width, height });
        }
        if width > MAX_MESH_GRADIENT_DIMENSION || height > MAX_MESH_GRADIENT_DIMENSION {
            return Err(MeshGradientError::CapacityExceeded {
                width,
                height,
                maximum: MAX_MESH_GRADIENT_DIMENSION,
            });
        }
        if points.len() != expected {
            return Err(MeshGradientError::PointCount {
                expected,
                actual: points.len(),
            });
        }
        Ok(())
    }
}

impl InColorSpace for MeshGradient {
    fn in_color_space(mut self, color_space: InterpolationColorSpace) -> Self {
        self.color_space = color_space;
        self
    }
}

#[cfg(feature = "serialize")]
#[derive(serde::Deserialize)]
#[cfg_attr(test, derive(serde::Serialize))]
#[serde(rename = "SerializedMeshGradientRef")]
struct SerializedMeshGradient {
    width: usize,
    height: usize,
    points: Vec<MeshGradientPoint>,
    color_space: InterpolationColorSpace,
    #[serde(default)]
    color_interpolation: MeshGradientColorInterpolation,
}

#[cfg(feature = "serialize")]
impl<'de> serde::Deserialize<'de> for MeshGradient {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = SerializedMeshGradient::deserialize(deserializer)?;
        Self::try_from_vec(raw.width, raw.height, raw.points)
            .map(|mesh| {
                mesh.in_color_space(raw.color_space)
                    .with_color_interpolation(raw.color_interpolation)
            })
            .map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_color::Srgba;
    use bevy_reflect::{PartialReflect, ReflectRef};

    fn create_regular_grid(width: usize, height: usize) -> Vec<MeshGradientPoint> {
        (0..height)
            .flat_map(|row| {
                (0..width).map(move |column| {
                    let x = column as f32 / (width - 1) as f32;
                    let y = row as f32 / (height - 1) as f32;
                    MeshGradientPoint::new(Vec2::new(x, y), Color::linear_rgba(x, y, 0.5, 1.0))
                })
            })
            .collect()
    }

    fn create_regular_mesh(width: usize, height: usize) -> MeshGradient {
        MeshGradient::try_from_vec(width, height, create_regular_grid(width, height)).unwrap()
    }

    #[test]
    fn clone_from_reuses_point_storage_across_grid_changes() {
        let large = create_regular_mesh(4, 4);
        let small = create_regular_mesh(2, 3)
            .in_srgb()
            .with_color_interpolation(MeshGradientColorInterpolation::Bicubic);
        let mut cached = large.clone();
        let storage = cached.points().as_ptr();
        for source in [&small, &large] {
            cached.clone_from(source);
            assert_eq!(&cached, source);
            assert_eq!(cached.points().as_ptr(), storage);
        }
    }

    #[test]
    fn color_rows_match_explicit_points_and_flat_storage() {
        use bevy_color::palettes::css::{BLUE, GREEN, RED, WHITE};
        let colors = [[RED, GREEN, BLUE], [BLUE, WHITE, GREEN]];
        let mesh = MeshGradient::from_colors(colors);
        let point = |x, y, color: Srgba| MeshGradientPoint::new(Vec2::new(x, y), color.into());
        let rows = [
            [
                point(0., 0., RED),
                point(0.5, 0., GREEN),
                point(1., 0., BLUE),
            ],
            [
                point(0., 1., BLUE),
                point(0.5, 1., WHITE),
                point(1., 1., GREEN),
            ],
        ];
        assert_eq!(mesh.dimensions(), (3, 2));
        assert_eq!(mesh.points(), rows.as_flattened());
        assert_eq!(mesh, MeshGradient::new(rows));
        let points = rows.as_flattened().to_vec();
        let storage = points.as_ptr();
        let dynamic = MeshGradient::try_from_vec(3, 2, points).unwrap();
        assert_eq!(dynamic.points().as_ptr(), storage);
        assert_eq!(mesh, dynamic);
    }

    #[test]
    fn point_rows_preserve_positions_and_checked_replacement_is_atomic() {
        let space = InterpolationColorSpace::Srgba;
        let mut mesh = MeshGradient::from_colors([[Color::WHITE; 2]; 2])
            .in_color_space(space)
            .with_color_interpolation(MeshGradientColorInterpolation::Bicubic);
        let mut rows = [[MeshGradientPoint::new(Vec2::ZERO, Color::BLACK); 2]; 3];
        rows[2][1].position = Vec2::new(1.25, 0.75);
        mesh.replace_grid(rows);
        assert_eq!(mesh.dimensions(), (2, 3));
        assert_eq!(mesh.point_at(1, 2), Some(&rows[2][1]));
        assert_eq!(mesh.color_space(), space);
        assert_eq!(
            mesh.color_interpolation(),
            MeshGradientColorInterpolation::Bicubic
        );
        let expected = MeshGradient::new(rows)
            .in_color_space(space)
            .with_color_interpolation(MeshGradientColorInterpolation::Bicubic);
        assert_eq!(mesh, expected);
        assert!(mesh.try_replace_grid_from_vec(2, 2, Vec::new()).is_err());
        assert!(mesh.try_replace_points(Vec::new()).is_err());
        assert_eq!(mesh, expected);
    }

    #[test]
    fn edits_preserve_storage_and_leave_numeric_checks_to_rendering() {
        let mut mesh = create_regular_mesh(3, 3);
        let storage = mesh.points().as_ptr();
        mesh.point_mut(4).unwrap().position = Vec2::splat(f32::NAN);
        mesh.points_mut()[0].color = Color::linear_rgba(4., -1., 0., 2.);
        assert!(mesh.point(4).unwrap().position.is_nan());
        assert_eq!(mesh.points()[0].color.alpha(), 2.);
        assert!(mesh.point_mut(9).is_none());
        assert_eq!(storage, mesh.points().as_ptr());
    }

    #[test]
    fn defaults_to_the_mobile_friendly_color_path() {
        let mesh = MeshGradient::from_colors([[Color::WHITE; 2]; 2]);

        assert_eq!(
            InterpolationColorSpace::default(),
            InterpolationColorSpace::Oklaba
        );
        assert_eq!(mesh.color_space(), InterpolationColorSpace::LinearRgba);
        assert_eq!(
            mesh.color_interpolation(),
            MeshGradientColorInterpolation::Vertex
        );
    }

    #[test]
    fn accepts_every_supported_regular_dimension() {
        for width in MIN_MESH_GRADIENT_DIMENSION..=MAX_MESH_GRADIENT_DIMENSION {
            for height in MIN_MESH_GRADIENT_DIMENSION..=MAX_MESH_GRADIENT_DIMENSION {
                let mesh = create_regular_mesh(width, height);
                assert_eq!(mesh.dimensions(), (width, height));
                assert_eq!(mesh.points().len(), width * height);
            }
        }
    }

    #[test]
    fn dimensions_and_cardinality_are_checked() {
        assert!(matches!(
            MeshGradient::try_from_vec(1, 2, create_regular_grid(2, 2)),
            Err(MeshGradientError::DimensionsTooSmall { .. })
        ));
        assert!(matches!(
            MeshGradient::try_from_vec(usize::MAX, 2, Vec::new()),
            Err(MeshGradientError::DimensionsOverflow { .. })
        ));
        assert!(matches!(
            MeshGradient::try_from_vec(17, 2, Vec::new()),
            Err(MeshGradientError::CapacityExceeded { .. })
        ));
        assert!(matches!(
            MeshGradient::try_from_vec(2, 2, create_regular_grid(2, 2)[..3].to_vec()),
            Err(MeshGradientError::PointCount {
                expected: 4,
                actual: 3
            })
        ));
    }

    #[test]
    fn reflection_is_opaque() {
        let mesh = create_regular_mesh(2, 2);
        assert!(matches!(mesh.reflect_ref(), ReflectRef::Opaque(_)));
    }

    #[cfg(feature = "serialize")]
    #[test]
    fn serialization_round_trips_and_revalidates() {
        let mut points = create_regular_grid(3, 3);
        points[4].position = points[5].position;
        let mut mesh = MeshGradient::try_from_vec(3, 3, points).unwrap();
        mesh.set_color_interpolation(MeshGradientColorInterpolation::Bicubic);
        let serialized = ron::to_string(&mesh).unwrap();
        assert_eq!(ron::from_str::<MeshGradient>(&serialized).unwrap(), mesh);

        let named =
            ron::ser::to_string_pretty(&mesh, ron::ser::PrettyConfig::default().struct_names(true))
                .unwrap();
        assert_eq!(ron::from_str::<MeshGradient>(&named).unwrap(), mesh);

        let malformed = SerializedMeshGradient {
            width: 1,
            height: 2,
            points: create_regular_grid(2, 2),
            color_space: InterpolationColorSpace::LinearRgba,
            color_interpolation: MeshGradientColorInterpolation::Vertex,
        };
        let serialized = ron::to_string(&malformed).unwrap();
        assert!(ron::from_str::<MeshGradient>(&serialized).is_err());
    }
}
