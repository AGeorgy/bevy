//! Stateless showcase replay. No interactive entities or camera state are reused.
use super::{fixtures::*, Shape, Vec2};
pub fn scene(id: &str, size: [u32; 2], frame: u32) -> Result<Vec<Item>> {
    scene_at(id, size, progress(frame))
}
pub fn scene_at(id: &str, size: [u32; 2], u: f32) -> Result<Vec<Item>> {
    if !matches!(id, "scroll" | "zoom" | "radius" | "smooth") {
        return Err("Unknown showcase script");
    }
    let view = viewport(size)?;
    let cell = view / Vec2::new(13., 12.);
    let d = 0.7 * cell.min_element();

    let mut items = Vec::with_capacity(146);
    for i in 0..146 {
        let mut item = if i < 130 {
            let mut item = template(i % 13, d)?;
            if id == "radius" && i % 13 == 2 {
                item.shape = Shape::rounded_box(1., 0.75, [0.05 + 0.25 * u, 0.1, 0.15, 0.2])?;
            }
            item
        } else {
            let mut item = Item::new(Shape::circle(0.3 * d)?, Vec2::splat(0.5 * d));
            let op = (i - 130) / 2;
            let nested = i % 2 == 1;
            let cutoff = if op < 4 {
                0.
            } else if nested && id == "smooth" {
                (0.08 + 0.12 * u) * d
            } else {
                0.08 * d
            };
            item.group = Some(Group::Pair {
                op: op % 4,
                nested,
                cutoff,
            });
            item
        };
        item.center = cell * (Vec2::new((i % 13) as f32, (i / 13) as f32) + 0.5);
        if id == "scroll" {
            item.center.y -= 0.25 * view.y * u;
        }
        if id == "zoom" {
            item.center = view * 0.5 + (item.center - view * 0.5) * (1. + 3. * u);
            item.scale *= 1. + 3. * u;
        }
        items.push(item);
    }
    Ok(items)
}
