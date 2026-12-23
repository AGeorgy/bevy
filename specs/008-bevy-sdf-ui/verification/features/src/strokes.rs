//! Check stroke placement using physical pixel centers on an offscreen target.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    sdf::Shape,
    sdf_ui::{SdfAntialias, SdfFill, SdfStroke, StrokeAlignment, StrokeWidth},
    sdf_ui_render::SdfUiCamera,
};

#[derive(Resource)]
struct Probe {
    image: Handle<Image>,
    stage: u32,
    frame: u32,
}

mod support;
fn main() -> AppExit {
    if let Some(mode) = std::env::args().nth(1) {
        if std::env::args().nth(2).as_deref() == Some("mixed") {
            mixed(&mode);
        } else {
            compounds(&mode);
        }
        return AppExit::Success;
    }
    let mut app = support::app();
    app.add_systems(Startup, setup).add_systems(Update, capture);
    support::run(app)
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(256, 256, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((SdfUiCamera, RenderTarget::Image(image.clone().into())))
        .id();
    commands.spawn((
        UiTargetCamera(camera),
        Node {
            width: px(256),
            height: px(256),
            ..default()
        },
        UiTransform {
            rotation: Rot2::degrees(45.),
            scale: Vec2::new(2., 1.),
            ..default()
        },
        bevy::sdf_ui::SdfShape(Shape::rectangle(60., 60.).unwrap()),
        SdfFill::NONE,
        SdfStroke {
            paint: SdfFill::default(),
            width: StrokeWidth::Fixed(4_f32.try_into().unwrap()),
            ..default()
        },
        SdfAntialias(0_f32.try_into().unwrap()),
    ));
    commands.insert_resource(Probe {
        image,
        stage: 0,
        frame: 0,
    });
}
fn capture(mut commands: Commands, mut probe: ResMut<Probe>) {
    probe.frame += 1;
    if probe.frame == 6 {
        commands
            .spawn(Screenshot::image(probe.image.clone()))
            .observe(check);
    }
    assert!(probe.frame < 300);
}
fn check(
    event: On<ScreenshotCaptured>,
    mut commands: Commands,
    mut probe: ResMut<Probe>,
    mut stroke: Single<&mut SdfStroke>,
    mut transform: Single<&mut UiTransform, With<SdfStroke>>,
    mut shape: Single<&mut bevy::sdf_ui::SdfShape>,
) {
    let (lo, hi) = [
        (-2., 2.),
        (-4., 4.),
        (-4., 0.),
        (0., 4.),
        (0., 0.),
        (-2., 2.),
        (-2., 2.),
        (-2., 2.),
    ][probe.stage as usize];
    let mut count = 0;
    for y in 0..256 {
        for x in 0..256 {
            let p = Vec2::new(x as f32 - 127.5, y as f32 - 127.5);
            let q = if probe.stage == 0 || probe.stage >= 6 {
                Rot2::degrees(-45.) * p
            } else {
                p
            };
            if probe.stage < 6
                && (q.y.abs() > 12. || q.x < 0. || (probe.stage == 5 && q.y.abs() > 0.51))
            {
                continue;
            }
            let d = match probe.stage {
                6 => Shape::ellipse(60., 18.)
                    .unwrap()
                    .distance(q.to_array())
                    .unwrap(),
                7 => Shape::ellipse(30., 18.)
                    .unwrap()
                    .distance([q.x * 0.5, q.y])
                    .unwrap(),
                _ => q.x - 60.,
            };
            if (d.abs() - 2.).abs() < 0.01 {
                continue;
            }
            let expected = d >= lo && d < hi;
            let c = event.image.get_color_at(x, y).unwrap().to_linear();
            assert!(
                (c.green - if expected { 1. } else { 0. }).abs() < 0.02,
                "stage {} at {x},{y} distance {d} got {c:?}",
                probe.stage
            );
            count += 1;
        }
    }
    println!("stage {} passed {count} samples", probe.stage);
    transform.rotation = Rot2::IDENTITY;
    match probe.stage {
        0 => stroke.width = StrokeWidth::Scaled(4_f32.try_into().unwrap()),
        1 => {
            stroke.width = StrokeWidth::Fixed(4_f32.try_into().unwrap());
            stroke.alignment = StrokeAlignment::Inner;
        }
        2 => stroke.alignment = StrokeAlignment::Outer,
        3 => stroke.width = StrokeWidth::Fixed(0_f32.try_into().unwrap()),
        4 => {
            shape.0 = Shape::circle(30.).unwrap();
            stroke.width = StrokeWidth::Fixed(4_f32.try_into().unwrap());
            stroke.alignment = StrokeAlignment::Center;
        }
        5 => {
            shape.0 = Shape::ellipse(30., 18.).unwrap();
            transform.rotation = Rot2::degrees(45.);
        }
        6 => {
            transform.rotation = Rot2::degrees(45.);
            stroke.width = StrokeWidth::Scaled(4_f32.try_into().unwrap());
        }
        _ => {
            commands.write_message(AppExit::Success);
        }
    }
    probe.stage += 1;
    probe.frame = 0;
}

#[path = "support/gate.rs"]
mod gate;
#[derive(Component)]
struct ParentPose;
fn compounds(mode: &str) {
    use bevy::{
        sdf::composition::{Boolean, Join},
        sdf_ui::{SdfComposition, SdfShape},
    };
    let tile = Vec2::splat(160.);
    gate::run::<3>(
        mode,
        "stroke",
        [640, 650],
        Color::BLACK,
        |world, camera| {
            paint_controls(world, camera);
            for i in 0..8 {
                let at = Vec2::new((i % 4) as f32, (i / 4) as f32) * 160. + 80.;
                let parent = world
                    .spawn((
                        UiTargetCamera(camera),
                        gate::node(tile, at),
                        ParentPose,
                        UiTransform::default(),
                    ))
                    .id();
                let hole = i % 4 >= 2;
                let group = world
                    .spawn((
                        ChildOf(parent),
                        gate::node(tile, tile / 2.),
                        UiTransform::from_scale(Vec2::new(2., 1.)),
                        SdfComposition(Join {
                            operation: if hole {
                                Boolean::Subtract
                            } else {
                                Boolean::Union
                            },
                            ..default()
                        }),
                        SdfFill::NONE,
                        SdfStroke {
                            paint: SdfFill::default(),
                            width: if i % 2 == 0 {
                                StrokeWidth::Scaled(4_f32.try_into().unwrap())
                            } else {
                                StrokeWidth::Fixed(4_f32.try_into().unwrap())
                            },
                            ..default()
                        },
                        SdfAntialias(((i / 4) as f32).try_into().unwrap()),
                    ))
                    .id();
                let base = if hole {
                    world.spawn((
                        ChildOf(group),
                        gate::node(tile, tile / 2.),
                        SdfShape(Shape::rectangle(20., 16.).unwrap()),
                    ));
                    world
                        .spawn((
                            ChildOf(group),
                            gate::node(tile, tile / 2.),
                            SdfComposition::default(),
                        ))
                        .id()
                } else {
                    group
                };
                for x in [-12., 12.] {
                    world.spawn((
                        ChildOf(base),
                        gate::node(tile, tile / 2. + Vec2::X * x),
                        SdfShape(Shape::rectangle(36., 52.).unwrap()),
                    ));
                }
            }
        },
        |world, step| {
            for mut transform in world
                .query_filtered::<&mut UiTransform, With<ParentPose>>()
                .iter_mut(world)
            {
                transform.rotation = Rot2::degrees(if step == 1 { 30. } else { 0. });
            }
        },
        |frame, step| {
            let pixels = frame.data.as_ref().unwrap();
            compare_paint(pixels);
            let mut wrong = [0; 8];
            let mut checks = 0;
            for y in 0..320 {
                for x in 0..640 {
                    let i = x / 160 + 4 * (y / 160);
                    let p = Vec2::new((x % 160) as f32 - 79.5, (y % 160) as f32 - 79.5);
                    let q = (Rot2::degrees(if step == 1 { -30. } else { 0. }) * p).abs();
                    // Compare perpendicular cuts of both exposed rectangles. Avoid
                    // corners where the normal changes discontinuously.
                    let side = if q.y < 4. {
                        Some((q.x, 60., 20., if i % 2 == 0 { 4. } else { 2. }))
                    } else if q.x < 12. {
                        Some((q.y, 26., 8., 2.))
                    } else {
                        None
                    };
                    let Some((u, outer, cut, h)) = side else {
                        continue;
                    };
                    let mut d = (u - outer).abs();
                    if i % 4 >= 2 {
                        d = d.min((u - cut).abs());
                    }
                    let expected = if i < 4 {
                        if (h - d).abs() < 0.001 {
                            continue;
                        }
                        if d < h {
                            1.
                        } else {
                            0.
                        }
                    } else {
                        (h - d + 0.5).clamp(0., 1.)
                    };
                    let j = (y * 640 + x) * 4;
                    let actual = &pixels[j..j + 4];
                    let tolerance = if i >= 4 && (h - d).abs() <= 1. {
                        0.05
                    } else {
                        1. / 255.
                    };
                    if actual[3] != 255
                        || actual[..3]
                            .iter()
                            .any(|&v| (expected - f32::from(v) / 255.).abs() > tolerance)
                    {
                        if wrong[i] == 0 {
                            println!("stroke {i} {x},{y} {q:?} expected {expected} got {actual:?}");
                        }
                        wrong[i] += 1;
                    }
                    checks += 1;
                }
            }
            println!("stroke {step} {checks} samples {wrong:?}");
            assert_eq!(wrong, [0; 8]);
        },
    );
}

fn paint_controls(world: &mut World, camera: Entity) {
    use bevy::sdf_ui::{
        Ramp, SdfComposition, SdfGradient, SdfGradients, SdfInspection, SdfShape, Stop,
    };
    for row in 0..3 {
        for i in 0..5 {
            let center = Vec2::new(64. + 128. * i as f32, 380. + 110. * row as f32);
            let size = Vec2::new(64., 80.);
            let mut group = world.spawn((
                UiTargetCamera(camera),
                gate::node(size, center),
                UiTransform {
                    translation: Val2::px(0.5, 0.5),
                    scale: Vec2::new(2., 1.),
                    ..default()
                },
                SdfComposition::default(),
                SdfGradients {
                    fill: Some(
                        SdfGradient::new(
                            Ramp::Distance(-10., 0.),
                            vec![
                                Stop::auto(SdfFill::solid(LinearRgba::BLACK).unwrap()),
                                Stop::auto(SdfFill::default()),
                            ],
                        )
                        .unwrap(),
                    ),
                    stroke: None,
                },
            ));
            if row == 1 {
                group.insert(SdfInspection::Distance);
            }
            if i > 0 {
                let w = if i < 3 { 0_f32 } else { 4. };
                group.insert(SdfStroke {
                    paint: SdfFill::default(),
                    width: if i % 2 == 1 {
                        StrokeWidth::Scaled(w.try_into().unwrap())
                    } else {
                        StrokeWidth::Fixed(w.try_into().unwrap())
                    },
                    ..default()
                });
            }
            if row == 2 {
                group.remove::<SdfGradients>();
                group.insert((
                    SdfFill::NONE,
                    SdfStroke {
                        paint: SdfFill::default(),
                        width: StrokeWidth::Scaled(0.25_f32.try_into().unwrap()),
                        ..default()
                    },
                ));
            }
            let group = group.id();
            for x in [-12., 12.] {
                world.spawn((
                    ChildOf(group),
                    gate::node(size, size / 2. + Vec2::X * x),
                    SdfShape(Shape::rectangle(36., 52.).unwrap()),
                ));
            }
        }
    }
}

fn compare_paint(pixels: &[u8]) {
    for x in 44..84 {
        for y in [574, 626] {
            let j = (y * 640 + x) * 4;
            assert!(
                pixels[j..j + 3].iter().all(|&v| v.abs_diff(64) <= 1) && pixels[j + 3] == 255,
                "Thin centered stroke at {x},{y} = {:?}, expected 25%",
                &pixels[j..j + 4]
            );
        }
    }
    for y in [380, 490] {
        let color = |i: usize, dy: usize| {
            let at = ((y - dy) * 640 + 64 + i * 128) * 4;
            &pixels[at..at + 4]
        };
        println!(
            "paint {y} {:?}",
            (0..5).map(|i| color(i, 22)).collect::<Vec<_>>()
        );
        assert_ne!(color(0, 22), color(0, 18), "Flat distance ramp");
        for i in 1..5 {
            for dy in 0..=if i < 3 { 30 } else { 22 } {
                assert!(
                    color(i, dy)
                        .iter()
                        .zip(color(0, dy))
                        .all(|(&a, &b)| a.abs_diff(b) <= 1),
                    "Stroke changed paint, y={y} column={i} offset={dy}"
                );
            }
        }
    }
}

fn mixed(mode: &str) {
    use bevy::sdf_ui::{Lens, SdfComposition, SdfEffects, SdfShape};
    gate::run::<1>(
        mode,
        "mixed",
        [192, 64],
        Color::BLACK,
        |world, camera| {
            world.spawn((
                UiTargetCamera(camera),
                gate::node(Vec2::splat(32.), Vec2::new(160., 32.)),
                UiTransform::from_xy(px(0.5), px(0.5)),
                SdfShape(Shape::rounded_box(20., 14., [2.; 4]).unwrap()),
                SdfFill::NONE,
                SdfStroke {
                    paint: SdfFill::default(),
                    width: StrokeWidth::Scaled(4_f32.try_into().unwrap()),
                    ..default()
                },
                SdfEffects {
                    lens: Some(
                        Lens::new(
                            [10., 0.],
                            6.,
                            1_f32.try_into().unwrap(),
                            2_f32.try_into().unwrap(),
                        )
                        .unwrap(),
                    ),
                    ..default()
                },
            ));
            for (i, x) in [32., 96.].into_iter().enumerate() {
                let group = world
                    .spawn((
                        UiTargetCamera(camera),
                        gate::node(Vec2::splat(32.), Vec2::new(x, 32.)),
                        UiTransform {
                            scale: Vec2::new(if i == 0 { 2. } else { 1. }, 1.),
                            translation: Val2::px(0.5, 0.5),
                            ..default()
                        },
                        SdfComposition::default(),
                        SdfFill::NONE,
                        SdfStroke {
                            paint: SdfFill::default(),
                            width: StrokeWidth::Scaled(4_f32.try_into().unwrap()),
                            ..default()
                        },
                    ))
                    .id();
                for offset in [-2., 2.] {
                    let shape = if i == 0 {
                        Shape::rectangle(16., 16.)
                    } else {
                        Shape::ellipse(8., 6.)
                    };
                    world.spawn((
                        ChildOf(group),
                        gate::node(Vec2::splat(2.), Vec2::new(16. + offset, 16.)),
                        SdfShape(shape.unwrap()),
                    ));
                }
            }
        },
        |_, _| {},
        |frame, _| {
            let at = |x: usize| frame.data.as_ref().unwrap()[4 * (32 * 192 + x)];
            assert!(
                at(170).abs_diff(204) <= 1,
                "Lens center should have 4/5 coverage, got {}",
                at(170)
            );
            for x in [32, 57, 96, 109] {
                assert!(at(x) <= 1, "Unexpected stroke at {x}");
            }
            for x in [49, 52, 55, 106] {
                assert!(at(x) >= 254, "Missing stroke at {x}");
            }
        },
    );
}
