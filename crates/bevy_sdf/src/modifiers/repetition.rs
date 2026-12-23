//! Compact pattern geometry. Only genuinely irregular placements store
//! transforms. Regular cells are evaluated by index.
use super::{CopyTransform, Modifier};
use crate::Shape;
use bevy_math::{Affine2, Rect, Vec2};
use core::f32::consts::TAU;

/// Coordinate rule for the unmodified cells of a pattern.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layout {
    /// Cartesian lattice. Missing ranges are unbounded.
    Grid {
        /// Center-to-center distance.
        pitch: Vec2,
        /// Inclusive horizontal index range.
        x: Option<[i32; 2]>,
        /// Inclusive vertical index range.
        y: Option<[i32; 2]>,
        /// Exclude negative columns from an unlimited row.
        positive: bool,
        /// Retain the outer rows and columns only.
        perimeter: bool,
        /// Reflect odd columns and rows.
        mirror: [bool; 2],
    },
    /// A finite sequence of rotations about a common point.
    Polar {
        /// Number of sectors.
        count: u32,
        /// First rotation, in radians.
        start: f32,
        /// Center of rotation.
        pivot: Vec2,
        /// Reflect alternate sectors.
        alternate: bool,
    },
}

#[derive(Clone, Debug)]
enum Storage {
    Explicit(Vec<CopyTransform>),
    Regular {
        layout: Layout,
        origin: Vec2,
        edits: Vec<([i32; 2], CopyTransform)>,
    },
}

/// Ordered union of regular or explicitly authored copies.
#[derive(Clone, Debug)]
pub struct Repetition(Storage);

