//! Hard and smooth operations, sampled on both sides of their boundaries.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    sdf::{
        composition::{Boolean, Join, Profile},
        Shape,
    },
    sdf_ui::{SdfAntialias, SdfComposition, SdfFill, SdfShape},
    sdf_ui_render::SdfUiCamera,
};
#[derive(Resource)]
struct Scene {
    image: Handle<Image>,
    frame: u32,
    stage: usize,
}
#[derive(Component)]
struct Cell(usize);
fn join(i: usize, stage: usize) -> Join {
    use Profile::*;
    Join {
        operation: [
            Boolean::Union,
            Boolean::Intersection,
            Boolean::Subtract,
            Boolean::Xor,
        ][i % 4],
        profile: [
            Quadratic,
            Cubic,
            Quartic,
            Exponential,
            Root,
            Sigmoid,
            Circular,
            CircularApproximation,
            Geometric,
        ][stage],
        strength: if i < 4 { 0_f32 } else { 2. }.try_into().unwrap(),
    }
}
mod support;
fn main() -> AppExit {
    if let Some(mode) = std::env::args().nth(1) {
        cancellation(&mode);
        return AppExit::Success;
    }
    let mut app = support::app();
    app.add_systems(Startup, setup).add_systems(Update, capture);
    support::run(app)
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(320, 160, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((SdfUiCamera, RenderTarget::Image(image.clone().into())))
        .id();
    for i in 0..8 {
        let group = commands
            .spawn((
                Cell(i),
                UiTargetCamera(camera),
                Node {
                    position_type: PositionType::Absolute,
                    left: px((i % 4) as f32 * 80.),
                    top: px((i / 4) as f32 * 80.),
                    width: px(80),
                    height: px(80),
                    overflow: Overflow::clip(),
                    ..default()
                },
                SdfComposition(join(i, 0)),
                SdfAntialias(0_f32.try_into().unwrap()),
            ))
            .id();
        for (x, color) in [
            (10, LinearRgba::new(1., 0., 0., 1.)),
            (30, LinearRgba::new(0., 0., 1., 1.)),
        ] {
            commands.spawn((
                ChildOf(group),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(x),
                    top: px(20),
                    width: px(40),
                    height: px(40),
                    ..default()
                },
                SdfShape(Shape::circle(20.).unwrap()),
                SdfFill::solid(color).unwrap(),
                SdfAntialias(0_f32.try_into().unwrap()),
            ));
        }
    }
    commands.insert_resource(Scene {
        image,
        frame: 0,
        stage: 0,
    });
}
fn capture(mut commands: Commands, mut scene: ResMut<Scene>) {
    scene.frame += 1;
    if scene.frame == 5 {
        commands
            .spawn(Screenshot::image(scene.image.clone()))
            .observe(check);
    }
    assert!(scene.frame < 300);
}
fn check(
    event: On<ScreenshotCaptured>,
    mut commands: Commands,
    mut scene: ResMut<Scene>,
    mut cells: Query<(&Cell, &mut SdfComposition)>,
) {
    let mut wrong = 0;
    for i in 0..8 {
        let op = join(i, scene.stage);
        for y in 0..80 {
            for x in 0..80 {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let a = p.distance(Vec2::new(30., 40.)) - 20.;
                let b = p.distance(Vec2::new(50., 40.)) - 20.;
                let blend = op.evaluate(a, b);
                if blend.distance.abs() < 0.01 {
                    continue;
                }
                let color = event
                    .image
                    .get_color_at(x + 80 * (i % 4) as u32, y + 80 * (i / 4) as u32)
                    .unwrap()
                    .to_linear();
                let (r, b) = if blend.distance < 0. {
                    (1. - blend.second, blend.second)
                } else {
                    (0., 0.)
                };
                if (color.red - r).abs() > 0.012
                    || (color.blue - b).abs() > 0.012
                    || color.green > 0.01
                {
                    if wrong == 0 {
                        println!("cell {i} at {p:?} expected {r} {b}, got {color:?}");
                    }
                    wrong += 1;
                }
            }
        }
    }
    println!("profile {}: {wrong} mismatches", scene.stage);
    assert_eq!(wrong, 0);
    scene.stage += 1;
    scene.frame = 0;
    if scene.stage == 9 {
        commands.write_message(AppExit::Success);
        return;
    }
    for (cell, mut composition) in &mut cells {
        composition.0 = join(cell.0, scene.stage);
    }
}

