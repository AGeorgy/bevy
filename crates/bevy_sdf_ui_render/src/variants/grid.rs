//! Dense tile membership for the first spatial comparison. Each float lane
//! stores a 16-bit integer exactly, avoiding NaN payloads in the style buffer.
use bevy_math::{Rect, URect, UVec2, Vec2, Vec4};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Side(u32);
impl Side {
    pub fn new(n: u32) -> Option<Self> {
        matches!(n, 8 | 16 | 32 | 64).then_some(Self(n))
    }
    pub fn pixels(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Grid {
    pub cols: u32,
    pub rows: u32,
    pub side: Side,
    size: UVec2,
}
pub struct TileIndex {
    pub words: Vec<Vec4>,
    pub bands: usize,
    pub memberships: usize,
}
impl Grid {
    pub fn new(size: UVec2, side: Side) -> Option<Self> {
        (size.min_element() != 0).then(|| Self {
            cols: size.x.div_ceil(side.pixels()),
            rows: size.y.div_ceil(side.pixels()),
            side,
            size,
        })
    }
    pub fn tile(&self, x: u32, y: u32) -> URect {
        let min = UVec2::new(x, y) * self.side.pixels();
        URect {
            min,
            max: min
                .saturating_add(UVec2::splat(self.side.pixels()))
                .min(self.size),
        }
    }
    /// Inclusive tile range. Unproven support covers the whole viewport.
    pub fn span(&self, origin: Vec2, item: Option<Rect>) -> Option<(UVec2, UVec2)> {
        let side = self.side.pixels() as f32;
        let end = origin + self.tile(self.cols - 1, self.rows - 1).max.as_vec2();

        let (lo, hi) = if let Some(r) = item
            && r.min.is_finite()
            && r.max.is_finite()
            && r.min.cmple(r.max).all()
        {
            if r.max.cmplt(origin).any() || r.min.cmpgt(end).any() {
                return None;
            }
            // Inclusive overlap retains both neighbors on exact boundaries.
            let lo = ((r.min - origin) / side).ceil() - 1.;
            let hi = ((r.max - origin) / side).floor();
            (
                lo.as_uvec2(),
                hi.as_uvec2().min(UVec2::new(self.cols - 1, self.rows - 1)),
            )
        } else {
            (UVec2::ZERO, UVec2::new(self.cols - 1, self.rows - 1))
        };
        Some((lo, hi))
    }
    pub fn build(
        &self,
        origin: Vec2,
        items: &[Option<Rect>],
        max_words: usize,
    ) -> Option<TileIndex> {
        let stride = items.len().div_ceil(64);
        let len = (self.cols as usize)
            .checked_mul(self.rows as usize)?
            .checked_mul(stride)?;
        if len > max_words || len > u32::MAX as usize {
            return None;
        }
        let mut words = Vec::new();
        words.try_reserve_exact(len).ok()?;
        words.resize(len, Vec4::ZERO);
        let mut memberships = 0usize;
        for (i, item) in items.iter().enumerate() {
            let Some((lo, hi)) = self.span(origin, *item) else {
                continue;
            };
            for y in lo.y..=hi.y {
                let row = y as usize * self.cols as usize;
                for x in lo.x..=hi.x {
                    let word = &mut words[(row + x as usize) * stride + i / 64];
                    word[(i / 16) % 4] += (1u32 << (i % 16)) as f32;
                    memberships += 1;
                }
            }
        }
        Some(TileIndex {
            words,
            memberships,
            bands: 1,
        })
    }
}
