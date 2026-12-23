//! Apply the symmetric difference of (record address, tile) pairs.
//! Addresses, not entity IDs, determine the shader's ordered traversal.
use super::grid::Grid;
use bevy_math::{Rect, UVec2, Vec2};

type Span = Option<(UVec2, UVec2)>;

fn difference(
    from: Span,
    other: Span,
    cols: u32,
    mut edit: impl FnMut(usize) -> Option<()>,
) -> Option<usize> {
    let Some((lo, hi)) = from else {
        return Some(0);
    };
    let mut count = 0;
    for y in lo.y..=hi.y {
        for x in lo.x..=hi.x {
            if other.is_some_and(|(a, b)| a.x <= x && x <= b.x && a.y <= y && y <= b.y) {
                continue;
            }
            edit((y * cols + x) as usize)?;
            count += 1;
        }
    }
    Some(count)
}

pub(super) fn patch(
    grid: Grid,
    origin: Vec2,
    previous: &[(usize, Option<Rect>)],
    ids: &[usize],
    bounds: &[Option<Rect>],
    cells: &mut [Vec<u32>],
) -> Option<usize> {
    let mut old = 0;
    let mut new = 0;
    let mut edits = 0;
    // Merge the two sorted instruction streams. Payload length changes can
    // shift addresses, while two identical shapes still have distinct slots.
    while old < previous.len() || new < ids.len() {
        let a = previous.get(old).map_or(usize::MAX, |p| p.0);
        let b = ids.get(new).copied().unwrap_or(usize::MAX);
        if a == b && previous[old].1 == bounds[new] {
            old += 1;
            new += 1;
            continue;
        }
        let id = a.min(b) as u32;
        let before = if a <= b {
            let span = grid.span(origin, previous[old].1);
            old += 1;
            span
        } else {
            None
        };
        let after = if b <= a {
            let span = grid.span(origin, bounds[new]);
            new += 1;
            span
        } else {
            None
        };
        if before == after {
            continue;
        }
        edits += difference(before, after, grid.cols, |j| {
            let list = &mut cells[j];
            let at = list.binary_search(&id).ok()?;
            list.remove(at);
            Some(())
        })?;
        edits += difference(after, before, grid.cols, |j| {
            let list = &mut cells[j];
            let at = list.binary_search(&id).err()?;
            list.try_reserve(1).ok()?;
            list.insert(at, id);
            Some(())
        })?;
    }
    Some(edits)
}
