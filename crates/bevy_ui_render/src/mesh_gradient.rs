//! Internal adaptive mesh-gradient preparation. The renderer supplies physical
//! screen axes from the already-physical node size and its transform.
//!
//! Geometry uses patch-local Hessian remainder bounds for linear triangular
//! interpolation. Cartesian colors are evaluated at tessellation vertices;
//! hue-based bilinear colors and bicubic colors are evaluated per fragment.
//! Each patch has independent
//! power-of-two factors; finer boundary vertices snap to the coarser edge
//! approximation so neighboring patches remain crack-free without propagating
//! refinement. Vertex color mode adds an exact bilinear color-error term, so it
//! spends triangles only where the rasterizer would reveal a patch diagonal.

use bevy_math::{DVec2, Mat2, U8Vec2, Vec2};
use bevy_mesh::Indices;
use bevy_platform::sync::Arc;
use bevy_ui::{InterpolationColorSpace, MeshGradient, MeshGradientColorInterpolation};
use bytemuck::{Pod, Zeroable};
use smallvec::SmallVec;

/// Maximum certified surface displacement in physical pixels.
const GEOMETRY_LIMIT: f64 = 4.0;
/// Maximum interpolation-space color error for the mobile-friendly vertex path.
/// A roughly 1/32 step is small enough to hide triangle diagonals while
/// avoiding the fragment cost of bicubic color evaluation.
const COLOR_LIMIT: f64 = 0.032;
const BASE_SUBDIVISIONS: usize = 2;
const MAX_TRIANGLES: usize = 131_072;
const MAX_SUBDIVISIONS: usize = 64;
const _: () = assert!(MAX_SUBDIVISIONS <= u8::MAX as usize);
const DEMOTION_FRAMES: u8 = 8;

#[cfg(test)]
type Point = [f64; 6];
#[cfg(test)]
type Patch = [Point; 16];

/// `node_size` is already measured in physical pixels by UI layout.
/// Translation does not affect interpolation error and is deliberately absent.
pub(crate) fn compute_physical_axes(node_size: Vec2, transform: Mat2) -> [DVec2; 2] {
    [
        transform.x_axis.as_dvec2() * node_size.x as f64,
        transform.y_axis.as_dvec2() * node_size.y as f64,
    ]
}

#[derive(Clone, Copy, PartialEq)]
struct Interval {
    lo: f64,
    hi: f64,
}

impl Interval {
    fn from_exact_value(value: f64) -> Self {
        Self {
            lo: value,
            hi: value,
        }
    }
    fn add(self, other: Self) -> Self {
        Self {
            lo: (self.lo + other.lo).next_down(),
            hi: (self.hi + other.hi).next_up(),
        }
    }
    fn sub(self, other: Self) -> Self {
        Self {
            lo: (self.lo - other.hi).next_down(),
            hi: (self.hi - other.lo).next_up(),
        }
    }
    fn scale(self, scale: f64) -> Self {
        if scale >= 0.0 {
            Self {
                lo: (self.lo * scale).next_down(),
                hi: (self.hi * scale).next_up(),
            }
        } else {
            Self {
                lo: (self.hi * scale).next_down(),
                hi: (self.lo * scale).next_up(),
            }
        }
    }
    fn divide_by_six(self) -> Self {
        Self {
            lo: (self.lo / 6.0).next_down(),
            hi: (self.hi / 6.0).next_up(),
        }
    }
}

type IntervalPoint<const N: usize> = [Interval; N];
type IntervalPatch<const N: usize> = [IntervalPoint<N>; 16];

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct TopologyKey {
    pub width: usize,
    pub height: usize,
    /// Subdivisions along the U and V axes of each patch.
    factors: SmallVec<[U8Vec2; 16]>,
}

#[derive(Clone, Copy)]
struct Refinement {
    index: usize,
    factor: U8Vec2,
}

// One side of a patch and the corresponding subdivision count on its neighbor.
struct SharedEdge {
    neighbor: usize,
    // Axis along the edge (0 for U, 1 for V).
    axis: usize,
    // Low or high side of the current patch on the perpendicular axis.
    side: usize,
    subdivisions: usize,
}

impl TopologyKey {
    // Visit left, right, top, bottom in refinement tie-break order. Vertical
    // edges share V subdivisions and horizontal edges share U subdivisions.
    #[inline]
    fn for_each_neighbor(&self, column: usize, row: usize, mut visit: impl FnMut(SharedEdge)) {
        let stride = self.width - 1;
        let index = self.compute_patch_index(column, row);

        let mut check = |neighbor: usize, axis: usize, side: usize| {
            let count = self.factors[neighbor][axis];
            visit(SharedEdge {
                neighbor,
                axis,
                side,
                subdivisions: usize::from(count),
            });
        };
        if column > 0 {
            check(index - 1, 1, 0);
        }
        if column + 1 < stride {
            check(index + 1, 1, 1);
        }
        if row > 0 {
            check(index - stride, 0, 0);
        }
        if row + 1 < self.height - 1 {
            check(index + stride, 0, 1);
        }
    }

    #[inline]
    fn for_each_coarser_edge(&self, column: usize, row: usize, mut visit: impl FnMut(SharedEdge)) {
        let local = self.factors[self.compute_patch_index(column, row)];
        self.for_each_neighbor(column, row, |edge| {
            if edge.subdivisions < usize::from(local[edge.axis]) {
                visit(edge);
            }
        });
    }

    #[cfg(test)]
    fn new_uniform(width: usize, height: usize, subdivisions: usize) -> Self {
        let factors = core::iter::repeat_n(
            U8Vec2::splat(subdivisions as u8),
            (width - 1) * (height - 1),
        )
        .collect();
        Self {
            width,
            height,
            factors,
        }
    }

    fn compute_patch_index(&self, column: usize, row: usize) -> usize {
        row * (self.width - 1) + column
    }

    fn subdivisions(&self, column: usize, row: usize) -> [usize; 2] {
        self.factors[self.compute_patch_index(column, row)]
            .to_array()
            .map(usize::from)
    }

    fn has_same_dimensions(&self, other: &Self) -> bool {
        self.width == other.width && self.height == other.height
    }

    fn try_double_subdivisions(&self, index: usize, axis: usize) -> Option<Refinement> {
        let mut factor = self.factors[index];
        if usize::from(factor[axis]) >= MAX_SUBDIVISIONS {
            return None;
        }
        factor[axis] *= 2;
        Some(Refinement { index, factor })
    }

    fn fits_within(&self, cap: &Self) -> bool {
        self.has_same_dimensions(cap)
            && self
                .factors
                .iter()
                .zip(&cap.factors)
                .all(|(factor, cap)| factor.cmple(*cap).all())
    }

    pub fn find_maximum_subdivisions(&self) -> usize {
        self.factors
            .iter()
            .map(|factor| factor.max_element())
            .max()
            .unwrap_or(1) as usize
    }

    // Every extra edge sample splits one coarse triangle into two.
    fn stitch_count(factors: &[U8Vec2], stride: usize) -> usize {
        let mut count = 0;
        for row in factors.chunks_exact(stride) {
            for pair in row.windows(2) {
                count += usize::from(pair[0].y.abs_diff(pair[1].y));
            }
        }
        for (a, b) in factors.iter().zip(&factors[stride..]) {
            count += usize::from(a.x.abs_diff(b.x));
        }
        count
    }

    pub fn count_triangles(&self) -> usize {
        self.grid_triangles() + Self::stitch_count(&self.factors, self.width - 1)
    }

    fn grid_triangles(&self) -> usize {
        self.factors
            .iter()
            .map(|factor| 2 * usize::from(factor.x) * usize::from(factor.y))
            .sum()
    }
}

/// Patch-local UVs stay dyadic, making adjacent patch edges exactly identical.
///
/// Every value fits in one byte: patch coordinates are at most 15, UV
/// numerators and subdivision counts are at most 64. Packing reduces the
/// parameter topology from four 32-bit two-component attributes to one.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub(crate) struct ParameterVertex {
    pub packed: [u32; 2],
}

impl ParameterVertex {
    fn new(
        patch: [usize; 2],
        numerator: [usize; 2],
        subdivisions: [usize; 2],
        position_subdivisions: [usize; 2],
    ) -> Self {
        debug_assert!(patch.into_iter().all(|value| value <= u8::MAX as usize));
        debug_assert!(numerator.into_iter().all(|value| value <= u8::MAX as usize));
        debug_assert!(subdivisions
            .into_iter()
            .all(|value| value <= u8::MAX as usize));
        debug_assert!(position_subdivisions
            .into_iter()
            .all(|value| value <= u8::MAX as usize));
        Self {
            packed: [
                u32::from_le_bytes([
                    patch[0] as u8,
                    patch[1] as u8,
                    numerator[0] as u8,
                    numerator[1] as u8,
                ]),
                u32::from_le_bytes([
                    subdivisions[0] as u8,
                    subdivisions[1] as u8,
                    position_subdivisions[0] as u8,
                    position_subdivisions[1] as u8,
                ]),
            ],
        }
    }

    #[cfg(test)]
    fn unpack(self) -> ([u32; 2], [f32; 2], [u32; 2], [u32; 2]) {
        let first = self.packed[0].to_le_bytes().map(u32::from);
        let second = self.packed[1].to_le_bytes().map(u32::from);
        let subdivisions = [second[0], second[1]];
        (
            [first[0], first[1]],
            [
                first[2] as f32 / subdivisions[0] as f32,
                first[3] as f32 / subdivisions[1] as f32,
            ],
            subdivisions,
            [second[2], second[3]],
        )
    }
}

pub(crate) struct ParameterTopology {
    pub vertices: Vec<ParameterVertex>,
    pub indices: Indices,
}

