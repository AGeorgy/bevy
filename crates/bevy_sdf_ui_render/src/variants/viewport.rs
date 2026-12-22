//! Two broad phases with the same inclusive narrow test. Unknown support
//! stays visible. Emit a mask so bucket traversal can never change paint order.
use bevy_math::{IVec2, Rect};
use std::collections::HashMap;

pub enum Index {
    Grid,
    Tree,
}
fn touches(a: Rect, b: Rect) -> bool {
    a.min.cmple(b.max).all() && b.min.cmple(a.max).all()
}

pub fn candidates(index: Index, items: &[Option<Rect>], view: Rect) -> Vec<bool> {
    let mut keep = vec![true; items.len()];
    let mut known = Vec::new();
    for (i, &item) in items.iter().enumerate() {
        if let Some(r) = item
            && r.min.is_finite()
            && r.max.is_finite()
            && r.min.cmple(r.max).all()
        {
            known.push((i, r));
            keep[i] = false;
        }
    }
    match index {
        Index::Grid => grid(&known, view, &mut keep),
        Index::Tree => visit(&mut known, view, &mut keep),
    }
    keep
}

fn grid(items: &[(usize, Rect)], view: Rect, keep: &mut [bool]) {
    let cell = |v: bevy_math::Vec2| (v / 128.).floor().as_ivec2();
    let mut buckets: HashMap<IVec2, Vec<(usize, Rect)>> = HashMap::new();
    for &(id, bounds) in items {
        let lo = cell(bounds.min);
        let hi = cell(bounds.max);
        // Long connectors go directly through the narrow test rather than
        // allocating an unbounded number of duplicate bucket references.
        if hi.x.abs_diff(lo.x) > 8 || hi.y.abs_diff(lo.y) > 8 {
            keep[id] = touches(bounds, view);
            continue;
        }
        for y in lo.y..=hi.y {
            for x in lo.x..=hi.x {
                buckets
                    .entry(IVec2::new(x, y))
                    .or_default()
                    .push((id, bounds));
            }
        }
    }
    let lower = cell(view.min);
    let upper = cell(view.max);
    for (key, bucket) in buckets {
        if key.cmpge(lower).all() && key.cmple(upper).all() {
            for (id, bounds) in bucket {
                keep[id] = touches(bounds, view);
            }
        }
    }
}

// Build the binary hierarchy lazily. Subtrees completely outside the query
// need no further partitioning, even when they contain many objects.
fn visit(items: &mut [(usize, Rect)], view: Rect, keep: &mut [bool]) {
    let Some(bounds) = items.iter().map(|x| x.1).reduce(|a, b| a.union(b)) else {
        return;
    };
    if !touches(bounds, view) {
        return;
    }
    if items.len() <= 8 || (bounds.min.cmpge(view.min).all() && bounds.max.cmple(view.max).all()) {
        for &(id, r) in items.iter() {
            keep[id] = touches(r, view);
        }
        return;
    }
    let axis = usize::from(bounds.height() > bounds.width());
    let mid = items.len() / 2;
    items.select_nth_unstable_by(mid, |a, b| {
        a.1.center()[axis].total_cmp(&b.1.center()[axis])
    });
    let (a, b) = items.split_at_mut(mid);
    visit(a, view, keep);
    visit(b, view, keep);
}
