//! One explicit copy list per pattern, shared by O06 and the O13 detector.
use super::{
    draw::fill,
    fixtures::{Result, PALETTE},
};
use bevy::{
    prelude::*,
    sdf::{
        modifiers::{CopyTransform, Repetition},
        Shape,
    },
    sdf_ui::{SdfCopies, SdfInspection, SdfShape},
};

pub const COUNT: usize = 9;

/// The common parent scrolls and zooms about the viewport center once per screen.
pub fn pose(seconds: f64) -> UiTransform {
    let v = Vec2::from_angle(core::f32::consts::TAU * (seconds.rem_euclid(3.) / 3.) as f32);
    UiTransform {
        translation: Val2::px(55.5 * v.y, 13.25 * (1. - v.x)),
        scale: Vec2::splat(1. + 0.125 * v.y),
        ..default()
    }
}

fn variable(scales: [f32; 3]) -> Result<Repetition> {
    let copies = scales
        .into_iter()
        .enumerate()
        .map(|(i, scale)| CopyTransform::new([10. * i as f32, 0.], 0., scale, false))
        .collect::<Result<_>>()?;
    Ok(Repetition::new(copies))
}

pub fn spawn(world: &mut World, root: Entity, t: f64) -> Result<()> {
    world.entity_mut(root).insert(pose(t));
    let grid = |pitch, x, y| Repetition::grid(pitch, [0, x], [0, y], false, [false; 2]);
    let right = variable([1., 1., 14.])?;
    let patterns = [
        (
            [180., 250., 1.],
            Shape::rectangle(2., 290.)?,
            Some(grid([105., 1.], 4, 0)?),
        ),
        (
            [390., 130., 1.],
            Shape::rectangle(480., 2.)?,
            Some(grid([1., 80.], 0, 3)?),
        ),
        (
            [930., 130., 1.],
            Shape::circle(12.)?,
            Some(grid([94., 110.], 3, 2)?),
        ),
        (
            [180., 510., 1.],
            Shape::rectangle(16., 64.)?,
            Some(grid([105., 1.], 4, 0)?),
        ),
        (
            [930., 510., 1.],
            Shape::capsule([-20., 0.], [20., 0.], 5.)?,
            Some(grid([94., 1.], 4, 0)?),
        ),
        ([180., 790., 9.], Shape::circle(1.)?, Some(right.clone())),
        (
            [800., 790., 9.],
            Shape::circle(1.)?,
            Some(variable([14., 1., 1.])?),
        ),
        ([1412., 790., 8.], Shape::circle(1.)?, Some(right)),
        // One independent bounded item makes tile-list activity observable.
        ([1690., 320., 1.], Shape::circle(34.)?, None),
    ];
    for (i, ([x, y, scale], shape, copies)) in patterns.into_iter().enumerate() {
        let mut entity = world.spawn((
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                left: px(x - 40.),
                top: px(y - 18.),
                width: px(80.),
                height: px(36.),
                ..default()
            },
            UiTransform::from_scale(Vec2::splat(scale)),
            SdfShape(shape),
            fill(PALETTE[i % 3], 1.),
        ));
        if let Some(copies) = copies {
            entity.insert(SdfCopies(copies));
        }
        if i == 7 {
            entity.insert(SdfInspection::Distance);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn asymmetric_extents_cross_neighbor_cells_in_both_directions() {
        for (scales, point) in [([1., 1., 14.], 7.), ([14., 1., 1.], 13.)] {
            let field = variable(scales).unwrap();
            let distances = field
                .copies()
                .iter()
                .map(|copy| {
                    let (inv, scale) = copy.parameters();
                    (inv.transform_point2(Vec2::new(point, 0.)).length() - 1.) * scale
                })
                .collect::<Vec<_>>();
            assert!(distances[1] > 0.);
            assert!(distances.into_iter().any(|d| d < -0.9));
        }
    }

    #[test]
    fn pattern_scene_has_finite_ends_and_a_distance_probe() {
        let mut world = World::new();
        let root = world.spawn_empty().id();
        spawn(&mut world, root, 0.).unwrap();
        let children = world.get::<Children>(root).unwrap();
        assert_eq!(children.len(), COUNT);
        let counts = children
            .iter()
            .filter_map(|id| world.get::<SdfCopies>(id))
            .map(|c| c.0.copies().len())
            .collect::<Vec<_>>();
        assert_eq!(counts, [5, 4, 12, 5, 5, 3, 3, 3]);
        assert_eq!(
            world.get::<SdfInspection>(children[7]),
            Some(&SdfInspection::Distance)
        );
        assert_eq!(pose(0.), pose(3.));
        assert_ne!(pose(0.).scale, pose(0.75).scale);
        assert_ne!(pose(0.).translation, pose(0.75).translation);
    }
}
