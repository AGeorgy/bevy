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
