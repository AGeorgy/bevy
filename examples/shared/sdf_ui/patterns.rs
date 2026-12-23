//! One explicit copy list per pattern, shared by O06 and the O13 detector.
use super::{
    args::RepeatGrid,
    draw::fill,
    fixtures::{Result, PALETTE},
};
use bevy::{
    math::Affine2,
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
    let grid = |pitch, x, y| explicit_grid(pitch, x + 1, y + 1);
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
                .unwrap()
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
            .map(|c| c.0.count().unwrap())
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

// The historical and baseline fixtures deliberately construct every transform.
// They must not obtain references by expanding the descriptor under test.
fn explicit_grid([dx, dy]: [f32; 2], columns: i32, rows: i32) -> Result<Repetition> {
    let mut list = Vec::new();
    for y in 0..rows {
        for x in 0..columns {
            list.push(CopyTransform::new(
                [x as f32 * dx, y as f32 * dy],
                0.,
                1.,
                false,
            )?);
        }
    }
    Ok(Repetition::new(list))
}

impl RepeatGrid {
    pub fn scale(self, seconds: f64) -> f32 {
        self.fixed.unwrap_or_else(|| {
            let phase = (seconds.max(0.).rem_euclid(3.) / 3.) as f32;
            1.25 - 0.75 * Vec2::from_angle(core::f32::consts::TAU * phase).x
        })
    }

    pub fn authored(self) -> usize {
        (self.columns * self.rows) as usize
    }

    fn copies(self, compact: bool) -> Result<Repetition> {
        if compact {
            Repetition::grid(
                [6.; 2],
                [0, self.columns - 1],
                [0, self.rows - 1],
                false,
                [false; 2],
            )
        } else {
            explicit_grid([6.; 2], self.columns, self.rows)
        }
    }

    pub fn spawn(self, world: &mut World, root: Entity, t: f64, compact: bool) -> Result<Entity> {
        world
            .entity_mut(root)
            .insert(UiTransform::from_scale(Vec2::splat(self.scale(t))));
        let center = [
            960. - 3. * (self.columns - 1) as f32,
            540. - 3. * (self.rows - 1) as f32,
        ];
        Ok(leaf(
            world,
            root,
            center,
            Shape::circle(2.)?,
            self.copies(compact)?,
        ))
    }

    // Independent geometric check in screen coordinates after layout. There are
    // no ancestor clips in this fixture. Never materialize placements here.
    fn visible(self, transform: Affine2) -> usize {
        let viewport = Vec2::new(1920., 1080.);
        let radius = 2. * transform.matrix2.x_axis.length();
        let mut visible = 0;
        for y in 0..self.rows {
            for x in 0..self.columns {
                let p = transform.transform_point2(6. * Vec2::new(x as f32, y as f32));
                if p.distance_squared(p.clamp(Vec2::ZERO, viewport)) < radius * radius {
                    visible += 1;
                }
            }
        }
        visible
    }

    pub fn measured(self, world: &World, entity: Entity) -> Option<(usize, usize, f32)> {
        let transform = **world.get::<bevy::ui::UiGlobalTransform>(entity)?;
        let count = world.get::<SdfCopies>(entity)?.0.count()?;
        (count == self.authored()).then(|| {
            (
                count,
                self.visible(transform),
                transform.matrix2.x_axis.length(),
            )
        })
    }
}

fn leaf(
    world: &mut World,
    root: Entity,
    [x, y]: [f32; 2],
    shape: Shape,
    copies: Repetition,
) -> Entity {
    world
        .spawn((
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                left: px(x - 150.),
                top: px(y - 100.),
                width: px(300.),
                height: px(200.),
                ..default()
            },
            SdfShape(shape),
            SdfCopies(copies),
            fill(PALETTE[0], 1.),
        ))
        .id()
}

#[cfg(test)]
mod count_tests {
    use super::*;
    #[test]
    fn fixed_and_animated_arrays_have_independent_visibility() {
        for count in [10, 100, 1000, 10000] {
            for (id, zoom) in [("half", 0.5), ("one", 1.), ("two", 2.), ("animated", 0.5)] {
                let grid = RepeatGrid::parse(&format!("repeat-{count}-{id}")).unwrap();
                assert_eq!(grid.authored(), count);
                let dots = grid.copies(true).unwrap();
                assert_eq!(dots.count(), Some(count));
                assert!(dots.copies().is_none());
                assert_eq!(grid.scale(0.), zoom);
                assert_eq!(grid.scale(1.5), grid.fixed.unwrap_or(2.));
                assert_eq!(grid.scale(3.), zoom);
                for t in 0..=8 {
                    let scale = grid.scale(f64::from(t) * 0.375);
                    let offset = Vec2::new(960., 540.)
                        - 3. * scale * Vec2::new((grid.columns - 1) as f32, (grid.rows - 1) as f32);
                    let transform =
                        Affine2::from_scale_angle_translation(Vec2::splat(scale), 0., offset);
                    assert_eq!(grid.visible(transform), count);
                }
                assert_eq!(
                    grid.visible(Affine2::from_translation(Vec2::new(-3., 0.))),
                    count - grid.rows as usize
                );
            }
        }
    }
}

