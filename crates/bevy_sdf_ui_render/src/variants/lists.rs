//! Row-major offsets followed by ordered, global expression indices.
//! Unrestricted entries are implicit: the shader already visits them all.
use super::grid::{Grid, TileIndex};
use bevy_math::{Rect, Vec2, Vec4};
use bevy_tasks::{ComputeTaskPool, TaskPool};
use core::ops::Range;

// GPU storage is shared with float styles. Never round an offset or entry ID.
const EXACT: usize = 1 << 24;

struct Span {
    id: u32,
    x: Range<usize>,
    y: Range<usize>,
}

struct Band {
    ends: Vec<usize>,
    ids: Vec<u32>,
}

fn band(rows: Range<usize>, cols: usize, spans: &[Span]) -> Option<Band> {
    let cells = (rows.end - rows.start) * cols;
    let mut ends = Vec::new();
    ends.try_reserve_exact(cells).ok()?;
    ends.resize(cells, 0usize);
    let visit = |emit: &mut dyn FnMut(usize, u32)| {
        for span in spans {
            for y in rows.start.max(span.y.start)..rows.end.min(span.y.end) {
                let row = (y - rows.start) * cols;
                for x in span.x.clone() {
                    emit(row + x, span.id);
                }
            }
        }
    };
    visit(&mut |i, _| ends[i] += 1);
    let mut offset = 0;
    for n in &mut ends {
        let count = *n;
        *n = offset;
        offset += count;
    }
    let mut ids = Vec::new();
    ids.try_reserve_exact(offset).ok()?;
    ids.resize(offset, 0);
    // Filling in original input order also advances starts to exclusive ends.
    visit(&mut |i, id| {
        ids[ends[i]] = id;
        ends[i] += 1;
    });
    Some(Band { ends, ids })
}

pub fn build(
    g: Grid,
    origin: Vec2,
    items: &[Option<Rect>],
    max_words: usize,
    parallel: bool,
) -> Option<TileIndex> {
    let cols = g.cols as usize;
    let rows = g.rows as usize;
    let cells = cols.checked_mul(rows)?;
    let header = cells.checked_add(1)?;
    let limit = max_words.saturating_mul(4).min(EXACT);
    if items.len() > EXACT || header > limit {
        return None;
    }
    let mut spans = Vec::new();
    spans.try_reserve_exact(items.len()).ok()?;
    let mut size = header;
    let mut unrestricted = 0usize;
    for (id, &rect) in items.iter().enumerate() {
        if rect.is_none() {
            unrestricted += 1;
            continue;
        }
        let Some((lo, hi)) = g.span(origin, rect) else {
            continue;
        };
        let x = lo.x as usize..hi.x as usize + 1;
        let y = lo.y as usize..hi.y as usize + 1;
        size = size.checked_add(x.len().checked_mul(y.len())?)?;
        if size > limit {
            return None;
        }
        spans.push(Span {
            id: id as u32,
            x,
            y,
        });
    }
    let memberships = unrestricted
        .checked_mul(cells)?
        .checked_add(size - header)?;
    let mut words = Vec::new();
    words.try_reserve_exact(size.div_ceil(4)).ok()?;
    words.resize(size.div_ceil(4), Vec4::ZERO);
    let bands = if parallel {
        let pool = ComputeTaskPool::get_or_init(TaskPool::new);
        let chunk = rows.div_ceil(pool.thread_num().max(1));
        let spans = &spans;
        // Direct scope spawns return in spawn order even if workers finish out of order.
        pool.scope(|scope| {
            for start in (0..rows).step_by(chunk) {
                scope.spawn(async move { band(start..(start + chunk).min(rows), cols, spans) });
            }
        })
    } else {
        vec![band(0..rows, cols, &spans)]
    };
    let mut put = |i: usize, value: usize| words[i / 4][i % 4] = value as f32;
    put(0, header);
    let mut next = header;
    let mut cell = 1;
    let band_count = bands.len();
    for part in bands {
        let part = part?;
        for end in part.ends {
            put(cell, next + end);
            cell += 1;
        }
        for id in part.ids {
            put(next, id as usize);
            next += 1;
        }
    }
    debug_assert_eq!((next, cell), (size, header));
    Some(TileIndex {
        words,
        memberships,
        bands: band_count,
    })
}
