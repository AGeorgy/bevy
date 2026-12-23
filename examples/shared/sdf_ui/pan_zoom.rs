//! Shared absolute poses for live captures and elapsed-time O12 screens.
use super::{
    draw,
    fixtures::{Item, Result},
    root,
};
use bevy::{prelude::*, sdf::Shape};

pub const SIZE: [u32; 2] = [1920, 1080];
// Uniform scale about (32, 540), then translation in target pixels.
// Repeat poses explicitly to expose settled frames to the capture probe.
const POSES: [[f32; 3]; 15] = [
    [1., 0., 0.],
    [1., 24., -16.],
    [1., 50., 12.],
    [1., 50.5, 12.5],
    [1., 50.5, 12.5],
    [2., 16., 0.],
    [2., 16., 0.],
    [2., 0., 0.],
    [1., 0., 0.],
    [1., 0., 0.],
    [2., 16., 0.],
    [2., 16., 0.],
    [0.5, -12., 0.],
    [0.5, -12., 0.],
    [1., 0., 0.],
];
pub fn step(t: f64) -> usize {
    if t < 0. {
        return 0;
    }
    ((t.rem_euclid(3.) * 5.) as usize).min(POSES.len() - 1)
}

pub(super) fn items(index: usize) -> Result<Vec<Item>> {
    let [scale, dx, dy] = POSES[index];
    (0..24)
        .map(|i| {
            let r = if i < 12 { 96. } else { 8. };
            let mut item = Item::new(Shape::circle(r)?, Vec2::splat(r));
            let offset = Vec2::new(
                16. + (i % 4) as f32 * 144.,
                (i / 4 % 3) as f32 * 150. - 150.,
            );
            let offset = if i < 12 {
                offset
            } else {
                offset + Vec2::splat(72.)
            };
            item.center = Vec2::new(32. + dx, 540. + dy) + scale * offset;
            item.scale = scale;
            Ok(item)
        })
        .collect()
}
pub fn spawn(world: &mut World, camera: Entity) -> Result<Vec<Entity>> {
    let parent = root(world, camera);
    draw::spawn(world, parent, &items(0)?)
}
pub fn advance(world: &mut World, entities: &[Entity], index: usize) -> Result<()> {
    let list = items(index)?;
    if list.len() != entities.len() {
        return Err("Missing O12 entities");
    }
    for (item, &entity) in list.iter().zip(entities) {
        *world
            .get_mut::<UiTransform>(entity)
            .ok_or("Missing O12 transform")? = draw::transform(item);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pan_zoom_revisits_world_levels_and_settles() {
        for index in 0..POSES.len() {
            assert_eq!(step(index as f64 / 5.), index);
        }
        assert_eq!(step(3.), 0);
        assert_eq!(step(-0.2), 0);
        assert_eq!(items(3), items(4));
        assert_eq!(items(5), items(10));
        assert_eq!(items(0), items(8));
        assert_eq!(items(12), items(13));
        assert_eq!(items(0), items(14));
    }
}