#[path = "support/gate.rs"]
mod gate;
#[path = "../../../../../crates/bevy_sdf_ui_render/tests/support/oracle.rs"]
mod oracle;
#[derive(Component)]
struct Side(f32);

fn cancellation(mode: &str) {
    use bevy::sdf_ui::{SdfStroke, StrokeWidth};
    let size = Vec2::new(40., 20.);
    let offsets = [0., 0.25, 12., 0., 0.25, 12., 0.];
    gate::run::<7>(
        mode,
        "cancel",
        [600, 40],
        Color::NONE,
        |world, camera| {
            extra_cancellations(world, camera, size);
            for i in 0..12 {
                let at = size * Vec2::new((i % 6) as f32, (i / 6) as f32) + size * 0.5;
                let mut group = world.spawn((
                    UiTargetCamera(camera),
                    gate::node(size, at),
                    UiTransform::from_xy(px(0.5), px(0.5)),
                    SdfComposition(Join {
                        operation: if i < 6 {
                            Boolean::Xor
                        } else {
                            Boolean::Subtract
                        },
                        ..default()
                    }),
                    if i % 3 == 1 {
                        SdfFill::NONE
                    } else {
                        SdfFill::default()
                    },
                    SdfAntialias((((i / 3) % 2) as f32).try_into().unwrap()),
                ));
                if i % 3 != 0 {
                    group.insert(SdfStroke {
                        paint: SdfFill::default(),
                        width: StrokeWidth::Scaled(2_f32.try_into().unwrap()),
                        ..default()
                    });
                }
                let owner = group.id();
                for side in [0.5, -0.5] {
                    world.spawn((
                        ChildOf(owner),
                        gate::node(size, size / 2.),
                        Side(side),
                        UiTransform::default(),
                        SdfShape(Shape::ellipse(10., 5.).unwrap()),
                    ));
                }
            }
        },
        |world, step| {
            world.resource_mut::<ClearColor>().0 = if (3..6).contains(&step) {
                Color::linear_rgb(0., 0., 1.)
            } else {
                Color::NONE
            };
            for (side, mut t) in world.query::<(&Side, &mut UiTransform)>().iter_mut(world) {
                t.translation = Val2::px(side.0 * offsets[step], 0.);
            }
        },
        |frame, step| {
            let pixels = frame.data.as_ref().unwrap();
            let backdrop = if (3..6).contains(&step) {
                [0, 0, 255, 255]
            } else {
                [0; 4]
            };
            let mut wrong = [0; 12];
            for (i, misses) in wrong.iter_mut().enumerate() {
                let pixel = |x: usize, y: usize| {
                    let j = 4 * (600 * (20 * (i / 6) + y) + 40 * (i % 6) + x);
                    &pixels[j..j + 4]
                };
                if offsets[step] == 0. {
                    for y in 0..20 {
                        for x in 0..40 {
                            if pixel(x, y) != backdrop {
                                *misses += 1;
                            }
                        }
                    }
                } else {
                    let x = if offsets[step] == 0.25 { 10 } else { 4 };
                    let name = if i < 6 {
                        "audit-06-ellipse-xor"
                    } else {
                        "audit-06-ellipse-subtract"
                    };
                    assert_eq!(
                        oracle::reference(name, x as f64 - 20., 0., 1., offsets[step].into())[0],
                        1.
                    );
                    if pixel(x, 10)[0] == 0 {
                        *misses += 1;
                    }
                    // x=0 y=4 lies on both ellipses for separation 12. This
                    // crossing is exposed even though the two samples agree.
                    if offsets[step] == 12. && i % 3 != 0 && pixel(20, 14)[0] == 0 {
                        *misses += 1;
                    }
                }
            }
            let mut extras = [0; 9];
            for y in 0..40 {
                for x in 240..600 {
                    let i = (x - 240) / 40;
                    let j = 4 * (600 * y + x);
                    let pixel = &pixels[j..j + 4];
                    match i {
                        // The surviving disk at x=+15 must remain painted.
                        5 if x % 40 >= 31 => {
                            if x % 40 == 35 && y % 20 == 10 && pixel[0] != 255 {
                                extras[i] += 1;
                            }
                        }
                        // Tangency leaves no component. Moving the smaller
                        // ellipse right by a quarter pixel exposes a crescent.
                        8 => {
                            if x % 40 == 30 && y % 20 == 10 && pixel[0] == 0 {
                                extras[i] += 1;
                            }
                        }
                        // A displaced cutter leaves a sliver on the left.
                        6 => {
                            if x % 40 == 11 && y % 20 == 10 && pixel[0] == 0 {
                                extras[i] += 1;
                            }
                        }
                        _ => {
                            if pixel != backdrop {
                                extras[i] += 1;
                            }
                        }
                    }
                }
            }
            println!("extra {extras:?}");
            assert_eq!(extras, [0; 9]);
            println!("cancel {step} {wrong:?} backdrop={backdrop:?}");
            assert_eq!(wrong, [0; 12]);
        },
    );
}

