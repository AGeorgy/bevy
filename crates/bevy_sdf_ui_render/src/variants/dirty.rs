//! Retain ordered command addresses, never pixels. Scene records and styles
//! stay current even when a tile's membership can be reused.
use super::grid::{self, Grid, TileIndex};
#[path = "incremental.rs"]
mod incremental;
use bevy_math::{Rect, UVec2, Vec2, Vec4};

#[derive(Debug, Clone, Copy, Default)]
pub struct Stats {
    /// Number of individual list insertions and removals.
    pub edits: usize,
    /// Commands with changed content, address, or support, including removals.
    pub changed: usize,
    /// Union of old and new affected cells, counted once.
    pub dirty_tiles: usize,
}

#[derive(Default, Debug)]
pub struct Cache {
    pub selective: bool,
    view: Option<(UVec2, u32, Vec2)>,
    previous: Vec<(usize, Option<Rect>)>,
    cells: Vec<Vec<u32>>,
    pub(super) dirty: Vec<bool>,
}

fn visit(grid: Grid, origin: Vec2, bounds: Option<Rect>, mut f: impl FnMut(usize)) {
    if let Some((lo, hi)) = grid.span(origin, bounds) {
        for y in lo.y..=hi.y {
            for x in lo.x..=hi.x {
                f((y * grid.cols + x) as usize);
            }
        }
    }
}

impl Cache {
    pub fn update(
        &mut self,
        g: Grid,
        origin: Vec2,
        bounds: &[Option<Rect>],
        ids: &[usize],
        budget: usize,
        changed: impl Fn(usize) -> bool,
    ) -> Option<(TileIndex, Stats)> {
        // A failed attempt must not leave partially updated cells for a retry.
        let mut next = core::mem::take(self);
        let count = (g.cols as usize).checked_mul(g.rows as usize)?;
        let header = count.checked_add(1)?;
        let limit = budget.saturating_mul(4).min(1 << 24);
        if header > limit
            || bounds.len() != ids.len()
            || ids.last().is_some_and(|&id| id > 1 << 24)
            || ids.windows(2).any(|p| p[0] >= p[1])
        {
            return None;
        }
        let key = (g.tile(g.cols - 1, g.rows - 1).max, g.side.pixels(), origin);
        let reset = next.view != Some(key);
        let mut dirty = vec![reset; count];
        let mut changed_count = 0;
        let mut size = header;
        for (i, &rect) in bounds.iter().enumerate() {
            if let Some((lo, hi)) = g.span(origin, rect) {
                size = size.checked_add(
                    ((hi.x - lo.x + 1) as usize).checked_mul((hi.y - lo.y + 1) as usize)?,
                )?;
                if size > limit {
                    return None;
                }
            }
            let old = next.previous.get(i);
            if reset || changed(i) || old != Some(&(ids[i], rect)) {
                changed_count += 1;
                if !reset {
                    if let Some(&(_, prior)) = old {
                        visit(g, origin, prior, |j| dirty[j] = true);
                    }
                    visit(g, origin, rect, |j| dirty[j] = true);
                }
            }
        }
        for &(_, rect) in next.previous.iter().skip(ids.len()) {
            changed_count += 1;
            if !reset {
                visit(g, origin, rect, |j| dirty[j] = true);
            }
        }
        let dirty_tiles = dirty.iter().filter(|&&v| v).count();
        if reset {
            next.cells = Vec::new();
            next.cells.try_reserve_exact(count).ok()?;
            next.cells.resize_with(count, Vec::new);
        }
        let mut edits = 0;
        if next.selective && !reset && dirty_tiles > 0 {
            edits = incremental::patch(g, origin, &next.previous, ids, bounds, &mut next.cells)?;
        } else if dirty_tiles > 0 {
            // Rebuild affected cells from the current stream, preserving order
            // and repeated placements. Never retain a shifted record address.
            for (list, &refresh) in next.cells.iter_mut().zip(&dirty) {
                if refresh {
                    edits += list.len();
                    list.clear();
                }
            }
            for (&rect, &id) in bounds.iter().zip(ids) {
                visit(g, origin, rect, |j| {
                    if dirty[j] {
                        next.cells[j].push(id as u32);
                        edits += 1;
                    }
                });
            }
        }
        next.view = Some(key);
        next.previous.clear();
        next.previous
            .extend(ids.iter().copied().zip(bounds.iter().copied()));
        let mut words = Vec::new();
        words.try_reserve_exact(size.div_ceil(4)).ok()?;
        words.resize(size.div_ceil(4), Vec4::ZERO);
        let mut pos = header;
        let mut put = |i: usize, n: usize| words[i / 4][i % 4] = n as f32;
        put(0, header);
        for (i, cell) in next.cells.iter().enumerate() {
            for &id in cell {
                put(pos, id as usize);
                pos += 1;
            }
            put(i + 1, pos);
        }
        debug_assert_eq!(size, pos);
        next.dirty = dirty;
        *self = next;
        Some((
            TileIndex {
                words,
                bands: 1,
                memberships: size - header,
            },
            Stats {
                edits,
                changed: changed_count,
                dirty_tiles,
            },
        ))
    }
}
