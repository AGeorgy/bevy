//! Build the untuned hierarchy in ascending item order.
use super::{
    fixtures::{Group, Item, Result, PALETTE},
    matched,
};
use bevy::{
    prelude::*,
    sdf::{
        composition::{Boolean, Join},
        Shape,
    },
    sdf_ui::*,
    ui::InterpolationColorSpace,
};
pub fn fill(rgb: [f32; 3], alpha: f32) -> SdfFill {
    SdfFill::solid(LinearRgba::new(rgb[0], rgb[1], rgb[2], alpha)).unwrap()
}
fn node(size: [f32; 2]) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: px(size[0]),
        height: px(size[1]),
        ..default()
    }
}
pub fn transform(item: &Item) -> UiTransform {
    let rotation = Rot2::radians(item.angle);
    let at = item.center + rotation * (item.offset * item.scale) - Vec2::ONE;
    UiTransform {
        translation: Val2::px(at.x, at.y),
        scale: Vec2::splat(item.scale),
        rotation,
    }
}
fn group(
    world: &mut World,
    parent: Entity,
    item: &Item,
    group: &Group,
    index: usize,
) -> Result<()> {
    let spawn = |world: &mut World, parent, shape, x: f32, y: f32| {
        world
            .spawn((
                ChildOf(parent),
                node([2.; 2]),
                UiTransform::from_xy(px(x), px(y)),
                SdfShape(shape),
            ))
            .id()
    };
    match *group {
        Group::Card => return Err("Card needs its clip parent"),
        Group::NestedCut => {
            world.entity_mut(parent).insert(SdfComposition(Join {
                operation: Boolean::Subtract,
                ..default()
            }));
            spawn(world, parent, Shape::circle(1.6)?, 0., 0.);
            let remote = world
                .spawn((ChildOf(parent), node([2.; 2]), SdfComposition::default()))
                .id();
            // Every fifth union touches the base and must survive pruning.
            let x = if (index / 5).is_multiple_of(5) {
                3.
            } else {
                20.
            };
            spawn(world, remote, Shape::circle(1.)?, x, 0.);
            spawn(world, remote, Shape::circle(1.)?, x + 1., 0.);
            spawn(world, parent, item.shape.clone(), 0., 0.);
        }
        Group::Painted => {
            world.entity_mut(parent).insert((
                SdfShape(item.shape.clone()),
                SdfEffects {
                    glow: Some(Halo {
                        color: fill(PALETTE[(index + 1) % 3], 0.7),
                        radius: 1_f32.try_into()?,
                        intensity: 0.6_f32.try_into()?,
                    }),
                    ..default()
                },
            ));
        }
        Group::Panel { hole } => {
            world.entity_mut(parent).insert((
                SdfComposition(Join {
                    operation: Boolean::Subtract,
                    ..default()
                }),
                SdfStroke {
                    width: StrokeWidth::Scaled(1_f32.try_into()?),
                    paint: fill(PALETTE[(index + 1) % 3], 1.),
                    ..default()
                },
                SdfEffects {
                    shadow: Some(Shadow::new(
                        [2., 3.],
                        fill([0.; 3], 0.3),
                        3_f32.try_into()?,
                    )?),
                    glow: Some(Halo {
                        color: SdfFill::default(),
                        radius: 8_f32.try_into()?,
                        intensity: 0.25_f32.try_into()?,
                    }),
                    ..default()
                },
            ));
            spawn(world, parent, Shape::circle(hole)?, 0., 0.);
            spawn(world, parent, item.shape.clone(), 0., 0.);
        }
        Group::Pair { op, nested, cutoff } => {
            let d = item.half.x * 2.;
            world.entity_mut(parent).insert(SdfComposition(Join {
                operation: [
                    Boolean::Union,
                    Boolean::Intersection,
                    Boolean::Subtract,
                    Boolean::Xor,
                ][op],
                strength: (cutoff / 4.).try_into()?,
                ..default()
            }));
            spawn(world, parent, item.shape.clone(), -0.16 * d, 0.);
            let right = if nested {
                world
                    .spawn((ChildOf(parent), node([2.; 2]), SdfComposition::default()))
                    .id()
            } else {
                parent
            };
            spawn(world, right, item.shape.clone(), 0.16 * d, 0.);
            if nested {
                spawn(world, right, Shape::circle(0.14 * d)?, 0.16 * d, -0.25 * d);
            }
        }
    }
    Ok(())
}
pub fn spawn(world: &mut World, root: Entity, items: &[Item]) -> Result<Vec<Entity>> {
    let mut entities = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        if matches!(item.group, Some(Group::Card)) {
            entities.push(card(world, root, item, i)?);
            continue;
        }
        let color = fill(PALETTE[i % 3], item.alpha);
        let id = world
            .spawn((ChildOf(root), node([2.; 2]), transform(item), color))
            .id();
        if let Some(compound) = &item.group {
            group(world, id, item, compound, i)?;
        } else {
            let mut entity = world.entity_mut(id);
            entity.insert(SdfShape(item.shape.clone()));
            if item.width > 0. {
                entity.insert((
                    SdfFill::NONE,
                    SdfStroke {
                        paint: color,
                        width: StrokeWidth::Scaled(item.width.try_into()?),
                        ..default()
                    },
                ));
            }
        }
        entities.push(id);
    }
    Ok(entities)
}
pub fn matched_scene(world: &mut World, root: Entity, stimulus: &matched::Stimulus) -> Result<()> {
    for item in &stimulus.items {
        let mut parent = root;
        let mut position = Vec2::from(item.center);
        for &clip in &item.clips {
            let offset = (position - Vec2::from(clip) * 0.5 + 0.5).floor();
            parent = world
                .spawn((
                    ChildOf(parent),
                    Node {
                        overflow: Overflow::clip(),
                        ..node(clip)
                    },
                    UiTransform::from_xy(px(offset.x), px(offset.y)),
                ))
                .id();
            position -= offset;
        }
        let offset = position - Vec2::from(item.size) * 0.5 + Vec2::from(item.delta);
        let [w, h] = item.size;
        let shape = if stimulus.case == 3 {
            Shape::circle(w * 0.5)?
        } else {
            Shape::rounded_box(w, h, [item.radius; 4])?
        };
        let paint = fill(item.color, 1.);
        let mut entity = world.spawn((
            ChildOf(parent),
            node(item.size),
            UiTransform {
                translation: Val2::px(offset.x, offset.y),
                rotation: Rot2::radians(item.angle),
                scale: Vec2::splat(item.scale),
            },
            SdfShape(shape),
            paint,
        ));
        if item.border > 0. {
            entity.insert((
                SdfFill::NONE,
                SdfStroke {
                    paint,
                    width: StrokeWidth::Scaled(item.border.try_into()?),
                    alignment: StrokeAlignment::Inner,
                },
            ));
        }
        if item.ramp > 0 {
            let axis = match item.ramp {
                1 => Ramp::Linear(core::f32::consts::FRAC_PI_2),
                2 => Ramp::Radial {
                    center: [0.5; 2],
                    extent: Extent::Ellipse([item.radial_radius; 2]),
                },
                _ => Ramp::Conic {
                    center: [0.5; 2],
                    start: 0.,
                },
            };
            let mut g = SdfGradient::new(
                axis,
                stimulus.palette.map(|c| Stop::auto(fill(c, 1.))).to_vec(),
            )?;
            g.space = InterpolationColorSpace::LinearRgba;
            entity.insert(SdfGradients {
                fill: Some(g),
                stroke: None,
            });
        }
        if item.shadow {
            entity.insert(SdfEffects {
                shadow: Some(Shadow::new(
                    [2., 3.],
                    fill([0.; 3], 0.3),
                    3_f32.try_into()?,
                )?),
                ..default()
            });
        }
    }
    Ok(())
}