impl Default for Repetition {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

// Inclusive indices must be exactly representable in the shader.
const EXACT: i32 = 1 << 23;
fn valid_pitch(p: Vec2) -> bool {
    p.is_finite() && p.min_element() > 0.
}
fn dims(x: [i32; 2], y: [i32; 2]) -> (usize, usize) {
    ((x[1] - x[0] + 1) as usize, (y[1] - y[0] + 1) as usize)
}
impl Repetition {
    /// Independent, explicitly authored transforms, in paint order.
    pub fn new(copies: Vec<CopyTransform>) -> Self {
        Self(Storage::Explicit(copies))
    }
    fn regular(layout: Layout) -> Self {
        Self(Storage::Regular {
            layout,
            origin: Vec2::ZERO,
            edits: Vec::new(),
        })
    }
    /// An explicit slice exists only for irregular inputs.
    pub fn copies(&self) -> Option<&[CopyTransform]> {
        match &self.0 {
            Storage::Explicit(c) => Some(c),
            _ => None,
        }
    }
    /// Regular coordinate rule and local translation, before sparse edits.
    pub fn layout(&self) -> Option<(Layout, Vec2)> {
        match self.0 {
            Storage::Regular { layout, origin, .. } => Some((layout, origin)),
            _ => None,
        }
    }
    /// Absolute transforms replacing individual cells.
    pub fn replacements(&self) -> &[([i32; 2], CopyTransform)] {
        match &self.0 {
            Storage::Regular { edits, .. } => edits,
            _ => &[],
        }
    }
    /// Finite grid in row order, including both endpoints.
    pub fn grid(
        pitch: [f32; 2],
        x: [i32; 2],
        y: [i32; 2],
        perimeter: bool,
        mirror: [bool; 2],
    ) -> Result<Self, &'static str> {
        let pitch = Vec2::from(pitch);
        if !valid_pitch(pitch)
            || x[0] > x[1]
            || y[0] > y[1]
            || x.into_iter()
                .chain(y)
                .any(|i| !(-EXACT..=EXACT).contains(&i))
        {
            return Err("Expected positive pitch and increasing representable cell indices");
        }
        let (w, h) = dims(x, y);
        if !perimeter && w.checked_mul(h).is_none() {
            return Err("Grid count overflow");
        }
        Self::regular(Layout::Grid {
            pitch,
            x: Some(x),
            y: Some(y),
            positive: false,
            perimeter,
            mirror,
        })
        .with_origin([0.; 2])
    }
    /// Unlimited horizontal row, optionally starting at index zero.
    pub fn row(pitch: f32, one_sided: bool, mirror: bool) -> Result<Self, &'static str> {
        let pitch = Vec2::new(pitch, 1.);
        if !valid_pitch(pitch) {
            return Err("Expected positive spacing");
        }
        Ok(Self::regular(Layout::Grid {
            pitch,
            x: None,
            y: Some([0, 0]),
            positive: one_sided,
            perimeter: false,
            mirror: [mirror, false],
        }))
    }
    /// Unlimited Cartesian repetition.
    pub fn infinite_grid(pitch: [f32; 2], mirror: [bool; 2]) -> Result<Self, &'static str> {
        let pitch = Vec2::from(pitch);
        if !valid_pitch(pitch) {
            return Err("Expected positive spacing");
        }
        Ok(Self::regular(Layout::Grid {
            pitch,
            x: None,
            y: None,
            positive: false,
            perimeter: false,
            mirror,
        }))
    }
    /// Rotate complete copies around a pivot.
    pub fn polar(
        count: u32,
        start: f32,
        pivot: [f32; 2],
        alternate: bool,
    ) -> Result<Self, &'static str> {
        let pivot = Vec2::from(pivot);
        if count == 0
            || count > EXACT as u32
            || !start.is_finite()
            || !pivot.is_finite()
            || pivot.abs().max_element() > f32::MAX / 8.
        {
            return Err("Expected representable polar count, angle and pivot");
        }
        Ok(Self::regular(Layout::Polar {
            count,
            start,
            pivot,
            alternate,
        }))
    }
    /// Translate regular placements. Absolute replacements stay fixed.
    pub fn with_origin(mut self, offset: [f32; 2]) -> Result<Self, &'static str> {
        let Storage::Regular { layout, origin, .. } = &mut self.0 else {
            return Err("Explicit placements already contain their offsets");
        };
        let p = Vec2::from(offset);
        if !p.is_finite() || p.abs().max_element() > f32::MAX / 8. {
            return Err("Invalid pattern origin");
        }
        if let Layout::Grid {
            pitch,
            x: Some(x),
            y: Some(y),
            ..
        } = *layout
        {
            for i in [0, 1] {
                if !(p + pitch * Vec2::new(x[i] as f32, y[i] as f32)).is_finite() {
                    return Err("Grid exceeds coordinate range");
                }
            }
        }
        *origin = p;
        Ok(self)
    }
    /// Replace a cell. Polar coordinates use [sector, 0].
    pub fn replace(
        &mut self,
        cell: [i32; 2],
        placement: CopyTransform,
    ) -> Result<(), &'static str> {
        if self.at(cell).is_none() {
            return Err("Expected an existing regular cell");
        }
        let Storage::Regular { edits, .. } = &mut self.0 else {
            return Err("Expected regular pattern");
        };
        match edits.binary_search_by_key(&cell, |&(index, _)| index) {
            Ok(i) => edits[i].1 = placement,
            Err(i) => edits.insert(i, (cell, placement)),
        }
        Ok(())
    }
    /// Remove an override and restore the regular placement.
    pub fn restore(&mut self, cell: [i32; 2]) -> bool {
        if let Storage::Regular { edits, .. } = &mut self.0
            && let Ok(i) = edits.binary_search_by_key(&cell, |&(index, _)| index)
        {
            edits.remove(i);
            true
        } else {
            false
        }
    }
    /// Authored count for any finite pattern.
    pub fn count(&self) -> Option<usize> {
        if let Some(c) = self.copies() {
            return Some(c.len());
        }
        match self.layout()?.0 {
            Layout::Polar { count, .. } => Some(count as usize),
            Layout::Grid {
                x, y, perimeter, ..
            } => {
                let (w, h) = dims(x?, y?);
                if perimeter && w > 1 && h > 1 {
                    Some(2 * (w + h) - 4)
                } else {
                    w.checked_mul(h)
                }
            }
        }
    }
    /// Cell at a finite pattern's row-major position.
    pub fn cell(&self, index: usize) -> Option<[i32; 2]> {
        let n = self.count()?;
        if index >= n {
            return None;
        }
        match self.layout()?.0 {
            Layout::Polar { .. } => Some([index as i32, 0]),
            Layout::Grid {
                x, y, perimeter, ..
            } => {
                let (x, y) = (x?, y?);
                let (w, h) = dims(x, y);
                let (i, j) = if !perimeter || w <= 1 || h <= 2 || index < w {
                    (index % w, index / w)
                } else if index >= n - w {
                    (index - (n - w), h - 1)
                } else {
                    ((index - w) % 2 * (w - 1), 1 + (index - w) / 2)
                };
                Some([x[0] + i as i32, y[0] + j as i32])
            }
        }
    }
    /// Compute one finite placement without expanding the pattern.
    pub fn placement(&self, index: usize) -> Option<CopyTransform> {
        if let Some(c) = self.copies() {
            return c.get(index).copied();
        }
        self.at(self.cell(index)?)
    }
    /// Compute a Cartesian or polar placement including sparse edits.
    pub fn at(&self, cell: [i32; 2]) -> Option<CopyTransform> {
        let (layout, origin) = self.layout()?;
        let [i, j] = cell;
        if cell.iter().any(|v| !(-EXACT..=EXACT).contains(v)) {
            return None;
        }
        let mut copy = match layout {
            Layout::Grid {
                pitch,
                x,
                y,
                perimeter,
                positive,
                mirror,
            } => {
                if positive && i < 0
                    || x.is_some_and(|[lo, hi]| i < lo || i > hi)
                    || y.is_some_and(|[lo, hi]| j < lo || j > hi)
                    || perimeter && !x?.contains(&i) && !y?.contains(&j)
                {
                    return None;
                }
                let signs = Vec2::new(
                    if mirror[0] && i % 2 != 0 { -1. } else { 1. },
                    if mirror[1] && j % 2 != 0 { -1. } else { 1. },
                );
                let mut inverse = Affine2::from_scale(signs);
                inverse.translation = -signs * (origin + Vec2::new(i as f32, j as f32) * pitch);
                CopyTransform { inverse, scale: 1. }
            }
            Layout::Polar {
                count,
                start,
                pivot,
                alternate,
            } => {
                if j != 0 || i < 0 || i as u32 >= count {
                    return None;
                }
                let mut c = CopyTransform::new(
                    [0.; 2],
                    start + TAU * (i as f32 / count as f32),
                    1.,
                    alternate && i % 2 != 0,
                )
                .ok()?;
                c.inverse.translation = pivot - c.inverse.matrix2 * (pivot + origin);
                c
            }
        };
        let edits = self.replacements();
        if let Ok(k) = edits.binary_search_by_key(&cell, |&(index, _)| index) {
            copy = edits[k].1;
        }
        copy.inverse.is_finite().then_some(copy)
    }
    /// Cartesian support used for an unlimited search. General implicit
    /// primitives can lack a distance bound and are finite-layout only.
    pub fn support(shape: &Shape) -> Option<Vec2> {
        if matches!(shape, Shape::Primitive(_)) {
            return None;
        }
        let b = shape.geometric_bounds(Affine2::IDENTITY)?;
        Some(b.min.abs().max(b.max.abs()))
    }

    /// Enclose all regular geometry, exceptional placements and edits.
    /// Unlimited or unproven support stays unrestricted.
    pub fn bounds(&self, shape: &Shape, t: Affine2, edits: &[Modifier]) -> Option<Rect> {
        if let Some(copies) = self.copies() {
            let mut r: Option<Rect> = None;
            for c in copies {
                let b = shape.modified_bounds(t * c.inverse.inverse(), edits)?;
                r = Some(r.map_or(b, |r| r.union(b)));
            }
            return r;
        }
        let (layout, origin) = self.layout()?;
        let b = shape.geometric_bounds(Affine2::IDENTITY)?;
        let extent = b.min.abs().max(b.max.abs());
        let (mut lo, mut hi) = match layout {
            Layout::Grid { pitch, x, y, .. } => {
                let (x, y) = (x?, y?);
                (
                    origin + pitch * Vec2::new(x[0] as f32, y[0] as f32) - extent,
                    origin + pitch * Vec2::new(x[1] as f32, y[1] as f32) + extent,
                )
            }
            Layout::Polar { pivot, .. } => {
                let r = (extent + pivot.abs()).length();
                (pivot + origin - r, pivot + origin + r)
            }
        };
        for (_, copy) in self.replacements() {
            let b = shape.geometric_bounds(copy.inverse.inverse())?;
            lo = lo.min(b.min);
            hi = hi.max(b.max);
        }
        // Domain edits apply to the entire repeated field. Enclose its
        // local extent first, then apply edits in the original coordinates.
        let half = lo.abs().max(hi.abs());
        Shape::rectangle(2. * half.x, 2. * half.y)
            .ok()?
            .modified_bounds(t, edits)
    }

    fn visit(
        &self,
        shape: &Shape,
        p: Vec2,
        gradient: bool,
        mut eval: impl FnMut(CopyTransform, Vec2),
    ) -> Option<()> {
        if let Some(copies) = self.copies() {
            for c in copies {
                eval(*c, p);
            }
            return Some(());
        }
        let (layout, origin) = self.layout()?;
        let Layout::Grid {
            pitch,
            x,
            y,
            perimeter: false,
            positive,
            mirror,
        } = layout
        else {
            for i in 0..self.count()? {
                eval(self.placement(i)?, p);
            }
            return Some(());
        };
        // Closest centers minimize the field for monotone shapes. Gradients
        // need *all* ties, even on a wide plateau several cells across.
        let fast = !gradient
            && self.replacements().is_empty()
            && matches!(shape, Shape::Circle(_) | Shape::Rectangle(..));
        if let Some([xmin, xmax]) = x {
            if fast {
                let [ymin, ymax] = y?;
                let unit = ((p - origin) / pitch).floor();
                let a = unit
                    .clamp(
                        Vec2::new(xmin as f32, ymin as f32),
                        Vec2::new(xmax as f32, ymax as f32),
                    )
                    .as_ivec2();
                for j in a.y..=(a.y + 1).min(ymax) {
                    for i in a.x..=(a.x + 1).min(xmax) {
                        eval(self.at([i, j])?, p);
                    }
                }
            } else {
                for i in 0..self.count()? {
                    eval(self.placement(i)?, p);
                }
            }
            return Some(());
        }
        // Rebase by whole reflection periods. Even very distant queries
        // now need indices only near the origin. Never clamp infinite ends.
        let mut local = p - origin;
        let mut shift = Vec2::ZERO;
        for axis in 0..2 {
            if (axis == 0 && (!positive || local.x > 0.)) || (axis == 1 && y.is_none()) {
                let r = local[axis] % (2. * pitch[axis]);
                shift[axis] = ((local[axis] - r) / pitch[axis]).round();
                local[axis] = r;
            }
        }
        // Compare translations of each source boundary point with equal
        // mirror parity. If it lies farther away than the support plus
        // k+1 periods on either axis, at least one of the k+1 closer
        // translations is still present after deleting k cells.
        let k = self.replacements().len() as f32;
        let reach = if fast {
            Vec2::ZERO
        } else {
            (Self::support(shape)? / pitch).ceil() + 2. * (k + 1.)
        };
        let unit = local / pitch;
        let mut lo = unit.floor() - reach;
        let mut hi = unit.ceil() + reach;
        if positive {
            lo.x = lo.x.max(-shift.x);
            hi.x = hi.x.max(1. + 2. * k - shift.x);
        }
        if y.is_some() {
            lo.y = 0.;
            hi.y = 0.;
        }
        if !lo.is_finite() || !hi.is_finite() || lo.abs().max(hi.abs()).max_element() > EXACT as f32
        {
            return None;
        }
        for j in lo.y as i32..=hi.y as i32 {
            for i in lo.x as i32..=hi.x as i32 {
                let ij = Vec2::new(i as f32, j as f32);
                if self
                    .replacements()
                    .iter()
                    .any(|&([a, b], _)| Vec2::new(a as f32, b as f32) == shift + ij)
                {
                    continue;
                }
                let signs = Vec2::new(
                    if mirror[0] && i % 2 != 0 { -1. } else { 1. },
                    if mirror[1] && j % 2 != 0 { -1. } else { 1. },
                );
                eval(
                    CopyTransform {
                        inverse: Affine2::from_scale(signs),
                        scale: 1.,
                    },
                    local - ij * pitch,
                );
            }
        }
        for &(_, copy) in self.replacements() {
            eval(copy, p);
        }
        Some(())
    }
    /// Minimum signed field across placements.
    pub fn distance(&self, shape: &Shape, p: Vec2) -> Option<f32> {
        let mut d: Option<f32> = None;
        self.visit(shape, p, false, |c, p| {
            if let Some(v) = shape.distance(c.inverse.transform_point2(p).into()) {
                let v = v * c.scale;
                d = Some(d.map_or(v, |old| old.min(v)));
            }
        })?;
        d
    }
    /// Transform local gradients back through the winning placement.
    /// Different gradients at the same minimum yield zero, as in the shader.
    pub fn gradient(&self, shape: &Shape, p: Vec2) -> Option<Vec2> {
        let mut d = f32::INFINITY;
        let mut normal = None;
        self.visit(shape, p, true, |c, p| {
            let q = c.inverse.transform_point2(p);
            if let Some(local) = shape.distance(q.into()) {
                let v = local * c.scale;
                if v <= d {
                    let n = shape
                        .gradient(q.into())
                        .map(|g| c.inverse.matrix2.transpose() * Vec2::from(g) * c.scale);
                    normal = if v < d || normal == n {
                        n
                    } else {
                        Some(Vec2::ZERO)
                    };
                    d = v;
                }
            }
        })?;
        normal
    }
}