/// Verification-only controls. Explicit branches use the prescribed positions
/// independently, never an iterator over a procedural descriptor.
pub fn check(world: &mut World, root: Entity, id: &str, compact: bool) -> Result<()> {
    use bevy::sdf_ui::{Ramp, SdfGradient, SdfGradients, Stop};
    let asymmetric = Shape::triangle([[-28., -20.], [0., 32.], [40., 14.]])?;
    if id != "repeat-extra" {
        // Copies immediately outside these limits have no painted support on
        // the target. Both controls include negative grid columns and a step
        // beyond the viewport for every unbounded direction.
        let row = id == "repeat-row";
        let placements = if compact {
            if row {
                Repetition::row(360., true, true)?
            } else {
                Repetition::infinite_grid([360., 320.], [true, false])?
            }
        } else {
            let mut list = Vec::new();
            for y in if row { 0..=0 } else { -2..=2 } {
                for x in if row { 0..=3 } else { -3..=3 } {
                    list.push(CopyTransform::new(
                        [360. * x as f32, 320. * y as f32],
                        0.,
                        1.,
                        x % 2 != 0,
                    )?);
                }
            }
            Repetition::new(list)
        };
        leaf(world, root, [960.25, 540.5], asymmetric, placements);
        return Ok(());
    }

    // One mirrored perimeter, including all four corners exactly once.
    let perimeter = if compact {
        Repetition::grid([110., 90.], [-1, 1], [-1, 1], true, [true, false])?
    } else {
        let mut list = Vec::new();
        for y in -1..=1 {
            for x in -1..=1 {
                if x != 0 || y != 0 {
                    list.push(CopyTransform::new(
                        [110. * x as f32, 90. * y as f32],
                        0.,
                        1.,
                        x != 0,
                    )?);
                }
            }
        }
        Repetition::new(list)
    };
    let eid = leaf(world, root, [320.5, 280.25], asymmetric.clone(), perimeter);
    let gradient = SdfGradient::new(
        Ramp::Linear(0.7),
        vec![
            Stop::auto(fill(PALETTE[0], 1.)),
            Stop::auto(fill(PALETTE[1], 1.)),
        ],
    )?;
    world.entity_mut(eid).insert(SdfGradients {
        fill: Some(gradient),
        stroke: None,
    });

    let pivot = Vec2::new(0., 110.);
    let radial = if compact {
        Repetition::polar(4, 0., pivot.into(), false)?
    } else {
        let mut list = Vec::new();
        for i in 0..4 {
            let angle = i as f32 * core::f32::consts::FRAC_PI_2;
            list.push(CopyTransform::new(
                (pivot - Rot2::radians(angle) * pivot).into(),
                angle,
                1.,
                false,
            )?);
        }
        Repetition::new(list)
    };
    leaf(world, root, [960., 160.], asymmetric, radial);
    let gradient_row = if compact {
        Repetition::grid([76., 1.], [-1, 1], [0, 0], false, [false; 2])?
    } else {
        Repetition::new(
            [-76., 0., 76.]
                .into_iter()
                .map(|x| CopyTransform::new([x, 0.], 0., 1., false))
                .collect::<Result<_>>()?,
        )
    };
    let direction = leaf(
        world,
        root,
        [1560.5, 280.5],
        Shape::circle(26.)?,
        gradient_row,
    );
    world.entity_mut(direction).insert(SdfInspection::Direction);

    // The oversized copy reaches past the next center, the smaller one
    // removes the original surface. A translated exception widens the bound.
    for (i, big) in [0, 2].into_iter().enumerate() {
        let large = CopyTransform::new([big as f32 * 60. - 60., 0.], 0., 7., false)?;
        let small = CopyTransform::new([0., -90.], 0., 0.4, false)?;
        let copies = if compact {
            let mut grid = Repetition::grid([60., 1.], [-1, 1], [0, 0], false, [false; 2])?;
            grid.replace([big - 1, 0], large)?;
            grid.replace([0, 0], small)?;
            grid
        } else {
            let mut list = vec![
                CopyTransform::new([-60., 0.], 0., 1., false)?,
                small,
                CopyTransform::new([60., 0.], 0., 1., false)?,
            ];
            list[big as usize] = large;
            Repetition::new(list)
        };
        let row = leaf(
            world,
            root,
            [520.5 + 840. * i as f32, 780.25],
            Shape::circle(12.)?,
            copies,
        );
        if i == 1 {
            world.entity_mut(row).insert(SdfInspection::Distance);
        }
    }
    Ok(())
}