/// Untimed diagnostic. At phase zero tile boundaries cross the overlap
/// at (96,64) and the inner layer at (160,64).
pub fn tile_layers(world: &mut World, root: Entity, frame: u32) -> Result<()> {
    let fade = SdfOpacity(0.5_f32.try_into()?);
    let mut panel = node([176., 112.]);
    panel.overflow = Overflow::clip();
    let outer = world.spawn((ChildOf(root), panel, fade)).id();
    let inner = world.spawn((ChildOf(outer), node([176., 112.]), fade)).id();
    let dx = 8. * Vec2::from_angle(super::fixtures::theta(frame)).y;
    for (parent, x, r, color) in [
        (outer, 78., 32., [1., 0., 0.]),
        (outer, 114., 32., [0., 0., 1.]),
        (inner, 160., 24., [0., 1., 0.]),
    ] {
        world.spawn((
            ChildOf(parent),
            node([2.; 2]),
            UiTransform::from_xy(px(x + dx - 1.), px(63.)),
            SdfShape(Shape::circle(r)?),
            fill(color, 1.),
        ));
    }
    Ok(())
}

// A clipped control with a smooth tab and two overlapping punches. Only
// the finished difference owns paint, stroke, lights and surface effects.
fn card(world: &mut World, root: Entity, item: &Item, i: usize) -> Result<Entity> {
    let clip = world
        .spawn((
            ChildOf(root),
            Node {
                overflow: Overflow::clip(),
                ..node([88.; 2])
            },
            UiTransform::from_xy(px(item.center.x - 44.), px(item.center.y - 44.)),
        ))
        .id();
    let mut gradient = SdfGradient::new(
        Ramp::Linear(0.9),
        vec![
            Stop::auto(fill(PALETTE[i % 3], 1.)),
            Stop::auto(fill(PALETTE[(i + 1) % 3], 1.)),
        ],
    )?;
    gradient.space = InterpolationColorSpace::LinearRgba;
    let white = fill([1.; 3], 1.);
    let result = world
        .spawn((
            ChildOf(clip),
            node([56., 32.]),
            UiTransform {
                translation: Val2::px(16., 28.),
                scale: Vec2::splat(item.scale),
                ..default()
            },
            SdfComposition(Join {
                operation: Boolean::Subtract,
                ..default()
            }),
            SdfGradients {
                fill: Some(gradient),
                stroke: None,
            },
            SdfOpacity(0.9_f32.try_into()?),
            SdfStroke {
                width: StrokeWidth::Scaled(1.5_f32.try_into()?),
                paint: white,
                ..default()
            },
            SdfEffects {
                blur: 4.25_f32.try_into()?,
                shadow: Some(Shadow::new(
                    [2., 3.],
                    fill([0.; 3], 0.7),
                    2_f32.try_into()?,
                )?),
                glow: Some(Halo {
                    color: fill(PALETTE[(i + 2) % 3], 0.6),
                    radius: 3_f32.try_into()?,
                    intensity: 0.65_f32.try_into()?,
                }),
                ..default()
            },
            SdfLighting {
                lights: vec![
                    SdfLight::ambient(white, 0.65)?,
                    SdfLight::disk(white, 0.35, [8., -6.], 0., 32., Falloff::Inverse)?,
                ],
                ..default()
            },
        ))
        .id();
    for x in [-8., -1.] {
        world.spawn((
            ChildOf(result),
            node([2.; 2]),
            UiTransform::from_xy(px(27. + x), px(15)),
            SdfShape(Shape::circle(7.)?),
        ));
    }
    let base = world
        .spawn((
            ChildOf(result),
            node([2.; 2]),
            UiTransform::from_xy(px(27), px(15)),
            SdfComposition(Join {
                strength: 1.5_f32.try_into()?,
                ..default()
            }),
        ))
        .id();
    let corners = [
        [-22., -14.],
        [18., -14.],
        [22., -10.],
        [22., 10.],
        [18., 14.],
        [-22., 14.],
        [-26., 10.],
        [-26., -10.],
    ];
    let mut points = Vec::new();
    for j in 0..8 {
        let a = Vec2::from(corners[j]);
        let b = Vec2::from(corners[(j + 1) % 8]);
        for k in 0..4 {
            points.push(a.lerp(b, k as f32 / 4.).to_array());
        }
    }
    world.spawn((
        ChildOf(base),
        node([2.; 2]),
        SdfShape(Shape::polygon(&points)?),
    ));
    world.spawn((
        ChildOf(base),
        node([2.; 2]),
        UiTransform::from_xy(px(21), px(0)),
        SdfShape(Shape::circle(9.)?),
    ));
    Ok(result)
}