impl ParameterTopology {
    pub fn new(key: &TopologyKey) -> Self {
        let stitches = TopologyKey::stitch_count(&key.factors, key.width - 1);
        let vertex_count: usize = key
            .factors
            .iter()
            .map(|&factor| {
                let columns = usize::from(factor.x);
                let rows = usize::from(factor.y);
                (columns + 1) * (rows + 1)
            })
            .sum::<usize>()
            + stitches;
        let mut vertices = Vec::with_capacity(vertex_count);
        let index_count = (key.grid_triangles() + stitches) * 3;
        // Indices::extend reserves u16::MAX for primitive restart.
        let mut indices = if vertex_count <= u16::MAX as usize {
            Indices::U16(Vec::with_capacity(index_count))
        } else {
            Indices::U32(Vec::with_capacity(index_count))
        };
        for row in 0..key.height - 1 {
            for column in 0..key.width - 1 {
                let [columns, rows] = key.subdivisions(column, row);
                let mut edges = [[columns; 2], [rows; 2]];
                key.for_each_neighbor(column, row, |edge| {
                    edges[edge.axis][edge.side] = edge.subdivisions;
                });
                let base = vertices.len() as u32;
                for y in 0..=rows {
                    let mut push = |x, position_subdivisions| {
                        vertices.push(ParameterVertex::new(
                            [column, row],
                            [x, y],
                            [columns, rows],
                            position_subdivisions,
                        ));
                    };
                    // Only the interior of a shared edge follows its coarser neighbor.
                    let [left, right] = if y == 0 || y == rows {
                        [rows; 2]
                    } else {
                        edges[1].map(|n| n.min(rows))
                    };
                    let horizontal = if y == 0 {
                        edges[0][0].min(columns)
                    } else if y == rows {
                        edges[0][1].min(columns)
                    } else {
                        columns
                    };
                    push(0, [columns, left]);
                    for x in 1..columns {
                        push(x, [horizontal, rows]);
                    }
                    push(columns, [columns, right]);
                }
                let patch = [column, row];
                let [top, bottom] = edges[0].map(|n| (n / columns).max(1));
                let [left, right] = edges[1].map(|n| (n / rows).max(1));
                let mut split = |[a, b, c]: [u32; 3],
                                 [x, y]: [usize; 2],
                                 [u, v]: [usize; 2],
                                 reverse: bool,
                                 indices: &mut Indices| {
                    // Walk the two outside edges in winding order. Keep the original
                    // diagonal and split only the last triangle if both edges need it.
                    let mut last = a;
                    for i in 1..u {
                        let next = vertices.len() as u32;
                        let offset = if reverse { u - i } else { i };
                        vertices.push(ParameterVertex::new(
                            patch,
                            [x * u + offset, y + usize::from(reverse)],
                            [columns * u, rows],
                            [columns, rows],
                        ));
                        indices.extend([last, next, c]);
                        last = next;
                    }
                    let mut prev = b;
                    for j in 1..v {
                        let next = vertices.len() as u32;
                        let offset = if reverse { v - j } else { j };
                        vertices.push(ParameterVertex::new(
                            patch,
                            [x + usize::from(!reverse), y * v + offset],
                            [columns, rows * v],
                            [columns, rows],
                        ));
                        indices.extend([last, prev, next]);
                        prev = next;
                    }
                    indices.extend([last, prev, c]);
                };
                for y in 0..rows {
                    for x in 0..columns {
                        let a = base + (y * (columns + 1) + x) as u32;
                        let b = a + 1;
                        let c = a + (columns + 1) as u32;
                        let d = c + 1;
                        if !(y == 0 && top > 1
                            || y + 1 == rows && bottom > 1
                            || x == 0 && left > 1
                            || x + 1 == columns && right > 1)
                        {
                            indices.extend([a, b, d, a, d, c]);
                            continue;
                        }
                        split(
                            [a, b, d],
                            [x, y],
                            [
                                if y == 0 { top } else { 1 },
                                if x + 1 == columns { right } else { 1 },
                            ],
                            false,
                            &mut indices,
                        );
                        split(
                            [d, c, a],
                            [x, y],
                            [
                                if y + 1 == rows { bottom } else { 1 },
                                if x == 0 { left } else { 1 },
                            ],
                            true,
                            &mut indices,
                        );
                    }
                }
            }
        }
        Self { vertices, indices }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ErrorBound {
    pub geometry: f64,
    pub color: f64,
}

impl ErrorBound {
    fn meets_tolerance(self, fraction: f64) -> bool {
        self.geometry <= GEOMETRY_LIMIT * fraction
            && self.color <= multiply_round_up(COLOR_LIMIT, fraction)
    }

    fn compute_severity(self) -> f64 {
        (self.geometry / GEOMETRY_LIMIT).max(self.color / COLOR_LIMIT)
    }
}

pub(crate) struct QualitySelection<'a> {
    pub key: &'a TopologyKey,
    pub error: ErrorBound,
    /// Emit a diagnostic on entry to the capped state, not on every frame.
    pub report_cap: bool,
}

// Only consecutive qualifying updates for the same topology count. Reuse
// the estimate on unchanged inputs, even when the candidate did not qualify.
struct PendingDemotion {
    topology: TopologyKey,
    error: ErrorBound,
    consecutive_frames: u8,
}

impl PendingDemotion {
    fn evaluate(
        pending: Option<Self>,
        bounds: &ScreenBounds,
        current: &TopologyKey,
        unchanged: bool,
    ) -> Self {
        let mut candidate = match pending {
            Some(cached) if unchanged => cached,
            previous => {
                let topology = bounds.refine(bounds.minimum_topology(), 0.5, Some(current));
                let error = bounds.estimate_error_bound(&topology);
                let consecutive_frames = previous
                    .filter(|old| old.topology == topology)
                    .map_or(0, |old| old.consecutive_frames);
                Self {
                    topology,
                    error,
                    consecutive_frames,
                }
            }
        };
        if candidate.topology.count_triangles() < current.count_triangles()
            && candidate.error.meets_tolerance(0.5)
        {
            candidate.consecutive_frames += 1;
        } else {
            candidate.consecutive_frames = 0;
        }
        candidate
    }
}

#[derive(Default)]
pub(crate) struct QualityState {
    key: Option<TopologyKey>,
    capped: bool,
    report_cooldown: u8,
    screen_bounds: ScreenBounds,
    cached_input: Option<(Arc<SurfaceBounds>, [DVec2; 2])>,
    cached_error: Option<ErrorBound>,
    pending_demotion: Option<PendingDemotion>,
}

impl QualityState {
    pub fn update(
        &mut self,
        bounds: &Arc<SurfaceBounds>,
        screen_axes: [DVec2; 2],
    ) -> QualitySelection<'_> {
        self.report_cooldown = self.report_cooldown.saturating_sub(1);
        let unchanged = self
            .cached_input
            .as_ref()
            .is_some_and(|(previous, axes)| Arc::ptr_eq(previous, bounds) && *axes == screen_axes);
        if !unchanged {
            let previous = self
                .cached_input
                .as_ref()
                .filter(|(_, axes)| *axes == screen_axes)
                .map(|(old, _)| old.as_ref());
            bounds.update_screen(screen_axes, &mut self.screen_bounds, previous);
            self.cached_input = Some((Arc::clone(bounds), screen_axes));
            self.cached_error = None;
        }
        let bounds = &self.screen_bounds;
        let error;
        if let Some(previous) = self
            .key
            .as_mut()
            .filter(|key| key.width == bounds.width && key.height == bounds.height)
        {
            // Restore the normal minimum immediately when an edit or resize
            // makes a previously affine patch need interior samples.
            if !unchanged {
                let mut raised = false;
                for (factor, patch) in previous.factors.iter_mut().zip(&bounds.patches) {
                    if factor.min_element() == 1 && !patch.can_use_single_cell() {
                        *factor = (*factor).max(U8Vec2::splat(BASE_SUBDIVISIONS as u8));
                        raised = true;
                    }
                }
                if raised && previous.count_triangles() > MAX_TRIANGLES {
                    *previous = bounds.minimum_topology();
                }
            }
            let previous_error = self
                .cached_error
                .unwrap_or_else(|| bounds.estimate_error_bound(previous));
            if !previous_error.meets_tolerance(1.0) {
                // An unchanged capped selection has already exhausted its
                // permitted refinements. Its diagnostic still advances below.
                error = if unchanged {
                    previous_error
                } else {
                    bounds.promote(previous, previous_error)
                };
                self.pending_demotion = None;
            } else if (unchanged && self.pending_demotion.is_none())
                || (!unchanged
                    && previous
                        .factors
                        .iter()
                        .zip(&bounds.patches)
                        .all(|(&factor, patch)| factor == patch.minimum_factor()))
            {
                // No coarser candidate exists. Promotion above still checks every new input.
                self.pending_demotion = None;
                error = previous_error;
            } else {
                let candidate = PendingDemotion::evaluate(
                    self.pending_demotion.take(),
                    bounds,
                    previous,
                    unchanged,
                );
                if candidate.consecutive_frames == DEMOTION_FRAMES {
                    *previous = candidate.topology;
                    error = candidate.error;
                } else {
                    self.pending_demotion = Some(candidate);
                    error = previous_error;
                }
            }
        } else {
            let minimum = bounds.minimum_topology();
            let chosen = bounds.refine(minimum, 1.0, None);
            error = bounds.estimate_error_bound(&chosen);
            self.key = Some(chosen);
            self.pending_demotion = None;
        }
        let capped = !error.meets_tolerance(1.0);
        let report_cap = capped && !self.capped && self.report_cooldown == 0;
        if report_cap {
            self.report_cooldown = 120;
        }
        self.capped = capped;
        self.cached_error = Some(error);
        QualitySelection {
            key: self
                .key
                .as_ref()
                .expect("quality update initializes the topology key"),
            error,
            report_cap,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct VectorBounds {
    x: Interval,
    y: Interval,
}

impl VectorBounds {
    fn new_empty() -> Self {
        Self {
            x: Interval {
                lo: f64::INFINITY,
                hi: f64::NEG_INFINITY,
            },
            y: Interval {
                lo: f64::INFINITY,
                hi: f64::NEG_INFINITY,
            },
        }
    }

    #[cfg(test)]
    fn from_exact_value(value: DVec2) -> Self {
        Self {
            x: Interval::from_exact_value(value.x),
            y: Interval::from_exact_value(value.y),
        }
    }

    fn include(&mut self, value: [Interval; 2]) {
        self.x.lo = self.x.lo.min(value[0].lo);
        self.x.hi = self.x.hi.max(value[0].hi);
        self.y.lo = self.y.lo.min(value[1].lo);
        self.y.hi = self.y.hi.max(value[1].hi);
    }

    fn compute_transformed_length_bound(self, axes: [DVec2; 2]) -> f64 {
        let mut maximum = 0.0_f64;
        for x in [self.x.lo, self.x.hi] {
            for y in [self.y.lo, self.y.hi] {
                let screen_x = Interval::from_exact_value(x)
                    .scale(axes[0].x)
                    .add(Interval::from_exact_value(y).scale(axes[1].x));
                let screen_y = Interval::from_exact_value(x)
                    .scale(axes[0].y)
                    .add(Interval::from_exact_value(y).scale(axes[1].y));
                for x in [screen_x.lo, screen_x.hi] {
                    for y in [screen_y.lo, screen_y.hi] {
                        maximum = maximum.max(compute_length_upper_bound(DVec2::new(x, y)));
                    }
                }
            }
        }
        maximum
    }
}

#[derive(Clone, Copy, PartialEq)]
struct PatchBounds {
    // Maximum absolute X and Y derivatives along each parameter direction.
    tangents: [DVec2; 2],
    uu: VectorBounds,
    uv: VectorBounds,
    vv: VectorBounds,
    /// U curvature on the top and bottom edges.
    edge_uu: [VectorBounds; 2],
    /// V curvature on the left and right edges.
    edge_vv: [VectorBounds; 2],
    /// Mixed derivative of the exact bilinear color field used by vertex mode.
    color_uv: f64,
}

#[derive(Clone, Copy)]
struct ErrorScore {
    bound: ErrorBound,
    maximum: f64,
    sum: f64,
    shape: f64,
    worst_patch: [usize; 2],
}

#[derive(Clone, Copy, Default)]
struct ScreenPatchBounds {
    extent: DVec2,
    uu: f64,
    uv: f64,
    vv: f64,
    edge_uu: [f64; 2],
    edge_vv: [f64; 2],
    color_uv: f64,
}

#[derive(Default)]
struct ScreenBounds {
    width: usize,
    height: usize,
    patches: SmallVec<[ScreenPatchBounds; 9]>,
}

/// Rebuild on point changes only. Resizing only reevaluates the bounds.
pub(crate) struct SurfaceBounds {
    width: usize,
    height: usize,
    patches: Box<[PatchBounds]>,
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(super) enum MeshColorEvaluation {
    Vertex,
    Bilinear,
    Bicubic,
}

impl MeshColorEvaluation {
    pub(super) fn resolve(
        mode: MeshGradientColorInterpolation,
        space: InterpolationColorSpace,
    ) -> Self {
        match mode {
            MeshGradientColorInterpolation::Vertex if space.is_hue_based() => Self::Bilinear,
            MeshGradientColorInterpolation::Vertex => Self::Vertex,
            MeshGradientColorInterpolation::Bicubic => Self::Bicubic,
        }
    }
}

pub(super) struct CachedSurface {
    grid: MeshGradient,
    bounds: Arc<SurfaceBounds>,
    evaluation: MeshColorEvaluation,
}

impl CachedSurface {
    pub(super) fn new(grid: &MeshGradient) -> Self {
        let evaluation =
            MeshColorEvaluation::resolve(grid.color_interpolation(), grid.color_space());
        Self {
            grid: grid.clone(),
            bounds: Arc::new(SurfaceBounds::build(grid, evaluation, None)),
            evaluation,
        }
    }

    pub(super) fn grid(&self) -> &MeshGradient {
        &self.grid
    }

    pub(super) fn bounds(&self) -> &Arc<SurfaceBounds> {
        &self.bounds
    }

    pub(super) fn evaluation(&self) -> MeshColorEvaluation {
        self.evaluation
    }

    pub(super) fn update(&mut self, grid: &MeshGradient) {
        if self.grid == *grid {
            return;
        }
        let evaluation =
            MeshColorEvaluation::resolve(grid.color_interpolation(), grid.color_space());
        if self.grid.dimensions() != grid.dimensions() {
            self.bounds = Arc::new(SurfaceBounds::build(grid, evaluation, None));
        } else {
            // Only vertex evaluation contributes a color term to tessellation.
            let vertex_space = |mode, mesh: &MeshGradient| {
                (mode == MeshColorEvaluation::Vertex).then_some(mesh.color_space())
            };
            let mut dirty = DirtyPatches::default();
            if vertex_space(self.evaluation, &self.grid) != vertex_space(evaluation, grid) {
                dirty.colors.fill(u32::MAX);
            }
            for (i, (old, new)) in self.grid.points().iter().zip(grid.points()).enumerate() {
                let (x, y) = (i % grid.width(), i / grid.width());
                if old.position != new.position {
                    // A bicubic patch reads a 4×4 neighborhood.
                    for row in
                        &mut dirty.geometry[y.saturating_sub(2)..(y + 2).min(grid.height() - 1)]
                    {
                        *row |= (0b1111 << x) >> 2;
                    }
                }
                if evaluation == MeshColorEvaluation::Vertex && old.color != new.color {
                    // Bilinear vertex colors use only the four corners.
                    for row in
                        &mut dirty.colors[y.saturating_sub(1)..(y + 1).min(grid.height() - 1)]
                    {
                        *row |= (0b11 << x) >> 1;
                    }
                }
            }
            if dirty != DirtyPatches::default() {
                self.bounds = Arc::new(SurfaceBounds::build(
                    grid,
                    evaluation,
                    Some((&self.bounds, &dirty)),
                ));
            }
        }
        self.grid.clone_from(grid);
        self.evaluation = evaluation;
    }
}

#[derive(Default, PartialEq)]
struct DirtyPatches {
    geometry: [u32; bevy_ui::MAX_MESH_GRADIENT_DIMENSION],
    colors: [u32; bevy_ui::MAX_MESH_GRADIENT_DIMENSION],
}

impl PatchBounds {
    fn geometry(
        values: &[[f64; 2]],
        width: usize,
        height: usize,
        column: usize,
        row: usize,
    ) -> Self {
        let patch = &build_interval_patch(values, width, height, column, row);
        let mut tangents = [DVec2::ZERO; 2];
        let mut uu = VectorBounds::new_empty();
        let mut uv = VectorBounds::new_empty();
        let mut vv = VectorBounds::new_empty();
        let mut edge_uu = [VectorBounds::new_empty(); 2];
        let mut edge_vv = [VectorBounds::new_empty(); 2];
        for y in 0..4 {
            for x in 0..2 {
                let derivative_uu = core::array::from_fn(|channel| {
                    patch[y * 4 + x + 2][channel]
                        .sub(patch[y * 4 + x + 1][channel].scale(2.0))
                        .add(patch[y * 4 + x][channel])
                        .scale(6.0)
                });
                uu.include(derivative_uu);
                if y == 0 {
                    edge_uu[0].include(derivative_uu);
                } else if y == 3 {
                    edge_uu[1].include(derivative_uu);
                }
                let derivative_vv = core::array::from_fn(|channel| {
                    patch[(x + 2) * 4 + y][channel]
                        .sub(patch[(x + 1) * 4 + y][channel].scale(2.0))
                        .add(patch[x * 4 + y][channel])
                        .scale(6.0)
                });
                vv.include(derivative_vv);
                if y == 0 {
                    edge_vv[0].include(derivative_vv);
                } else if y == 3 {
                    edge_vv[1].include(derivative_vv);
                }
            }
        }
        for y in 0..3 {
            for x in 0..3 {
                uv.include(core::array::from_fn(|channel| {
                    patch[(y + 1) * 4 + x + 1][channel]
                        .sub(patch[(y + 1) * 4 + x][channel])
                        .sub(patch[y * 4 + x + 1][channel])
                        .add(patch[y * 4 + x][channel])
                        .scale(9.0)
                }));
            }
        }

        // A cubic Bézier derivative is a quadratic with controls 3(P[i+1]-P[i]).
        // Keep both directions so rotating the node cannot swap the refinement axes.
        for y in 0..4 {
            for x in 0..3 {
                for (axis, i, step) in [(0, y * 4 + x, 1), (1, x * 4 + y, 4)] {
                    let delta = DVec2::from_array(core::array::from_fn(|c| {
                        let a = patch[i][c];
                        let b = patch[i + step][c];
                        (b.hi - a.lo).max(a.hi - b.lo)
                    }));
                    tangents[axis] = tangents[axis].max(delta);
                }
            }
        }
        Self {
            tangents: tangents.map(|v| v * 3.),
            uu,
            uv,
            vv,
            edge_uu,
            edge_vv,
            color_uv: 0.,
        }
    }
}

fn color_error(colors: &[[f64; 4]], width: usize, column: usize, row: usize) -> f64 {
    let color = |x: usize, y: usize| colors[y * width + x];
    let top_left = color(column, row);
    let top_right = color(column + 1, row);
    let bottom_left = color(column, row + 1);
    let bottom_right = color(column + 1, row + 1);
    (0..4)
        .map(|channel| {
            let mixed = Interval::from_exact_value(top_left[channel])
                .sub(Interval::from_exact_value(top_right[channel]))
                .sub(Interval::from_exact_value(bottom_left[channel]))
                .add(Interval::from_exact_value(bottom_right[channel]));
            mixed.lo.abs().max(mixed.hi.abs())
        })
        .fold(0.0, f64::max)
}

impl SurfaceBounds {
    #[cfg(test)]
    pub fn new(mesh: &MeshGradient) -> Self {
        Self::build(
            mesh,
            MeshColorEvaluation::resolve(mesh.color_interpolation(), mesh.color_space()),
            None,
        )
    }

    fn build(
        mesh: &MeshGradient,
        evaluation: MeshColorEvaluation,
        cached: Option<(&Self, &DirtyPatches)>,
    ) -> Self {
        let (width, height) = mesh.dimensions();
        let geometry_changed = cached.is_none_or(|(_, d)| d.geometry.iter().any(|&row| row != 0));
        let color_changed = cached.is_none_or(|(_, d)| d.colors.iter().any(|&row| row != 0));
        let values: SmallVec<[[f64; 2]; 16]> = if geometry_changed {
            mesh.points()
                .iter()
                .map(|p| p.position.as_dvec2().to_array())
                .collect()
        } else {
            SmallVec::new()
        };
        let colors: Option<SmallVec<[[f64; 4]; 16]>> =
            (color_changed && evaluation == MeshColorEvaluation::Vertex).then(|| {
                mesh.points()
                    .iter()
                    .map(|p| mesh.color_space().to_components(p.color).map(f64::from))
                    .collect()
            });
        let patches = (0..(width - 1) * (height - 1))
            .map(|index| {
                let (x, y) = (index % (width - 1), index / (width - 1));
                let bit = 1 << x;
                let mut patch = match cached {
                    Some((old, d)) if d.geometry[y] & bit == 0 => old.patches[index],
                    _ => PatchBounds::geometry(&values, width, height, x, y),
                };
                patch.color_uv = match cached {
                    Some((old, d)) if d.colors[y] & bit == 0 => old.patches[index].color_uv,
                    _ => colors
                        .as_ref()
                        .map_or(0., |colors| color_error(colors, width, x, y)),
                };
                patch
            })
            .collect();
        Self {
            width,
            height,
            patches,
        }
    }

    fn update_screen(&self, axes: [DVec2; 2], screen: &mut ScreenBounds, previous: Option<&Self>) {
        // The triangle inequality bounds each projected tangent even with shear.
        let axis_lengths = DVec2::new(axes[0].length(), axes[1].length());
        screen.width = self.width;
        screen.height = self.height;
        // Compare with the last projected surface, which can differ from the
        // last extracted surface when a frame was clipped or skipped.
        let previous = previous.filter(|old| old.width == self.width && old.height == self.height);
        screen
            .patches
            .resize(self.patches.len(), ScreenPatchBounds::default());
        for (index, (out, patch)) in screen.patches.iter_mut().zip(&self.patches).enumerate() {
            if previous.is_some_and(|old| old.patches[index] == *patch) {
                continue;
            }
            *out = ScreenPatchBounds {
                extent: if patch.color_uv > 0.0 {
                    DVec2::from_array(patch.tangents.map(|tangent| tangent.dot(axis_lengths)))
                } else {
                    DVec2::ZERO
                },
                uu: patch.uu.compute_transformed_length_bound(axes),
                uv: patch.uv.compute_transformed_length_bound(axes),
                vv: patch.vv.compute_transformed_length_bound(axes),
                edge_uu: patch
                    .edge_uu
                    .map(|bound| bound.compute_transformed_length_bound(axes)),
                edge_vv: patch
                    .edge_vv
                    .map(|bound| bound.compute_transformed_length_bound(axes)),
                color_uv: patch.color_uv,
            };
        }
    }

    #[cfg(test)]
    fn estimate_error_bound(&self, topology: &TopologyKey, axes: [DVec2; 2]) -> ErrorBound {
        let mut screen = ScreenBounds::default();
        self.update_screen(axes, &mut screen, None);
        screen.estimate_error_bound(topology)
    }
}

impl ScreenPatchBounds {
    fn can_use_single_cell(&self) -> bool {
        // Only skip the interior samples for effectively affine geometry
        // and color. The mixed color term is zero for fragment shading.
        self.color_uv <= 1e-5 && self.base_error(1, 1).geometry <= 0.001
    }

    fn minimum_factor(&self) -> U8Vec2 {
        if self.can_use_single_cell() {
            U8Vec2::ONE
        } else {
            U8Vec2::splat(BASE_SUBDIVISIONS as u8)
        }
    }

    fn cell_shape_error(&self, columns: usize, rows: usize) -> f64 {
        (self.extent.x / columns as f64 - self.extent.y / rows as f64).abs()
    }

    // Keep repeated error estimates in the subdivision loop for dense grids.
    #[inline(always)]
    fn base_error(&self, columns: usize, rows: usize) -> ErrorBound {
        let columns = columns as f64;
        let rows = rows as f64;
        let uu = multiply_round_up(self.uu, 0.125 / (columns * columns));
        let uv = multiply_round_up(self.uv, 0.25 / (columns * rows));
        let vv = multiply_round_up(self.vv, 0.125 / (rows * rows));
        // The long axis of a thin cell can still show interpolation error.
        let color = if self.extent.x / columns <= 1.0 && self.extent.y / rows <= 1.0 {
            0.0
        } else {
            multiply_round_up(self.color_uv, 0.25 / (columns * rows))
        };
        ErrorBound {
            geometry: add_round_up(add_round_up(uu, uv), vv),
            color,
        }
    }
}

impl ScreenBounds {
    fn minimum_topology(&self) -> TopologyKey {
        TopologyKey {
            width: self.width,
            height: self.height,
            factors: self
                .patches
                .iter()
                .map(ScreenPatchBounds::minimum_factor)
                .collect(),
        }
    }

    fn estimate_base_patch_error(
        &self,
        column: usize,
        row: usize,
        topology: &TopologyKey,
    ) -> ErrorBound {
        let [u, v] = topology.subdivisions(column, row);
        self.patches[topology.compute_patch_index(column, row)].base_error(u, v)
    }

    fn estimate_patch_error(
        &self,
        column: usize,
        row: usize,
        topology: &TopologyKey,
    ) -> ErrorBound {
        let base = self.estimate_base_patch_error(column, row, topology);
        let mut snap = 0.0_f64;
        topology.for_each_coarser_edge(column, row, |edge| {
            let neighbor = &self.patches[edge.neighbor];
            let curvature = if edge.axis == 0 {
                neighbor.edge_uu[1 - edge.side]
            } else {
                neighbor.edge_vv[1 - edge.side]
            };
            let subdivisions = edge.subdivisions as f64;
            snap = snap.max(multiply_round_up(
                curvature,
                0.125 / (subdivisions * subdivisions),
            ));
        });
        ErrorBound {
            geometry: add_round_up(base.geometry, snap),
            color: base.color,
        }
    }

    fn compute_error_score(&self, topology: &TopologyKey) -> ErrorScore {
        self.compute_error_score_with(topology, Self::estimate_patch_error)
    }

    fn compute_base_error_score(&self, topology: &TopologyKey) -> ErrorScore {
        self.compute_error_score_with(topology, Self::estimate_base_patch_error)
    }

    fn compute_error_score_with(
        &self,
        topology: &TopologyKey,
        estimate_error: fn(&Self, usize, usize, &TopologyKey) -> ErrorBound,
    ) -> ErrorScore {
        let mut bound = ErrorBound {
            geometry: 0.0,
            color: 0.0,
        };
        let mut maximum_severity = 0.0_f64;
        let mut sum = 0.0_f64;
        let mut shape = 0.0_f64;
        let mut worst_patch = [0, 0];
        for row in 0..self.height - 1 {
            for column in 0..self.width - 1 {
                let patch_error = estimate_error(self, column, row, topology);
                let severity = patch_error.compute_severity();
                if severity > maximum_severity {
                    maximum_severity = severity;
                    worst_patch = [column, row];
                }
                bound.geometry = bound.geometry.max(patch_error.geometry);
                bound.color = bound.color.max(patch_error.color);
                sum += severity;
                let patch = self.patches[row * (self.width - 1) + column];
                let [u, v] = topology.subdivisions(column, row);
                shape += patch.cell_shape_error(u, v);
            }
        }
        ErrorScore {
            bound,
            maximum: maximum_severity,
            sum,
            shape,
            worst_patch,
        }
    }

    fn promote(&self, previous: &mut TopologyKey, previous_error: ErrorBound) -> ErrorBound {
        let chosen = self.refine(previous.clone(), 1.0, None);
        let error = if chosen == *previous {
            previous_error
        } else {
            *previous = chosen;
            self.estimate_error_bound(previous)
        };

        // Doubling one axis adds at most 64² triangles and 64 edge splits.
        // Only a tight triangle budget can strand factors on formerly busy patches.
        if error.meets_tolerance(1.0)
            || previous.count_triangles() + MAX_SUBDIVISIONS * (MAX_SUBDIVISIONS + 1)
                <= MAX_TRIANGLES
        {
            return error;
        }

        // A capped patch can dominate both scores. Break ties with the total
        // error so other patches can recover subdivisions after an edit.
        let minimum = self.minimum_topology();
        let fresh = self.refine(minimum, 1.0, None);
        let fresh_score = self.compute_error_score(&fresh);
        let retained = self.compute_error_score(previous);
        if (fresh_score.maximum, fresh_score.sum) < (retained.maximum, retained.sum) {
            *previous = fresh;
            fresh_score.bound
        } else {
            error
        }
    }

    fn refine(
        &self,
        topology: TopologyKey,
        fraction: f64,
        cap: Option<&TopologyKey>,
    ) -> TopologyKey {
        debug_assert!(cap.is_none_or(|limit| topology.fits_within(limit)));
        let mut topology = self.refine_base(topology, fraction, cap);
        loop {
            let current = self.compute_error_score(&topology);
            if current.bound.meets_tolerance(fraction) {
                return topology;
            }
            let [column, row] = current.worst_patch;
            if let Some(next) = self.refine_patch(&mut topology, column, row, cap) {
                topology.factors[next.index] = next.factor;
                continue;
            }

            // A capped patch still contributes to the reported error. It must
            // not prevent other patches from using the remaining budget.
            if topology.grid_triangles() + 2 > MAX_TRIANGLES {
                return topology;
            }
            let mut next = None;
            let mut worst = 0.0;
            for y in 0..self.height - 1 {
                for x in 0..self.width - 1 {
                    if [x, y] == current.worst_patch {
                        continue;
                    }
                    let error = self.estimate_patch_error(x, y, &topology);
                    if !error.meets_tolerance(fraction)
                        && error.compute_severity() > worst
                        && let Some(candidate) = self.refine_patch(&mut topology, x, y, cap)
                    {
                        next = Some(candidate);
                        worst = error.compute_severity();
                    }
                }
            }
            let Some(candidate) = next else {
                return topology;
            };
            topology.factors[candidate.index] = candidate.factor;
        }
    }

    fn refine_patch(
        &self,
        topology: &mut TopologyKey,
        column: usize,
        row: usize,
        cap: Option<&TopologyKey>,
    ) -> Option<Refinement> {
        let index = topology.compute_patch_index(column, row);
        let mut candidates = SmallVec::<[Refinement; 6]>::new();
        candidates.extend(
            [
                topology.try_double_subdivisions(index, 0),
                topology.try_double_subdivisions(index, 1),
            ]
            .into_iter()
            .flatten(),
        );
        topology.for_each_coarser_edge(column, row, |edge| {
            candidates.extend(topology.try_double_subdivisions(edge.neighbor, edge.axis));
        });
        self.find_best_refinement(topology, candidates, cap, Self::compute_error_score)
    }

    // Before edge snapping, each patch's error depends only on its own factors.
    // Stage the factors so the global pass can start from the original grid if
    // a hard limit forces patches to compete for the triangle budget.
    fn refine_base(
        &self,
        mut topology: TopologyKey,
        fraction: f64,
        cap: Option<&TopologyKey>,
    ) -> TopologyKey {
        const MAX_PATCHES: usize = (bevy_ui::MAX_MESH_GRADIENT_DIMENSION - 1).pow(2);
        let mut factors = [U8Vec2::ZERO; MAX_PATCHES];
        let mut triangles = 0;
        for (index, patch) in self.patches.iter().enumerate() {
            let column = index % (self.width - 1);
            let row = index / (self.width - 1);
            let [mut u, mut v] = topology.subdivisions(column, row);
            let [max_u, max_v] = cap.map_or([MAX_SUBDIVISIONS; 2], |limit| {
                limit.subdivisions(column, row)
            });
            while !patch.base_error(u, v).meets_tolerance(fraction) {
                let score = |u, v| {
                    (
                        patch.base_error(u, v).compute_severity(),
                        patch.cell_shape_error(u, v),
                    )
                };
                if u < max_u && (v == max_v || score(2 * u, v) <= score(u, 2 * v)) {
                    u *= 2;
                } else if v < max_v {
                    v *= 2;
                } else if cap.is_some() {
                    // A demotion cannot exceed the previous grid.
                    break;
                } else {
                    return self.refine_base_globally(topology, fraction, cap);
                }
            }
            triangles += 2 * u * v;
            if triangles > MAX_TRIANGLES {
                return self.refine_base_globally(topology, fraction, cap);
            }
            factors[index] = U8Vec2::new(u as u8, v as u8);
        }
        // Each patch has at most two previously visited neighbors.
        if triangles + 2 * self.patches.len() * MAX_SUBDIVISIONS > MAX_TRIANGLES {
            triangles += TopologyKey::stitch_count(&factors[..self.patches.len()], self.width - 1);
            if triangles > MAX_TRIANGLES {
                return self.refine_base_globally(topology, fraction, cap);
            }
        }
        topology
            .factors
            .copy_from_slice(&factors[..self.patches.len()]);
        topology
    }

    fn refine_base_globally(
        &self,
        mut topology: TopologyKey,
        fraction: f64,
        cap: Option<&TopologyKey>,
    ) -> TopologyKey {
        loop {
            let current = self.compute_base_error_score(&topology);
            if current.bound.meets_tolerance(fraction) {
                return topology;
            }
            let [column, row] = current.worst_patch;
            let index = topology.compute_patch_index(column, row);
            let candidates = [
                topology.try_double_subdivisions(index, 0),
                topology.try_double_subdivisions(index, 1),
            ]
            .into_iter()
            .flatten();
            let Some(candidate) = self.find_best_refinement(
                &mut topology,
                candidates,
                cap,
                Self::compute_base_error_score,
            ) else {
                return topology;
            };
            topology.factors[candidate.index] = candidate.factor;
        }
    }

    fn find_best_refinement(
        &self,
        topology: &mut TopologyKey,
        candidates: impl IntoIterator<Item = Refinement>,
        cap: Option<&TopologyKey>,
        compute_score: impl Fn(&Self, &TopologyKey) -> ErrorScore,
    ) -> Option<Refinement> {
        let mut best: Option<(Refinement, ErrorScore, usize)> = None;
        for candidate in candidates {
            // Score each change against the same grid without copying all patch factors.
            let Refinement { index, factor } = candidate;
            // The input topology already fits the cap. Only this patch changed.
            if cap.is_some_and(|limit| !factor.cmple(limit.factors[index]).all()) {
                continue;
            }
            let old = core::mem::replace(&mut topology.factors[index], factor);
            let count = topology.count_triangles();
            if count <= MAX_TRIANGLES {
                let score = compute_score(self, topology);
                if best.as_ref().is_none_or(|(_, best_score, best_count)| {
                    score
                        .maximum
                        .total_cmp(&best_score.maximum)
                        .then_with(|| score.sum.total_cmp(&best_score.sum))
                        .then_with(|| score.shape.total_cmp(&best_score.shape))
                        .then_with(|| count.cmp(best_count))
                        .is_lt()
                }) {
                    best = Some((candidate, score, count));
                }
            }
            topology.factors[index] = old;
        }
        best.map(|(change, _, _)| change)
    }

    fn estimate_error_bound(&self, topology: &TopologyKey) -> ErrorBound {
        self.compute_error_score(topology).bound
    }
}

/// Both operands are nonnegative upper bounds. One outward rounding step makes
/// the result an upper bound of their exact IEEE-754 operation.
fn multiply_round_up(left: f64, right: f64) -> f64 {
    (left * right).next_up()
}

fn add_round_up(left: f64, right: f64) -> f64 {
    (left + right).next_up()
}

fn compute_length_upper_bound(value: DVec2) -> f64 {
    Interval::from_exact_value(value.x.abs())
        .scale(value.x.abs())
        .add(Interval::from_exact_value(value.y.abs()).scale(value.y.abs()))
        .hi
        .sqrt()
        .next_up()
}

fn build_interval_patch<const N: usize>(
    values: &[[f64; N]],
    width: usize,
    height: usize,
    column: usize,
    row: usize,
) -> IntervalPatch<N> {
    fn sample<const N: usize>(
        values: &[[f64; N]],
        width: usize,
        height: usize,
        x: isize,
        y: isize,
    ) -> IntervalPoint<N> {
        let sample_row = |y: usize| {
            let sample_control_interval =
                |x: usize| values[y * width + x].map(Interval::from_exact_value);
            if x < 0 {
                core::array::from_fn(|channel| {
                    sample_control_interval(0)[channel]
                        .scale(2.0)
                        .sub(sample_control_interval(1)[channel])
                })
            } else if x >= width as isize {
                core::array::from_fn(|channel| {
                    sample_control_interval(width - 1)[channel]
                        .scale(2.0)
                        .sub(sample_control_interval(width - 2)[channel])
                })
            } else {
                sample_control_interval(x as usize)
            }
        };
        if y < 0 {
            let first = sample_row(0);
            let second = sample_row(1);
            core::array::from_fn(|channel| first[channel].scale(2.0).sub(second[channel]))
        } else if y >= height as isize {
            let last = sample_row(height - 1);
            let previous = sample_row(height - 2);
            core::array::from_fn(|channel| last[channel].scale(2.0).sub(previous[channel]))
        } else {
            sample_row(y as usize)
        }
    }
    fn convert_catmull_rom_to_bezier<const N: usize>(
        p: [IntervalPoint<N>; 4],
    ) -> [IntervalPoint<N>; 4] {
        [
            p[1],
            core::array::from_fn(|i| p[1][i].add(p[2][i].sub(p[0][i]).divide_by_six())),
            core::array::from_fn(|i| p[2][i].sub(p[3][i].sub(p[1][i]).divide_by_six())),
            p[2],
        ]
    }
    let rows: [[IntervalPoint<N>; 4]; 4] = core::array::from_fn(|y| {
        convert_catmull_rom_to_bezier(core::array::from_fn(|x| {
            sample(
                values,
                width,
                height,
                column as isize + x as isize - 1,
                row as isize + y as isize - 1,
            )
        }))
    });
    let columns: [[IntervalPoint<N>; 4]; 4] = core::array::from_fn(|x| {
        convert_catmull_rom_to_bezier(core::array::from_fn(|y| rows[y][x]))
    });
    core::array::from_fn(|i| columns[i % 4][i / 4])
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_color::Color;
    use bevy_math::Vec2;
    use bevy_ui::{InColorSpace, InterpolationColorSpace, MeshGradientPoint};

    fn create_surface_bounds(mesh: &MeshGradient) -> Arc<SurfaceBounds> {
        Arc::new(SurfaceBounds::new(mesh))
    }

    fn build_reference_interval_patches(mesh: &MeshGradient) -> SmallVec<[IntervalPatch<6>; 9]> {
        let values: SmallVec<[Point; 16]> = mesh
            .points()
            .iter()
            .map(|point| {
                let color = mesh.color_space().to_components(point.color);
                [
                    point.position.x as f64,
                    point.position.y as f64,
                    color[0] as f64,
                    color[1] as f64,
                    color[2] as f64,
                    color[3] as f64,
                ]
            })
            .collect();
        (0..mesh.height() - 1)
            .flat_map(|row| (0..mesh.width() - 1).map(move |column| (column, row)))
            .map(|(column, row)| {
                build_interval_patch(&values, mesh.width(), mesh.height(), column, row)
            })
            .collect()
    }

    fn build_reference_patches(mesh: &MeshGradient) -> Vec<Patch> {
        build_reference_interval_patches(mesh)
            .into_iter()
            .map(|patch| patch.map(|p| p.map(|v| v.lo + (v.hi - v.lo) * 0.5)))
            .collect()
    }

    fn create_test_mesh(
        size: usize,
        displacement: f32,
        contrast: f32,
        space: InterpolationColorSpace,
    ) -> MeshGradient {
        let mut points = Vec::new();
        for y in 0..size {
            for x in 0..size {
                let mut position = Vec2::new(x as f32, y as f32) / (size - 1) as f32;
                if x == size / 2 && y == size / 2 && size > 2 {
                    position.x += displacement;
                }
                points.push(MeshGradientPoint::new(
                    position,
                    Color::linear_rgba(position.x * contrast, position.y * contrast, 0.3, 0.7),
                ));
            }
        }
        MeshGradient::try_from_vec(size, size, points)
            .unwrap()
            .in_color_space(space)
    }

    fn create_checkerboard_mesh(
        contrast: f32,
        space: InterpolationColorSpace,
        interpolation: MeshGradientColorInterpolation,
    ) -> MeshGradient {
        let bright = Color::linear_rgb(contrast, 0.0, 0.0);
        let dark = Color::linear_rgb(0.0, 0.0, 0.0);
        MeshGradient::from_colors([[dark, bright], [bright, dark]])
            .in_color_space(space)
            .with_color_interpolation(interpolation)
    }

    fn create_screen_axes(size: f64) -> [DVec2; 2] {
        [DVec2::X * size, DVec2::Y * size]
    }

    type ShaderPoint = [f32; 6];

    fn build_shader_control_values(mesh: &MeshGradient) -> Vec<ShaderPoint> {
        mesh.points()
            .iter()
            .map(|point| {
                let color = mesh.color_space().to_components(point.color);
                [
                    point.position.x,
                    point.position.y,
                    color[0],
                    color[1],
                    color[2],
                    color[3],
                ]
            })
            .collect()
    }

    fn sample_shader_control(
        values: &[ShaderPoint],
        width: usize,
        height: usize,
        x: isize,
        y: isize,
    ) -> ShaderPoint {
        fn sample_shader_row(
            values: &[ShaderPoint],
            width: usize,
            x: isize,
            y: usize,
        ) -> ShaderPoint {
            let read_point = |x| values[y * width + x];
            if x < 0 {
                core::array::from_fn(|channel| {
                    2.0 * read_point(0)[channel] - read_point(1)[channel]
                })
            } else if x >= width as isize {
                core::array::from_fn(|channel| {
                    2.0 * read_point(width - 1)[channel] - read_point(width - 2)[channel]
                })
            } else {
                read_point(x as usize)
            }
        }
        if y < 0 {
            let a = sample_shader_row(values, width, x, 0);
            let b = sample_shader_row(values, width, x, 1);
            core::array::from_fn(|channel| 2.0 * a[channel] - b[channel])
        } else if y >= height as isize {
            let a = sample_shader_row(values, width, x, height - 1);
            let b = sample_shader_row(values, width, x, height - 2);
            core::array::from_fn(|channel| 2.0 * a[channel] - b[channel])
        } else {
            sample_shader_row(values, width, x, y as usize)
        }
    }

    fn evaluate_shader_cubic(
        p0: ShaderPoint,
        p1: ShaderPoint,
        p2: ShaderPoint,
        p3: ShaderPoint,
        t: f32,
    ) -> ShaderPoint {
        if t == 0.0 {
            return p1;
        }
        if t == 1.0 {
            return p2;
        }
        core::array::from_fn(|channel| {
            0.5 * (2.0 * p1[channel]
                + (-p0[channel] + p2[channel]) * t
                + (2.0 * p0[channel] - 5.0 * p1[channel] + 4.0 * p2[channel] - p3[channel]) * t * t
                + (-p0[channel] + 3.0 * p1[channel] - 3.0 * p2[channel] + p3[channel]) * t * t * t)
        })
    }

    fn evaluate_shader_surface(
        mesh: &MeshGradient,
        column: usize,
        row: usize,
        uv: Vec2,
    ) -> ShaderPoint {
        let values = build_shader_control_values(mesh);
        let rows: [ShaderPoint; 4] = core::array::from_fn(|y| {
            evaluate_shader_cubic(
                sample_shader_control(
                    &values,
                    mesh.width(),
                    mesh.height(),
                    column as isize - 1,
                    row as isize + y as isize - 1,
                ),
                sample_shader_control(
                    &values,
                    mesh.width(),
                    mesh.height(),
                    column as isize,
                    row as isize + y as isize - 1,
                ),
                sample_shader_control(
                    &values,
                    mesh.width(),
                    mesh.height(),
                    column as isize + 1,
                    row as isize + y as isize - 1,
                ),
                sample_shader_control(
                    &values,
                    mesh.width(),
                    mesh.height(),
                    column as isize + 2,
                    row as isize + y as isize - 1,
                ),
                uv.x,
            )
        });
        evaluate_shader_cubic(rows[0], rows[1], rows[2], rows[3], uv.y)
    }

    #[test]
    fn shader_f32_surface_agrees_with_cpu_reference_and_shares_exact_edges() {
        for space in [
            InterpolationColorSpace::LinearRgba,
            InterpolationColorSpace::Srgba,
            InterpolationColorSpace::Oklaba,
        ] {
            for size in [2, 3, 16] {
                let grid = create_test_mesh(size, 0.02 / (size - 1) as f32, 4.0, space);
                let reference = build_reference_patches(&grid);
                for row in 0..size - 1 {
                    for column in 0..size - 1 {
                        let patch = &reference[row * (size - 1) + column];
                        for uv in [
                            Vec2::ZERO,
                            Vec2::new(0.125, 0.75),
                            Vec2::new(0.5, 0.5),
                            Vec2::new(0.875, 0.25),
                            Vec2::ONE,
                        ] {
                            let gpu = evaluate_shader_surface(&grid, column, row, uv);
                            let cpu = evaluate_reference_patch(patch, uv.as_dvec2());
                            for channel in 0..6 {
                                let tolerance = 2e-5 * (1.0 + cpu[channel].abs());
                                assert!(
                                    (f64::from(gpu[channel]) - cpu[channel]).abs() <= tolerance,
                                    "{space:?} {size}x{size} patch ({column},{row}) {uv:?} channel {channel}: gpu={} cpu={}",
                                    gpu[channel],
                                    cpu[channel],
                                );
                            }
                        }
                        if column + 1 < size - 1 {
                            let left =
                                evaluate_shader_surface(&grid, column, row, Vec2::new(1.0, 0.375));
                            let right = evaluate_shader_surface(
                                &grid,
                                column + 1,
                                row,
                                Vec2::new(0.0, 0.375),
                            );
                            assert_eq!(left.map(f32::to_bits), right.map(f32::to_bits));
                        }
                        if row + 1 < size - 1 {
                            let top =
                                evaluate_shader_surface(&grid, column, row, Vec2::new(0.625, 1.0));
                            let bottom = evaluate_shader_surface(
                                &grid,
                                column,
                                row + 1,
                                Vec2::new(0.625, 0.0),
                            );
                            assert_eq!(top.map(f32::to_bits), bottom.map(f32::to_bits));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn affine_minimum_and_curvature_resize_promotion() {
        let affine = create_surface_bounds(&create_test_mesh(
            2,
            0.0,
            1.0,
            InterpolationColorSpace::LinearRgba,
        ));
        assert_eq!(
            QualityState::default()
                .update(&affine, create_screen_axes(4096.0))
                .key
                .find_maximum_subdivisions(),
            1
        );
        let curved = create_surface_bounds(&create_test_mesh(
            3,
            0.04,
            1.0,
            InterpolationColorSpace::LinearRgba,
        ));
        let mut state = QualityState::default();
        let small = state.update(&curved, create_screen_axes(256.0)).key.clone();
        let large = state.update(&curved, create_screen_axes(4096.0));
        assert!(small.find_maximum_subdivisions() > 1);
        assert!(large.key.count_triangles() > small.count_triangles());
        assert!(large.error.meets_tolerance(1.0));
    }

    #[test]
    fn single_cell_restores_detail_on_edits_and_waits_to_coarsen() {
        let flat = create_surface_bounds(&create_checkerboard_mesh(
            0.0,
            InterpolationColorSpace::LinearRgba,
            MeshGradientColorInterpolation::Vertex,
        ));
        let mixed = create_surface_bounds(&create_checkerboard_mesh(
            0.001,
            InterpolationColorSpace::LinearRgba,
            MeshGradientColorInterpolation::Vertex,
        ));
        let axes = create_screen_axes(512.0);
        let mut state = QualityState::default();
        assert_eq!(state.update(&flat, axes).key.count_triangles(), 2);
        // Even a mixed term below the ordinary error limit needs the 2×2 baseline.
        assert_eq!(state.update(&mixed, axes).key.count_triangles(), 8);
        for _ in 1..DEMOTION_FRAMES {
            assert_eq!(state.update(&flat, axes).key.count_triangles(), 8);
        }
        assert_eq!(state.update(&flat, axes).key.count_triangles(), 2);
    }

    #[test]
    fn single_cell_rechecks_curvature_after_resize() {
        let mesh = create_test_mesh(3, 0.00001, 0.0, InterpolationColorSpace::LinearRgba);
        let bounds = create_surface_bounds(&mesh);
        let mut state = QualityState::default();
        assert_eq!(
            state
                .update(&bounds, create_screen_axes(1.0))
                .key
                .count_triangles(),
            8
        );
        assert_eq!(
            state
                .update(&bounds, create_screen_axes(4096.0))
                .key
                .count_triangles(),
            32
        );
    }

    #[test]
    fn vertex_color_error_refines_only_resolvable_mixed_color() {
        for space in [
            InterpolationColorSpace::LinearRgba,
            InterpolationColorSpace::Srgba,
            InterpolationColorSpace::Oklaba,
        ] {
            let vivid = create_surface_bounds(&create_checkerboard_mesh(
                1.0,
                space,
                MeshGradientColorInterpolation::Vertex,
            ));
            let mut chosen_state = QualityState::default();
            let chosen = chosen_state.update(&vivid, create_screen_axes(512.0));
            assert_eq!(chosen.key.subdivisions(0, 0)[0], 4);
            assert_eq!(chosen.key.subdivisions(0, 0)[1], 4);
            assert!(chosen.error.color <= COLOR_LIMIT.next_up());

            let mut subpixel_state = QualityState::default();
            let subpixel = subpixel_state.update(&vivid, create_screen_axes(1.0));
            assert_eq!(subpixel.key.find_maximum_subdivisions(), BASE_SUBDIVISIONS);

            let quiet = create_surface_bounds(&create_checkerboard_mesh(
                0.001,
                space,
                MeshGradientColorInterpolation::Vertex,
            ));
            assert_eq!(
                QualityState::default()
                    .update(&quiet, create_screen_axes(512.0))
                    .key
                    .find_maximum_subdivisions(),
                BASE_SUBDIVISIONS
            );

            let bicubic = create_surface_bounds(&create_checkerboard_mesh(
                1.0,
                space,
                MeshGradientColorInterpolation::Bicubic,
            ));
            assert_eq!(
                QualityState::default()
                    .update(&bicubic, create_screen_axes(512.0))
                    .key
                    .find_maximum_subdivisions(),
                1
            );
        }
    }

    #[test]
    fn hue_color_paths_use_normalized_transport_and_geometry_only_tessellation() {
        for space in [
            InterpolationColorSpace::Hsva,
            InterpolationColorSpace::HsvaLong,
        ] {
            let mut grid = create_test_mesh(2, 0.0, 1.0, space);
            for hue in [10.0, 350.0] {
                let color = grid
                    .color_space()
                    .to_components(Color::hsva(hue, 0.7, 0.8, 0.5));
                for (actual, expected) in color.into_iter().zip([hue / 360.0, 0.7, 0.8, 0.5]) {
                    assert!((actual - expected).abs() < 1e-5);
                }
            }
            let before = create_surface_bounds(&grid);
            let mut before_state = QualityState::default();
            let before = before_state.update(&before, create_screen_axes(4096.0));
            grid.points_mut()[0].color = Color::hsva(350.0, 1.0, 1.0, 1.0);
            let after = create_surface_bounds(&grid);
            let mut after_state = QualityState::default();
            let after = after_state.update(&after, create_screen_axes(4096.0));
            assert_eq!(before.key, after.key);
            assert_eq!(after.key.find_maximum_subdivisions(), 1);
            assert_eq!(after.error.color, 0.0);
        }
    }

    #[test]
    fn bicubic_color_does_not_drive_geometry_tessellation_and_scale_is_physical() {
        assert_eq!(
            compute_physical_axes(Vec2::splat(256.0), Mat2::IDENTITY),
            create_screen_axes(256.0)
        );
        let mut quiet_mesh = create_test_mesh(3, 0.04, 0.0, InterpolationColorSpace::LinearRgba);
        quiet_mesh.set_color_interpolation(MeshGradientColorInterpolation::Bicubic);
        let mut vivid_mesh = create_test_mesh(3, 0.04, 8.0, InterpolationColorSpace::LinearRgba);
        vivid_mesh.set_color_interpolation(MeshGradientColorInterpolation::Bicubic);
        let quiet = create_surface_bounds(&quiet_mesh);
        let vivid = create_surface_bounds(&vivid_mesh);
        let mut a_state = QualityState::default();
        let a = a_state.update(&quiet, create_screen_axes(1.0));
        let mut b_state = QualityState::default();
        let b = b_state.update(&vivid, create_screen_axes(1.0));
        assert_eq!(b.key, a.key);
        let topology = TopologyKey::new_uniform(3, 3, 8);
        let rotated = [DVec2::Y * 512.0, -DVec2::X * 512.0];
        assert_eq!(
            vivid
                .estimate_error_bound(&topology, create_screen_axes(512.0))
                .geometry,
            vivid.estimate_error_bound(&topology, rotated).geometry
        );
        assert_eq!(
            vivid
                .estimate_error_bound(&topology, create_screen_axes(256.0))
                .geometry
                * 2.0,
            vivid
                .estimate_error_bound(&topology, create_screen_axes(512.0))
                .geometry
        );
        assert!(
            vivid
                .estimate_error_bound(&topology, [DVec2::new(512.0, 512.0), DVec2::Y * 512.0])
                .geometry
                > vivid
                    .estimate_error_bound(&topology, create_screen_axes(512.0))
                    .geometry
        );
    }

    #[test]
    fn demotion_waits_eight_consecutive_frames() {
        let curved = create_surface_bounds(&create_test_mesh(
            3,
            0.04,
            0.0,
            InterpolationColorSpace::LinearRgba,
        ));
        let flat = create_surface_bounds(&create_test_mesh(
            3,
            0.0,
            0.0,
            InterpolationColorSpace::LinearRgba,
        ));
        let mut state = QualityState::default();
        let high = state
            .update(&curved, create_screen_axes(4096.0))
            .key
            .clone();
        for _ in 0..7 {
            assert_eq!(state.update(&flat, create_screen_axes(256.0)).key, &high);
        }
        state.update(&curved, create_screen_axes(4096.0));
        for _ in 0..7 {
            assert_eq!(state.update(&flat, create_screen_axes(256.0)).key, &high);
        }
        assert_eq!(
            state
                .update(&flat, create_screen_axes(256.0))
                .key
                .find_maximum_subdivisions(),
            1
        );
    }

    #[test]
    fn demotion_accumulates_matching_candidates_across_input_changes() {
        let curved = create_surface_bounds(&create_test_mesh(
            3,
            0.04,
            0.0,
            InterpolationColorSpace::LinearRgba,
        ));
        let flat = create_test_mesh(3, 0.0, 0.0, InterpolationColorSpace::LinearRgba);
        let mut state = QualityState::default();
        let high = state
            .update(&curved, create_screen_axes(4096.0))
            .key
            .clone();
        let minimum = TopologyKey::new_uniform(3, 3, 1);
        assert!(high.count_triangles() > minimum.count_triangles());

        // Rebuilding bounds and resizing invalidate the numerical cache each
        // frame, but the same safe candidate must retain its demotion delay.
        for frame in 1..DEMOTION_FRAMES {
            let bounds = create_surface_bounds(&flat);
            let axes = create_screen_axes(256.0 + f64::from(frame));
            assert_eq!(state.update(&bounds, axes).key, &high);
        }
        assert_eq!(
            state
                .update(
                    &create_surface_bounds(&flat),
                    create_screen_axes(256.0 + f64::from(DEMOTION_FRAMES)),
                )
                .key,
            &minimum
        );
    }

    #[test]
    fn cached_surface_matches_rebuild_for_mixed_edits_and_mode_changes() {
        let mut mesh = create_test_mesh(8, 0.0, 0.0, InterpolationColorSpace::LinearRgba);
        let mut surface = CachedSurface::new(&mesh);
        for mode in [
            MeshGradientColorInterpolation::Bicubic,
            MeshGradientColorInterpolation::Vertex,
        ] {
            mesh.set_color_interpolation(mode);
            for space in [
                InterpolationColorSpace::LinearRgba,
                InterpolationColorSpace::Srgba,
                InterpolationColorSpace::Oklaba,
                InterpolationColorSpace::Hsla,
                InterpolationColorSpace::HslaLong,
                InterpolationColorSpace::Hsva,
                InterpolationColorSpace::HsvaLong,
                InterpolationColorSpace::Oklcha,
                InterpolationColorSpace::OklchaLong,
                InterpolationColorSpace::Okhsla,
                InterpolationColorSpace::OkhslaLong,
            ] {
                mesh.set_color_space(space);
                surface.update(&mesh);
                let before = Arc::clone(surface.bounds());
                mesh.points_mut()[45].color = Color::WHITE;
                surface.update(&mesh);
                let vertex =
                    mode == MeshGradientColorInterpolation::Vertex && !space.is_hue_based();
                assert_eq!(Arc::ptr_eq(&before, surface.bounds()), !vertex);
                assert_eq!(
                    surface
                        .bounds()
                        .patches
                        .iter()
                        .any(|patch| patch.color_uv > 0.),
                    vertex
                );
                assert!(surface.bounds().patches == SurfaceBounds::new(&mesh).patches);
                mesh.points_mut()[45].color = Color::BLACK;
                mesh.points_mut()[9].position.x += 0.001;
                surface.update(&mesh);
                assert_eq!(surface.grid(), &mesh);
                assert!(surface.bounds().patches == SurfaceBounds::new(&mesh).patches);
            }
        }
        let smaller = create_test_mesh(3, 0., 1., InterpolationColorSpace::Srgba);
        surface.update(&smaller);
        assert!(surface.bounds().patches == SurfaceBounds::new(&smaller).patches);
    }

    #[test]
    fn local_patch_updates_match_fresh_bounds_after_skipped_frames() {
        let mut mesh = create_test_mesh(8, 0.0, 1.0, InterpolationColorSpace::LinearRgba);
        let mut surface = CachedSurface::new(&mesh);
        let mut state = QualityState::default();
        let axes = create_screen_axes(1024.0);
        state.update(surface.bounds(), axes);

        // The middle surface is extracted but never projected (e.g. fully clipped).
        for index in [0, 27, 63] {
            mesh.points_mut()[index].position += Vec2::splat(0.005);
            mesh.points_mut()[index].color = Color::WHITE;
            surface.update(&mesh);
            let full = SurfaceBounds::new(&mesh);
            assert!(surface.bounds().patches == full.patches);
            if index != 27 {
                let actual = state.update(surface.bounds(), axes);
                let expected = full.estimate_error_bound(actual.key, axes);
                assert_eq!(actual.error.geometry, expected.geometry);
                assert_eq!(actual.error.color, expected.color);
            }
        }
    }

    #[test]
    fn cached_quality_matches_rebuilt_bounds_through_frame_transitions() {
        fn compare_frames(
            mesh: &MeshGradient,
            axes: [DVec2; 2],
            frames: usize,
            cached: &mut QualityState,
            rebuilt: &mut QualityState,
        ) -> (TopologyKey, ErrorBound, bool) {
            let bounds = create_surface_bounds(mesh);
            let mut last = None;
            for frame in 0..frames {
                let actual = cached.update(&bounds, axes);
                // A new immutable input on each frame forces all numerical
                // work, while preserving the same frame-history decisions.
                let expected = rebuilt.update(&create_surface_bounds(mesh), axes);
                assert_eq!(actual.key, expected.key, "frame {frame}");
                assert_eq!(
                    actual.error.geometry.to_bits(),
                    expected.error.geometry.to_bits()
                );
                assert_eq!(actual.error.color.to_bits(), expected.error.color.to_bits());
                assert_eq!(actual.report_cap, expected.report_cap, "frame {frame}");
                last = Some((actual.key.clone(), actual.error, actual.report_cap));
            }
            last.unwrap()
        }

        let mut cached = QualityState::default();
        let mut rebuilt = QualityState::default();
        let mut checker = create_test_mesh(16, 0.0, 0.0, InterpolationColorSpace::LinearRgba);
        for (index, point) in checker.points_mut().iter_mut().enumerate() {
            let red = ((index % 16 + index / 16) % 2) as f32;
            point.color = Color::linear_rgba(red, 0.0, 0.0, 1.0);
        }
        for (axes, frames) in [
            (create_screen_axes(512.0), 10),
            (create_screen_axes(4096.0), 3),
            ([-DVec2::X * 4096.0, DVec2::Y * 4096.0], 3),
            (create_screen_axes(16.0), 10),
        ] {
            compare_frames(&checker, axes, frames, &mut cached, &mut rebuilt);
        }
        let center = checker.points()[136].position;
        checker.points_mut()[136].position = center + Vec2::new(0.01, 0.0);
        compare_frames(
            &checker,
            create_screen_axes(512.0),
            10,
            &mut cached,
            &mut rebuilt,
        );
        checker.points_mut()[136].color = Color::WHITE;
        compare_frames(
            &checker,
            create_screen_axes(512.0),
            10,
            &mut cached,
            &mut rebuilt,
        );

        let curved = create_test_mesh(3, 0.1, 0.0, InterpolationColorSpace::LinearRgba);
        compare_frames(
            &curved,
            create_screen_axes(4096.0),
            3,
            &mut cached,
            &mut rebuilt,
        );
        let (demoted, _, _) = compare_frames(
            &curved,
            create_screen_axes(1.0),
            8,
            &mut cached,
            &mut rebuilt,
        );
        assert_eq!(demoted.find_maximum_subdivisions(), BASE_SUBDIVISIONS);

        let cap = create_test_mesh(16, 0.005, 1.0, InterpolationColorSpace::LinearRgba);
        let (_, capped_error, report_cap) =
            compare_frames(&cap, create_screen_axes(1e10), 1, &mut cached, &mut rebuilt);
        assert!(report_cap);
        assert!(!capped_error.meets_tolerance(1.0));
        let (_, _, report_cap) =
            compare_frames(&cap, create_screen_axes(1e10), 3, &mut cached, &mut rebuilt);
        assert!(!report_cap);
        let flat = create_test_mesh(2, 0.0, 0.0, InterpolationColorSpace::LinearRgba);
        compare_frames(&flat, create_screen_axes(1.0), 1, &mut cached, &mut rebuilt);
        let (_, _, report_cap) =
            compare_frames(&cap, create_screen_axes(1e10), 1, &mut cached, &mut rebuilt);
        assert!(!report_cap);
        compare_frames(
            &flat,
            create_screen_axes(1.0),
            120,
            &mut cached,
            &mut rebuilt,
        );
        let (_, _, report_cap) =
            compare_frames(&cap, create_screen_axes(1e10), 1, &mut cached, &mut rebuilt);
        assert!(report_cap);
    }

    #[test]
    fn changing_the_intermediate_demotion_candidate_restarts_the_delay() {
        let bounds = Arc::new(SurfaceBounds {
            width: 2,
            height: 2,
            patches: Box::new([PatchBounds {
                tangents: [DVec2::X, DVec2::Y],
                uu: VectorBounds::from_exact_value(DVec2::new(8.0, 0.0)),
                uv: VectorBounds::from_exact_value(DVec2::ZERO),
                vv: VectorBounds::from_exact_value(DVec2::ZERO),
                edge_uu: [VectorBounds::from_exact_value(DVec2::new(8.0, 0.0)); 2],
                edge_vv: [VectorBounds::from_exact_value(DVec2::ZERO); 2],
                color_uv: 0.0,
            }]),
        });
        let mut state = QualityState::default();
        assert_eq!(
            state
                .update(&bounds, create_screen_axes(500.0))
                .key
                .find_maximum_subdivisions(),
            16
        );
        let mut first = QualityState::default();
        first.update(&bounds, create_screen_axes(500.0));
        for _ in 1..DEMOTION_FRAMES {
            first.update(&bounds, create_screen_axes(20.0));
        }
        assert_eq!(
            first
                .update(&bounds, create_screen_axes(20.0))
                .key
                .find_maximum_subdivisions(),
            4
        );
        // Seven updates for a different eligible candidate (four subdivisions)
        // must not count towards accepting the next candidate (eight).
        for _ in 1..DEMOTION_FRAMES {
            assert_eq!(
                state
                    .update(&bounds, create_screen_axes(20.0))
                    .key
                    .find_maximum_subdivisions(),
                16
            );
        }
        // Four subdivisions meet the full limit, but only eight meet half.
        for _ in 0..7 {
            assert_eq!(
                state
                    .update(&bounds, create_screen_axes(50.0))
                    .key
                    .find_maximum_subdivisions(),
                16
            );
        }
        assert_eq!(
            state
                .update(&bounds, create_screen_axes(50.0))
                .key
                .find_maximum_subdivisions(),
            8
        );
    }

    #[test]
    fn alpha_alone_does_not_promote_geometry_quality() {
        let mut grid = create_test_mesh(3, 0.02, 0.0, InterpolationColorSpace::LinearRgba);
        let mut quiet_state = QualityState::default();
        let quiet = quiet_state.update(&create_surface_bounds(&grid), create_screen_axes(1.0));
        for point in grid.points_mut() {
            point.color = Color::linear_rgba(0.0, 0.0, 0.0, point.position.x);
        }
        let mut alpha_state = QualityState::default();
        let alpha = alpha_state.update(&create_surface_bounds(&grid), create_screen_axes(1.0));
        assert_eq!(alpha.key, quiet.key);
    }

    #[test]
    fn local_refinement_respects_anisotropic_demotion_limits() {
        let patch = ScreenPatchBounds {
            extent: DVec2::splat(512.0),
            color_uv: 2.0,
            ..Default::default()
        };
        let screen = ScreenBounds {
            width: 3,
            height: 2,
            patches: [patch, patch].into_iter().collect(),
        };
        let minimum = TopologyKey::new_uniform(3, 2, BASE_SUBDIVISIONS);
        let mut cap = minimum.clone();
        // The first patch cannot reach half tolerance. The second can refine
        // along its vertical axis even when its horizontal axis is capped.
        cap.factors[0] = U8Vec2::new(4, 4);
        cap.factors[1] = U8Vec2::new(2, 32);
        let chosen = screen.refine_base(minimum, 0.5, Some(&cap));
        assert_eq!(chosen.factors[0], U8Vec2::new(4, 4));
        assert_eq!(chosen.factors[1], U8Vec2::new(2, 16));
    }

    #[test]
    fn budget_fallback_restarts_from_the_original_topology() {
        // Sixteen fully refined patches fit exactly. A seventeenth requires
        // the global pass to distribute the budget across the whole grid.
        let mut screen = ScreenBounds {
            width: 6,
            height: 5,
            ..Default::default()
        };
        screen.patches.resize(
            20,
            ScreenPatchBounds {
                extent: DVec2::splat(512.0),
                color_uv: 512.0,
                ..Default::default()
            },
        );
        let initial = TopologyKey::new_uniform(6, 5, BASE_SUBDIVISIONS);
        let expected = screen.refine_base_globally(initial.clone(), 1.0, None);
        let chosen = screen.refine_base(initial, 1.0, None);
        assert_eq!(chosen, expected);
        assert!(chosen.count_triangles() <= MAX_TRIANGLES);
    }

    #[test]
    fn capped_patch_does_not_starve_a_distant_checkerboard() {
        for red in [0.0, 8192.0] {
            let points = [red, 0., 0., 1., 0., 0., 1., 0.]
                .into_iter()
                .enumerate()
                .map(|(i, r)| {
                    MeshGradientPoint::new(
                        Vec2::new((i % 4) as f32 / 3., (i / 4) as f32),
                        Color::linear_rgb(r, 0., 0.),
                    )
                })
                .collect();
            let bounds = create_surface_bounds(&MeshGradient::try_from_vec(4, 2, points).unwrap());
            let axes = [DVec2::X * 1536., DVec2::Y * 512.];
            // Start fresh so the normal case cannot pre-refine the last patch.
            let mut state = QualityState::default();
            let selection = state.update(&bounds, axes);
            let mut screen = ScreenBounds::default();
            bounds.update_screen(axes, &mut screen, None);
            let error = screen.estimate_patch_error(2, 0, selection.key);
            assert!(error.meets_tolerance(1.0), "{error:?} {:?}", selection.key);
            assert_eq!(selection.report_cap, red > 0.);
            assert!(selection.key.count_triangles() <= MAX_TRIANGLES);
        }
    }

    #[test]
    fn moving_contrast_reallocates_the_triangle_budget() {
        // A permanently capped corner must not lock the budget on the old side.
        for capped in [false, true] {
            let mut mesh = create_test_mesh(6, 0.0, 0.0, InterpolationColorSpace::LinearRgba);
            let mut state = QualityState::default();
            // Either half fits at full quality, but refining both exceeds the budget.
            for side in [0..3, 3..6] {
                for y in 0..6 {
                    for x in 0..6 {
                        let red = if x == 0 && y == 0 && capped {
                            8192.0
                        } else if side.contains(&x) && (x + y) % 2 == 0 {
                            256.0
                        } else {
                            0.0
                        };
                        mesh.points_mut()[y * 6 + x].color = Color::linear_rgba(red, 0.0, 0.0, 1.0);
                    }
                }
                let bounds = create_surface_bounds(&mesh);
                let axes = create_screen_axes(4096.0);
                let selection = state.update(&bounds, axes);
                let mut screen = ScreenBounds::default();
                bounds.update_screen(axes, &mut screen, None);
                for y in 0..5 {
                    for x in 0..5 {
                        let error = screen.estimate_patch_error(x, y, selection.key);
                        assert_eq!(
                            error.meets_tolerance(1.0),
                            !capped || (x, y) != (0, 0),
                            "patch ({x}, {y}): {error:?}"
                        );
                    }
                }
                assert!(selection.key.count_triangles() <= MAX_TRIANGLES);
                assert_eq!(selection.report_cap, capped && side.start == 0);
            }
        }
    }

    #[test]
    fn cap_is_visible_bounded_and_reported_once() {
        let bounds = create_surface_bounds(&create_test_mesh(
            16,
            0.005,
            1.0,
            InterpolationColorSpace::LinearRgba,
        ));
        let mut state = QualityState::default();
        let selection = state.update(&bounds, create_screen_axes(1e10));
        assert!(!selection.error.meets_tolerance(1.0));
        assert!(selection.report_cap);
        assert!(selection.key.count_triangles() <= MAX_TRIANGLES);
        assert!(selection.key.find_maximum_subdivisions() <= MAX_SUBDIVISIONS);
        assert!(!state.update(&bounds, create_screen_axes(1e10)).report_cap);
        state.update(&bounds, create_screen_axes(1.0));
        assert!(!state.update(&bounds, create_screen_axes(1e10)).report_cap);
    }

    #[test]
    fn hdr_color_changes_reuse_geometry_topology() {
        let mut hdr = create_test_mesh(3, 0.02, 1.0, InterpolationColorSpace::LinearRgba);
        for point in hdr.points_mut() {
            let p = point.position;
            point.color = Color::linear_rgba(100.0 + p.x, -100.0 - p.y, 0.5, 1.0);
        }
        let mut hdr_key_state = QualityState::default();
        let hdr_key = hdr_key_state
            .update(&create_surface_bounds(&hdr), create_screen_axes(4096.0))
            .key;
        let mut ordinary_key_state = QualityState::default();
        let ordinary_key = ordinary_key_state
            .update(
                &create_surface_bounds(&create_test_mesh(
                    3,
                    0.02,
                    1.0,
                    InterpolationColorSpace::LinearRgba,
                )),
                create_screen_axes(4096.0),
            )
            .key;
        assert_eq!(hdr_key, ordinary_key);
    }

    #[test]
    fn point_edits_reuse_selected_topology_and_grid_changes_reset_state() {
        let mut grid = create_test_mesh(3, 0.02, 1.0, InterpolationColorSpace::LinearRgba);
        let mut state = QualityState::default();
        let first = state
            .update(&create_surface_bounds(&grid), create_screen_axes(512.0))
            .key
            .clone();
        grid.points_mut()[4].position = Vec2::new(0.52001, 0.5);
        let next = state.update(&create_surface_bounds(&grid), create_screen_axes(512.0));
        assert_eq!(&first, next.key);
        let replacement = create_test_mesh(16, 0.0, 1.0, InterpolationColorSpace::LinearRgba);
        let changed = state.update(
            &create_surface_bounds(&replacement),
            create_screen_axes(512.0),
        );
        assert_eq!(changed.key.width, 16);
        assert_eq!(changed.key.find_maximum_subdivisions(), 1);
    }

    #[test]
    fn topology_uses_the_smallest_supported_index_format() {
        for (size, subdivisions) in [(3, 8), (5, 64)] {
            let key = TopologyKey::new_uniform(size, size, subdivisions);
            let topology = ParameterTopology::new(&key);
            assert_eq!(matches!(topology.indices, Indices::U16(_)), size == 3);
            assert_eq!(topology.indices.len(), key.count_triangles() * 3);
            assert_eq!(
                topology.indices.iter().max(),
                Some(topology.vertices.len() - 1)
            );
            let stride = subdivisions + 1;
            assert!(topology
                .indices
                .iter()
                .take(6)
                .eq([0, 1, stride + 1, 0, stride + 1, stride]));
        }
    }

    #[test]
    fn asymmetric_patch_limits_preserve_axis_order() {
        let mut cap = TopologyKey::new_uniform(2, 2, 1);
        cap.factors[0] = U8Vec2::new(4, 32);
        for (u, v, fits) in [(2, 32, true), (32, 2, false)] {
            let mut key = cap.clone();
            key.factors[0] = U8Vec2::new(u, v);
            assert_eq!(key.fits_within(&cap), fits);
            assert_eq!(key.count_triangles(), 128);
            let topology = ParameterTopology::new(&key);
            assert_eq!(topology.indices.len(), 384);
            assert_eq!(topology.vertices.len(), 99);
            assert_eq!(
                topology.vertices[0].unpack().2,
                [u32::from(u), u32::from(v)]
            );
        }
    }

    #[test]
    fn topology_packs_vertices_and_preserves_shared_edges() {
        assert_eq!(size_of::<ParameterVertex>(), 8);
        let key = TopologyKey::new_uniform(3, 3, 8);
        let topology = ParameterTopology::new(&key);
        assert_eq!(topology.indices.len() / 3, key.count_triangles());
        let stride = 9 * 9;
        for y in 0..=8 {
            let left = topology.vertices[y * 9 + 8];
            let right = topology.vertices[stride + y * 9];
            let (left_patch, left_uv, _, _) = left.unpack();
            let (right_patch, right_uv, _, _) = right.unpack();
            assert_eq!(
                left_patch[0] as f32 + left_uv[0],
                right_patch[0] as f32 + right_uv[0]
            );
            assert_eq!(left_uv[1].to_bits(), right_uv[1].to_bits());
        }
    }

    #[test]
    fn localized_curvature_refines_only_the_axes_that_need_it() {
        let bounds = Arc::new(SurfaceBounds {
            width: 3,
            height: 2,
            patches: Box::new([
                PatchBounds {
                    tangents: [DVec2::X, DVec2::Y],
                    uu: VectorBounds::from_exact_value(DVec2::new(1.0, 0.0)),
                    uv: VectorBounds::from_exact_value(DVec2::ZERO),
                    vv: VectorBounds::from_exact_value(DVec2::ZERO),
                    edge_uu: [VectorBounds::from_exact_value(DVec2::new(1.0, 0.0)); 2],
                    edge_vv: [VectorBounds::from_exact_value(DVec2::ZERO); 2],
                    color_uv: 0.0,
                },
                PatchBounds {
                    tangents: [DVec2::X, DVec2::Y],
                    uu: VectorBounds::from_exact_value(DVec2::ZERO),
                    uv: VectorBounds::from_exact_value(DVec2::ZERO),
                    vv: VectorBounds::from_exact_value(DVec2::ZERO),
                    edge_uu: [VectorBounds::from_exact_value(DVec2::ZERO); 2],
                    edge_vv: [VectorBounds::from_exact_value(DVec2::ZERO); 2],
                    color_uv: 0.0,
                },
            ]),
        });
        let mut selection_state = QualityState::default();
        let selection = selection_state.update(&bounds, create_screen_axes(1024.0));

        assert_eq!(selection.key.subdivisions(0, 0)[0], 8);
        assert_eq!(selection.key.subdivisions(1, 0)[0], 1);
        assert_eq!(selection.key.subdivisions(0, 0)[1], BASE_SUBDIVISIONS);
        assert_eq!(selection.key.count_triangles(), 35);
        assert_eq!(TopologyKey::new_uniform(3, 2, 8).count_triangles(), 256);
        assert!(selection.error.meets_tolerance(1.0));
    }

    #[test]
    fn snapping_error_and_refinement_follow_the_same_coarse_edge() {
        // Center patch of a 3×3 patch grid. Each tuple identifies a neighbor,
        // the axis along the shared edge and the side on the center patch.
        for (neighbor, axis, side) in [(3, 1, 0), (5, 1, 1), (1, 0, 0), (7, 0, 1)] {
            for (fine, coarse) in [(2u8, 1), (8, 2), (32, 4), (64, 1)] {
                let mut key = TopologyKey::new_uniform(4, 4, usize::from(fine));
                for factor in &mut key.factors {
                    factor[1 - axis] = 1;
                }
                key.factors[neighbor][axis] = coarse;
                let mut bounds = ScreenBounds {
                    width: 4,
                    height: 4,
                    patches: core::iter::repeat_n(ScreenPatchBounds::default(), 9).collect(),
                };
                // Give only the neighbor's facing edge a non-zero curvature.
                let adjacent = &mut bounds.patches[neighbor];
                if axis == 0 {
                    adjacent.edge_uu[1 - side] = 8.;
                } else {
                    adjacent.edge_vv[1 - side] = 8.;
                }
                let error = bounds.estimate_patch_error(1, 1, &key);
                let expected = 1.0 / f64::from(coarse).powi(2);
                assert!((error.geometry - expected).abs() < 1e-12);
                let change = bounds.refine_patch(&mut key, 1, 1, None).unwrap();
                assert_eq!(change.index, neighbor);
                assert_eq!(change.factor[axis], 2 * coarse);

                let mut snapped = 0;
                for vertex in ParameterTopology::new(&key).vertices {
                    let (patch, uv, grid, position) = vertex.unpack();
                    if patch != [1, 1] {
                        continue;
                    }
                    if uv[1 - axis] == side as f32 && uv[axis] > 0. && uv[axis] < 1. {
                        assert_eq!(position[axis], u32::from(coarse));
                        assert_eq!(position[1 - axis], grid[1 - axis]);
                        snapped += 1;
                    } else {
                        assert_eq!(position, grid);
                    }
                }
                assert_eq!(snapped, usize::from(fine) - 1);
            }
        }
    }

    #[test]
    fn thin_checkerboards_refine_along_the_visible_axis() {
        let bounds = create_surface_bounds(&create_checkerboard_mesh(
            1.,
            InterpolationColorSpace::LinearRgba,
            MeshGradientColorInterpolation::Vertex,
        ));
        for (w, h) in [(202., 1.5), (1.5, 202.), (3.75, 1.5)] {
            let mut quality = QualityState::default();
            let selection = quality.update(&bounds, [DVec2::X * w, DVec2::Y * h]);
            let [u, v] = selection.key.subdivisions(0, 0);
            assert!(
                0.5 / (u * v) as f64 <= COLOR_LIMIT || (w / u as f64 <= 1. && h / v as f64 <= 1.)
            );
            assert_eq!(u > v, w > h);
            for axes in [[DVec2::Y * w, -DVec2::X * h], [-DVec2::X * w, DVec2::Y * h]] {
                assert_eq!(
                    QualityState::default().update(&bounds, axes).key,
                    selection.key
                );
            }
        }
    }

    #[test]
    fn stitched_edges_have_identical_segments_on_both_sides() {
        // A coarse center with finer neighbors exercises both split edges
        // of each triangle, including the two edges meeting at a corner.
        for (fine, coarse) in [(2, 1), (8, 2), (32, 4), (64, 1)] {
            let mut key = TopologyKey::new_uniform(4, 4, fine);
            key.factors[4] = U8Vec2::splat(coarse);
            let mesh = ParameterTopology::new(&key);
            assert_eq!(mesh.indices.len(), key.count_triangles() * 3);
            let mut segments = bevy_platform::collections::HashMap::<_, i32>::default();
            let mut indices = mesh.indices.iter();
            while let Some(a) = indices.next() {
                let [a, b, c] = [a, indices.next().unwrap(), indices.next().unwrap()].map(|i| {
                    let (patch, uv, _, _) = mesh.vertices[i].unpack();
                    [
                        (patch[0] as f32 + uv[0]) * fine as f32,
                        (patch[1] as f32 + uv[1]) * fine as f32,
                    ]
                    .map(|v| v as i32)
                });
                assert!((b[0] - a[0]) * (c[1] - a[1]) > (b[1] - a[1]) * (c[0] - a[0]));
                for (p, q) in [(a, b), (b, c), (c, a)] {
                    if (0..2).any(|axis| {
                        p[axis] == q[axis] && (p[axis] == 0 || p[axis] == 3 * fine as i32)
                    }) {
                        continue;
                    }
                    *segments.entry((p.min(q), p.max(q))).or_insert(0) +=
                        if p < q { 1 } else { -1 };
                }
            }
            assert!(segments.values().all(|&balance| balance == 0));
        }
    }

    #[test]
    fn nonuniform_topology_snaps_fine_edges_to_coarse_chords() {
        let mut key = TopologyKey::new_uniform(3, 3, 1);
        key.factors[0] = U8Vec2::new(4, 4);
        let topology = ParameterTopology::new(&key);
        // A snapped edge never evaluates beyond the final chord, even
        // when the coarse neighbor consists of a single cell.
        for vertex in &topology.vertices {
            let (_, uv, subdivisions, snapped) = vertex.unpack();
            for axis in 0..2 {
                if snapped[axis] < subdivisions[axis] {
                    let segments = snapped[axis] as f32;
                    let end = (uv[axis] * segments).floor() + 1.0;
                    assert!(end <= segments);
                }
            }
        }
        let fine_right: Vec<_> = topology
            .vertices
            .iter()
            .filter(|vertex| {
                let (patch, uv, _, _) = vertex.unpack();
                patch == [0, 0] && uv[0] == 1.0 && uv[1] > 0.0 && uv[1] < 1.0
            })
            .collect();
        assert_eq!(fine_right.len(), 3);
        assert!(fine_right.iter().all(|vertex| {
            let (_, _, subdivisions, position_subdivisions) = vertex.unpack();
            subdivisions == [4, 4] && position_subdivisions == [4, 1]
        }));

        let fine_bottom: Vec<_> = topology
            .vertices
            .iter()
            .filter(|vertex| {
                let (patch, uv, _, _) = vertex.unpack();
                patch == [0, 0] && uv[1] == 1.0 && uv[0] > 0.0 && uv[0] < 1.0
            })
            .collect();
        assert_eq!(fine_bottom.len(), 3);
        assert!(fine_bottom.iter().all(|vertex| {
            let (_, _, subdivisions, position_subdivisions) = vertex.unpack();
            subdivisions == [4, 4] && position_subdivisions == [1, 4]
        }));

        assert!(topology
            .vertices
            .iter()
            .filter(|vertex| {
                let (patch, uv, _, _) = vertex.unpack();
                (patch == [1, 0] && uv[0] == 0.0) || (patch == [0, 1] && uv[1] == 0.0)
            })
            .all(|vertex| {
                let (_, _, subdivisions, position_subdivisions) = vertex.unpack();
                position_subdivisions == [1, 1] && subdivisions.contains(&1)
            }));
    }

    #[test]
    fn folded_editor_shape_uses_less_than_a_global_maximum_grid() {
        let mut points: Vec<_> = (0..20)
            .map(|index| {
                let column = index % 5;
                let row = index / 5;
                let position = Vec2::new(column as f32 / 4.0, row as f32 / 3.0);
                MeshGradientPoint::new(position, Color::WHITE)
            })
            .collect();
        points[7].position = Vec2::new(0.57, 0.405);
        points[8].position = Vec2::new(0.64, 0.233);
        points[12].position = Vec2::new(0.393, 0.49);
        let mesh = MeshGradient::try_from_vec(5, 4, points)
            .unwrap()
            .in_color_space(InterpolationColorSpace::Oklaba);
        let mut selection_state = QualityState::default();
        let selection = selection_state.update(
            &create_surface_bounds(&mesh),
            [DVec2::X * 1_125.0, DVec2::Y * 866.0],
        );
        let global = TopologyKey::new_uniform(5, 4, selection.key.find_maximum_subdivisions());

        assert!(
            selection.key.count_triangles() * 4 <= global.count_triangles() * 3,
            "adaptive={} global={} max={} error={:?}",
            selection.key.count_triangles(),
            global.count_triangles(),
            selection.key.find_maximum_subdivisions(),
            selection.error,
        );
        assert!(selection.key.count_triangles() <= MAX_TRIANGLES);
        assert!(selection.error.geometry <= GEOMETRY_LIMIT);
        assert!(selection.error.meets_tolerance(1.0));
    }

    fn evaluate_reference_patch(patch: &Patch, uv: DVec2) -> Point {
        fn compute_bernstein_weights(t: f64) -> [f64; 4] {
            [
                (1.0 - t).powi(3),
                3.0 * t * (1.0 - t).powi(2),
                3.0 * t * t * (1.0 - t),
                t.powi(3),
            ]
        }
        let x = compute_bernstein_weights(uv.x);
        let y = compute_bernstein_weights(uv.y);
        core::array::from_fn(|channel| {
            (0..16)
                .map(|i| patch[i][channel] * x[i % 4] * y[i / 4])
                .sum()
        })
    }

    fn evaluate_topology_vertex(
        patch: &Patch,
        uv: DVec2,
        column: usize,
        row: usize,
        topology: &TopologyKey,
    ) -> Point {
        let [columns, rows] = topology.subdivisions(column, row);
        let mut position_columns = columns;
        let mut position_rows = rows;
        if uv.y > 0.0 && uv.y < 1.0 {
            if uv.x == 0.0 && column > 0 {
                position_rows = position_rows.min(topology.subdivisions(column - 1, row)[1]);
            }
            if uv.x == 1.0 && column + 1 < topology.width - 1 {
                position_rows = position_rows.min(topology.subdivisions(column + 1, row)[1]);
            }
        }
        if uv.x > 0.0 && uv.x < 1.0 {
            if uv.y == 0.0 && row > 0 {
                position_columns = position_columns.min(topology.subdivisions(column, row - 1)[0]);
            }
            if uv.y == 1.0 && row + 1 < topology.height - 1 {
                position_columns = position_columns.min(topology.subdivisions(column, row + 1)[0]);
            }
        }
        let (start, end, weight) = if position_columns < columns {
            let grid = uv.x * position_columns as f64;
            let segment = grid.floor();
            (
                uv.with_x(segment / position_columns as f64),
                uv.with_x((segment + 1.0) / position_columns as f64),
                grid.fract(),
            )
        } else if position_rows < rows {
            let grid = uv.y * position_rows as f64;
            let segment = grid.floor();
            (
                uv.with_y(segment / position_rows as f64),
                uv.with_y((segment + 1.0) / position_rows as f64),
                grid.fract(),
            )
        } else {
            return evaluate_reference_patch(patch, uv);
        };
        let start = evaluate_reference_patch(patch, start);
        let end = evaluate_reference_patch(patch, end);
        core::array::from_fn(|channel| start[channel] + (end[channel] - start[channel]) * weight)
    }

    fn measure_dense_geometry_error(
        grid: &MeshGradient,
        topology: &TopologyKey,
        screen_axes: [DVec2; 2],
        offsets: &[DVec2],
    ) -> f64 {
        let mut maximum = 0.0_f64;
        for (patch_index, patch) in build_reference_patches(grid).into_iter().enumerate() {
            let column = patch_index % (grid.width() - 1);
            let row = patch_index / (grid.width() - 1);
            let [columns, rows] = topology.subdivisions(column, row);
            let step = DVec2::new(1.0 / columns as f64, 1.0 / rows as f64);
            for y in 0..rows {
                for x in 0..columns {
                    for &offset in offsets {
                        let a = DVec2::new(x as f64 / columns as f64, y as f64 / rows as f64);
                        let p = a + offset * step;
                        let q = evaluate_reference_patch(&patch, p);
                        let corners = if offset.x >= offset.y {
                            [
                                (a, 1.0 - offset.x),
                                (a + DVec2::X * step.x, offset.x - offset.y),
                                (a + step, offset.y),
                            ]
                        } else {
                            [
                                (a, 1.0 - offset.y),
                                (a + step, offset.x),
                                (a + DVec2::Y * step.y, offset.y - offset.x),
                            ]
                        };
                        let approximate: DVec2 = corners
                            .into_iter()
                            .map(|(uv, w)| {
                                let q = evaluate_topology_vertex(&patch, uv, column, row, topology);
                                DVec2::new(q[0], q[1]) * w
                            })
                            .sum();
                        let delta = DVec2::new(q[0], q[1]) - approximate;
                        let error = (screen_axes[0] * delta.x + screen_axes[1] * delta.y).length();
                        maximum = maximum.max(error);
                    }
                }
            }
        }
        maximum
    }

    #[test]
    fn center_displacement_matches_independent_cardinal_basis() {
        // A regular 3x3 grid with only its center displaced is the affine
        // surface plus one separable cardinal basis function. These closed
        // forms are independent of the interval/Bezier conversion above.
        fn center_influence(patch: usize, t: f64) -> f64 {
            if patch == 0 {
                t + t * t - t * t * t
            } else {
                1.0 - 2.0 * t * t + t * t * t
            }
        }
        let mesh = create_test_mesh(3, 0.1, 0.0, InterpolationColorSpace::LinearRgba);
        let displacement = f64::from(mesh.points()[4].position.x) - 0.5;
        for (index, patch) in build_reference_patches(&mesh).into_iter().enumerate() {
            let column = index % 2;
            let row = index / 2;
            for y in 0..=16 {
                for x in 0..=16 {
                    let uv = DVec2::new(x as f64 / 16.0, y as f64 / 16.0);
                    let expected = DVec2::new(
                        (column as f64 + uv.x) * 0.5
                            + displacement
                                * center_influence(column, uv.x)
                                * center_influence(row, uv.y),
                        (row as f64 + uv.y) * 0.5,
                    );
                    let actual = evaluate_reference_patch(&patch, uv);
                    assert!((DVec2::new(actual[0], actual[1]) - expected).length() < 1e-14);
                }
            }
        }
    }

    #[test]
    fn physical_size_is_independent_of_display_scale_and_respects_pixel_error() {
        let mesh = create_test_mesh(3, 0.1, 0.0, InterpolationColorSpace::LinearRgba);
        let bounds = create_surface_bounds(&mesh);
        let offsets: Vec<_> = (1..20)
            .flat_map(|y| (1..20).map(move |x| DVec2::new(x as f64 / 20.0, y as f64 / 20.0)))
            .collect();
        let mut expected_key = None;
        for display_scale in [0.5, 1.0, 2.0] {
            // UI layout applies display scale before populating ComputedNode.
            let logical_size = Vec2::splat(256.0 / display_scale);
            let physical_size = logical_size * display_scale;
            let axes = compute_physical_axes(physical_size, Mat2::IDENTITY);
            assert_eq!(axes, create_screen_axes(256.0));
            let mut selected_state = QualityState::default();
            let selected = selected_state.update(&bounds, axes);
            if let Some(key) = &expected_key {
                assert_eq!(selected.key, key);
            }
            expected_key = Some(selected.key.clone());
            let measured = measure_dense_geometry_error(&mesh, selected.key, axes, &offsets);
            assert!(measured <= selected.error.geometry + 1e-9);
            assert!(measured <= GEOMETRY_LIMIT);
        }
        let transform = Mat2::from_cols(Vec2::new(-2.0, 0.25), Vec2::new(0.5, 1.0));
        assert_eq!(
            compute_physical_axes(Vec2::new(256.0, 128.0), transform),
            [DVec2::new(-512.0, 64.0), DVec2::new(64.0, 128.0)]
        );
    }

    #[test]
    fn dense_geometry_reference_is_below_estimator() {
        for size in [2, 3, 4, 16] {
            let grid = create_test_mesh(
                size,
                0.04 / (size - 1) as f32,
                1.0,
                InterpolationColorSpace::LinearRgba,
            );
            let bounds = create_surface_bounds(&grid);
            for screen in [256.0, 1024.0, 4096.0] {
                for screen_axes in [
                    create_screen_axes(screen),
                    [
                        DVec2::new(screen, screen * 0.25),
                        DVec2::new(-screen * 0.2, screen * 0.8),
                    ],
                ] {
                    let mut chosen_state = QualityState::default();
                    let chosen = chosen_state.update(&bounds, screen_axes);
                    assert!(
                        chosen.error.meets_tolerance(1.0),
                        "size={size}, screen={screen}, error={:?}",
                        chosen.error
                    );
                    let measured = measure_dense_geometry_error(
                        &grid,
                        chosen.key,
                        screen_axes,
                        &[
                            DVec2::new(0.2, 0.7),
                            DVec2::new(0.7, 0.2),
                            DVec2::splat(0.5),
                        ],
                    );
                    assert!(measured <= chosen.error.geometry + 1e-9);
                }
            }
        }
    }
}
