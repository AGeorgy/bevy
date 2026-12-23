//! Convert ordered tile membership into executable record addresses.
//! Offsets point to instructions, never to a clip, span or vertex payload.
use super::{
    grid::{Grid, TileIndex},
    lists,
};
use bevy_math::{Rect, Vec2};

pub fn build(
    g: Grid,
    origin: Vec2,
    items: &[Option<Rect>],
    starts: &[usize],
    budget: usize,
) -> Option<TileIndex> {
    if items.len() != starts.len()
        || starts.last().is_some_and(|&n| n > 1 << 24)
        || starts.windows(2).any(|p| p[0] >= p[1])
    {
        return None;
    }
    // O05 implicitly visited every unrestricted step. Include those explicitly
    // now, so layer boundaries and each Boolean program remain complete.
    let full = Rect {
        min: origin,
        max: origin + g.tile(g.cols - 1, g.rows - 1).max.as_vec2(),
    };
    let mut support = Vec::new();
    support.try_reserve_exact(items.len()).ok()?;
    support.extend(items.iter().map(|b| Some(b.unwrap_or(full))));
    let mut table = lists::build(g, origin, &support, budget, false)?;
    let first = (g.cols as usize) * (g.rows as usize) + 1;
    for slot in first..first + table.memberships {
        let id = &mut table.words[slot / 4][slot % 4];
        *id = starts[*id as usize] as f32;
    }
    Some(table)
}
