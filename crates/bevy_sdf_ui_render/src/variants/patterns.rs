//! Recognize complete, finite translation lattices. A circle, symmetric box
//! or horizontal capsule has nondecreasing distance along each absolute
//! coordinate, so the closest cell center minimizes its signed field.
//! A varied endpoint is removed from the lattice and tested separately.
use bevy_math::{Mat2, Vec2, Vec4};
use bevy_sdf::{modifiers::CopyTransform, PathKind, Shape};

// Keep origin + index * pitch exact in f32. Unsupported transforms and
// incomplete rows continue through the original exhaustive copy loop.
fn center(copy: CopyTransform) -> Option<Vec2> {
    let (t, s) = copy.parameters();
    let p = -t.translation;
    (s == 1. && t.matrix2 == Mat2::IDENTITY && p.round() == p && p.abs().max_element() <= 65536.)
        .then_some(p)
}

// Return pitch, columns and topology (1 regular, 2 exceptional first,
// 3 exceptional last), plus the matching diagnostic counter index.
pub(crate) fn recognize(shape: &Shape, copies: &[CopyTransform]) -> Option<(Vec4, usize)> {
    if !(2..=65536).contains(&copies.len()) {
        return None;
    }
    let (cells, tag) = if matches!(shape, Shape::Circle(_)) && copies[0].parameters().1 != 1. {
        (&copies[1..], 2.)
    } else if matches!(shape, Shape::Circle(_)) && copies.last()?.parameters().1 != 1. {
        (&copies[..copies.len() - 1], 3.)
    } else {
        (copies, 1.)
    };
    let origin = center(cells[0])?;
    let delta = center(*cells.get(1)?)? - origin;
    let cols = cells
        .iter()
        .position(|c| c.parameters().0.translation.y != -origin.y)
        .unwrap_or(cells.len());
    if !cells.len().is_multiple_of(cols) {
        return None;
    }
    let rows = cells.len() / cols;
    let pitch = Vec2::new(
        if cols == 1 { 1. } else { delta.x },
        if rows == 1 {
            1.
        } else {
            center(cells[cols])?.y - origin.y
        },
    );
    if pitch.min_element() <= 0. {
        return None;
    }
    for (i, &copy) in cells.iter().enumerate() {
        let cell = Vec2::new((i % cols) as f32, (i / cols) as f32);
        if center(copy)? != origin + cell * pitch {
            return None;
        }
    }
    let kind = match shape {
        Shape::Circle(_) if tag != 1. => 4,
        Shape::Circle(_) => 1,
        Shape::Rectangle(w, h)
            if (cols > 1 && h.get() >= pitch.x) || (rows > 1 && w.get() >= pitch.y) =>
        {
            0
        }
        Shape::Rectangle(..) => 2,
        Shape::Path(path) if matches!(path.kind(), PathKind::Line) && path.radius() > 0. => {
            let [a, b] = path.endpoints();
            if a != -b || a.y != 0. || rows != 1 || 2. * (a.x.abs() + path.radius()) > pitch.x {
                return None;
            }
            3
        }
        _ => return None,
    };
    Some((pitch.extend(cols as f32).extend(tag), kind))
}

// Four vectors per domain, plus three per replacement. Explicit transforms
// are separately encoded by the legacy path and never synthesized here.
pub(crate) fn encode(
    words: &mut Vec<Vec4>,
    shape: &Shape,
    copies: &bevy_sdf::modifiers::Repetition,
) -> Option<usize> {
    let (header, category) = descriptor(shape, copies)?;
    words.extend(header);
    let edits = copies.replacements();
    for &([i, j], placement) in edits {
        let (t, s) = placement.parameters();
        words.extend([
            Vec4::new(i as f32, j as f32, 0., 0.),
            t.matrix2.row(0).extend(t.translation.x).extend(s),
            t.matrix2.row(1).extend(t.translation.y).extend(0.),
        ]);
    }
    Some(category)
}

pub(crate) fn descriptor(
    shape: &Shape,
    copies: &bevy_sdf::modifiers::Repetition,
) -> Option<([Vec4; 4], usize)> {
    use bevy_sdf::modifiers::{Layout, Repetition};
    let (layout, origin) = copies.layout()?;
    let edits = copies.replacements();
    let mut support = Vec2::ZERO;
    let (pitch, limits, kind, bits, fast, category) = match layout {
        Layout::Grid {
            pitch,
            x,
            y,
            perimeter,
            mirror,
            positive,
        } => {
            let mode = match (x, y) {
                (Some(_), _) if perimeter => 1.,
                (Some(_), _) => 0.,
                (None, None) => 4.,
                _ if positive => 3.,
                _ => 2.,
            };
            let (cols, rows) = (x.unwrap_or([0, 0]), y.unwrap_or([0, 0]));
            let limits = Vec4::new(
                cols[0] as f32,
                rows[0] as f32,
                cols[1] as f32,
                rows[1] as f32,
            );
            let bits = u32::from(mirror[0]) + 2 * u32::from(mirror[1]);
            let (monotone, category) = match shape {
                Shape::Circle(_) => (true, 1),
                Shape::Rectangle(w, h) => (
                    true,
                    if (cols[0] != cols[1] && h.get() >= pitch.x)
                        || (rows[0] != rows[1] && w.get() >= pitch.y)
                    {
                        0
                    } else {
                        2
                    },
                ),
                Shape::Path(p) if matches!(p.kind(), PathKind::Line) && p.radius() > 0. => {
                    let [a, b] = p.endpoints();
                    (a == -b && a.y == 0., 3)
                }
                _ => (false, 5),
            };
            let fast = monotone && !perimeter && edits.is_empty();
            if x.is_none() {
                support = Repetition::support(shape)?;
                if !(support / pitch).is_finite()
                    || (support / pitch).max_element() + 2. * (edits.len() + 2) as f32 > 8388608.
                {
                    return None;
                }
            }
            (
                pitch,
                limits,
                mode,
                bits,
                fast,
                if perimeter { 5 } else { category },
            )
        }
        Layout::Polar {
            count,
            start,
            pivot,
            alternate,
        } => {
            support = pivot;
            (
                Vec2::new(start, count as f32),
                Vec4::new(0., 0., (count - 1) as f32, 0.),
                5.,
                u32::from(alternate),
                false,
                5,
            )
        }
    };
    let header = [
        Vec4::new(pitch.x, pitch.y, origin.x, origin.y),
        limits,
        Vec4::new(
            kind,
            bits as f32,
            edits.len() as f32,
            if fast { 1. } else { 0. },
        ),
        support.extend(0.).extend(0.),
    ];
    Some((header, if edits.is_empty() { category } else { 4 }))
}