fn extra_cancellations(world: &mut World, camera: Entity, size: Vec2) {
    use bevy::sdf_ui::{SdfMask, SdfModifiers, SdfStroke, StrokeWidth};
    let stroke = SdfStroke {
        paint: SdfFill::default(),
        width: StrokeWidth::Scaled(2_f32.try_into().unwrap()),
        ..default()
    };
    let dim = SdfFill::solid(LinearRgba::new(1., 0.4, 0., 0.5)).unwrap();
    for row in 0..2 {
        for col in 0..9 {
            let at = size * Vec2::new(6. + col as f32, row as f32) + size * 0.5;
            let root = world
                .spawn((
                    UiTargetCamera(camera),
                    gate::node(size, at),
                    UiTransform::from_xy(px(0.5), px(0.5)),
                    SdfFill::default(),
                    stroke,
                ))
                .id();
            if col >= 7 {
                world
                    .entity_mut(root)
                    .insert(SdfAntialias((row as f32).try_into().unwrap()));
            }
            let outer = if col == 5 {
                world.entity_mut(root).insert(SdfComposition::default());
                world.spawn((
                    ChildOf(root),
                    gate::node(size, size / 2. + Vec2::new(15., 0.)),
                    SdfShape(Shape::circle(2.).unwrap()),
                ));
                world
                    .spawn((ChildOf(root), gate::node(size, size / 2.)))
                    .id()
            } else {
                root
            };
            world.entity_mut(outer).insert(SdfComposition(Join {
                operation: if row == 0 && col < 7 {
                    Boolean::Xor
                } else {
                    Boolean::Subtract
                },
                ..default()
            }));
            for first in [true, false] {
                let owner = if first && col == 4 {
                    world
                        .spawn((
                            ChildOf(outer),
                            gate::node(size, size / 2.),
                            SdfComposition::default(),
                            dim,
                        ))
                        .id()
                } else {
                    outer
                };
                let mut shape = world.spawn((
                    ChildOf(owner),
                    gate::node(size, size / 2.),
                    SdfShape(Shape::ellipse(10., 5.).unwrap()),
                    if first { dim } else { SdfFill::default() },
                ));
                if col >= 7 && !first {
                    shape.insert((
                        SdfShape(Shape::ellipse(8., 4.).unwrap()),
                        UiTransform::from_xy(px(if col == 7 { 2. } else { 2.25 }), px(0)),
                    ));
                }
                if col == 1 && first {
                    shape.insert(SdfModifiers::default());
                }
                if (first && matches!(col, 2 | 6)) || col == 3 {
                    let mut mask =
                        SdfMask::new([1, 1], vec![if first { dim } else { SdfFill::default() }])
                            .unwrap();
                    if col != 2 {
                        mask.set_displacement([3., 0., 0.]).unwrap();
                    }
                    shape.insert(mask);
                }
            }
        }
    }
}
