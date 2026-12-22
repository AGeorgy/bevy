//! Supplemental scenes. These do not replace the eighteen primary cases.
use super::{fixtures::*, Shape, Vec2};
pub fn scene(id: &str, size: [u32; 2], frame: u32) -> Result<Vec<Item>> {
    scene_at(id, size, progress(frame), theta(frame))
}
pub fn scene_at(id: &str, size: [u32; 2], u: f32, angle: f32) -> Result<Vec<Item>> {
    let view = viewport(size)?;
    let count = match id {
        "diag-sparse" => 1000,
        "diag-dense" => 5000,
        "diag-panels" => 200,
        "diag-lines" => 10000,
        "diag-zoom" => 50000,
        _ => return Err("Unknown diagnostic"),
    };
    let mut items = if id == "diag-zoom" {
        stress(count, 0, false, size, 0)?
    } else {
        Vec::with_capacity(count)
    };
    if id == "diag-zoom" {
        let factor = 1. - 0.75 * u;
        for item in &mut items {
            item.center = view * 0.5 + (item.center - view * 0.5) * factor;
            item.scale *= factor;
        }
    } else {
        for i in 0..count {
            let mut item = match id {
                "diag-sparse" => {
                    let cell = view / Vec2::new(40., 25.);
                    if cell.min_element() < 10. {
                        return Err("Sparse cell cannot hold geometry and fringe");
                    }
                    let mut item = template(i % 13, 8.)?;
                    item.center = cell * (Vec2::new((i % 40) as f32, (i / 40) as f32) + 0.5);
                    item
                }
                "diag-panels" => {
                    let cell = view / Vec2::new(20., 10.);
                    let s = cell.min_element();
                    let half = Vec2::new(0.4, 0.3) * s;
                    let mut item = Item::new(
                        Shape::rounded_box(0.8 * s, 0.6 * s, [0.1 * s; 4])?,
                        half + 0.5,
                    );
                    item.center = cell * (Vec2::new((i % 20) as f32, (i / 20) as f32) + 0.5);
                    item.group = Some(Group::Panel {
                        hole: s * (0.1 + if i == 0 { 0.05 * u } else { 0. }),
                    });
                    item
                }
                "diag-lines" => {
                    let a = [-28., 0.];
                    let b = [28., 0.];
                    let c = [0., 20.];
                    let shape = match i % 4 {
                        0 => Shape::segment(a, b, 0.),
                        1 => Shape::dashed(a, b, 6., 4., 0., 0.),
                        2 => Shape::quadratic(a, c, b, 0.),
                        _ => Shape::polyline(&[a, c, b], 0.),
                    }?;
                    let mut item = Item::new(shape, Vec2::new(29., 21.));
                    item.width = 2.;
                    item.place(i, view, false, angle);
                    item
                }
                _ => {
                    let mut item = template(i % 13, 64.)?;
                    let normalization = item.scale;
                    item.place(i, view, true, angle);
                    item.scale *= normalization;
                    item
                }
            };
            if matches!(id, "diag-dense" | "diag-lines") && i % 2 == 1 {
                item.alpha = 0.5;
            }
            items.push(item);
        }
    }
    check(&items, count, size)?;
    Ok(items)
}
