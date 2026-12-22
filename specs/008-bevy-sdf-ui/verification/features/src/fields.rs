//! Pixel anchors for fixed screen axes, repeated cells and undefined directions.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    sdf::{
        modifiers::{CopyTransform, Modifier, Repetition},
        Shape,
    },
    sdf_ui::*,
    sdf_ui_render::SdfUiCamera,
};
mod support;
use bevy::sdf::{CornerProfile, PolygonRadius};
#[allow(
    dead_code,
    reason = "Readback uses only the reset settings of the interactive editor."
)]
#[path = "../../../../../examples/shared/sdf_ui/catalogue.rs"]
mod catalogue;
fn probes() -> impl Iterator<Item = (u32, Shape, SdfInspection)> {
    use SdfInspection::*;
    [
        1, 20, 22, 6, 25, 4, 31, 14, 15, 11, 12, 5, 34, 27, 35, 8, 30, 2, 37, 4, 1, 34, 35, 6, 2,
        7, 5, 0, 22,
    ]
    .into_iter()
    .enumerate()
    .map(|(i, id)| {
        assert!(id <= catalogue::COUNT);
        let shape = if id == 0 {
            Shape::capsule([-7., 0.], [8., 0.], 4.).unwrap()
        } else {
            catalogue::example(id).unwrap()
        };
        (
            21 + i as u32,
            shape,
            if i < 19 { Direction } else { Maximum },
        )
    })
}
#[derive(Resource)]
struct Target(Handle<Image>);
fn main() -> AppExit {
    let mut app = support::app();
    app.add_systems(Startup, setup).add_systems(Update, capture);
    support::run(app)
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(256, 832, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((SdfUiCamera, RenderTarget::Image(image.clone().into())))
        .id();
    for i in 0..12 {
        let shape = match i {
            0 | 1 => Shape::rectangle(20., 20.),
            2 | 3 => Shape::circle(1.),
            4 => Shape::quadratic([-1., 0.], [0., 2.], [1., 0.], 0.),
            5 => Shape::ellipse(10., 5.),
            6 => Shape::segment([-10., -10.], [10., 10.], 0.),
            8 => Shape::circle(2.),
            9 => Shape::circle(3.),
            10 => Shape::circle(5.),
            11 => Shape::rectangle(16., 12.),
            _ => Shape::circle(10.),
        }
        .unwrap();
        let tile = commands
            .spawn((
                UiTargetCamera(camera),
                Node {
                    position_type: PositionType::Absolute,
                    left: px((i % 4) * 64),
                    top: px((i / 4) * 64),
                    width: px(64),
                    height: px(64),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .id();
        let mode = match i {
            2 | 3 => SdfInspection::Distance,
            4 => SdfInspection::Direction,
            7 => SdfInspection::Magnitude,
            8 | 9 => SdfInspection::Probe,
            10 => SdfInspection::Distance,
            11 => SdfInspection::Bounds,
            _ => SdfInspection::Maximum,
        };
        let mut item = commands.spawn((
            ChildOf(tile),
            Node {
                width: px(64),
                height: px(64),
                ..default()
            },
            UiTransform {
                translation: Val2::px(0.5, 0.5),
                rotation: if i == 1 {
                    Rot2::degrees(45.)
                } else {
                    Rot2::IDENTITY
                },
                ..default()
            },
            SdfShape(shape),
            mode,
        ));
        if i == 0 {
            item.insert(SdfProbe::new(Vec2::new(-20., -20.)).unwrap());
        }
        if i == 8 || i == 9 {
            item.insert((
                SdfProbe::new(Vec2::new(0., 8.)).unwrap(),
                SdfModifiers(vec![if i == 8 {
                    Modifier::wave(4., 12., core::f32::consts::FRAC_PI_2).unwrap()
                } else {
                    Modifier::grid([12., 12.], [0.; 2]).unwrap()
                }]),
            ));
        }
        if i == 10 {
            item.insert(SdfCopies(
                Repetition::grid([15., 15.], [-1, 1], [-1, 1], true, [true, false]).unwrap(),
            ));
        }
        if i == 2 || i == 3 {
            let sign = if i == 2 { 1. } else { -1. };
            item.insert(SdfCopies(Repetition::new(
                [1., 1., 14.]
                    .into_iter()
                    .enumerate()
                    .map(|(index, r)| {
                        CopyTransform::new([sign * 10. * index as f32, 0.], 0., r, false).unwrap()
                    })
                    .collect(),
            )));
        }
    }
    use bevy::sdf::composition::{Join, Profile::*};
    for (i, profile) in [
        Quadratic,
        Cubic,
        Quartic,
        Exponential,
        Root,
        Sigmoid,
        Circular,
        CircularApproximation,
        Geometric,
    ]
    .into_iter()
    .enumerate()
    {
        let group = commands
            .spawn((
                UiTargetCamera(camera),
                Node {
                    position_type: PositionType::Absolute,
                    left: px((i % 4) as f32 * 64.),
                    top: px(192. + (i / 4) as f32 * 64.),
                    width: px(64),
                    height: px(64),
                    overflow: Overflow::clip(),
                    ..default()
                },
                UiTransform::from_xy(px(0.5), px(0.5)),
                SdfComposition(Join {
                    profile,
                    strength: 1_f32.try_into().unwrap(),
                    ..default()
                }),
                SdfInspection::Magnitude,
            ))
            .id();
        for (x, y) in [(-1., 0.), (0., -1.)] {
            commands.spawn((
                ChildOf(group),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(x),
                    top: px(y),
                    width: px(64),
                    height: px(64),
                    ..default()
                },
                SdfShape(Shape::circle(1.).unwrap()),
            ));
        }
    }
    for (i, shape, mode) in probes() {
        let parent = commands
            .spawn((
                UiTargetCamera(camera),
                Node {
                    position_type: PositionType::Absolute,
                    left: px((i % 4) * 64),
                    top: px((i / 4) * 64),
                    width: px(64),
                    height: px(64),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .id();
        commands.spawn((
            ChildOf(parent),
            Node {
                width: px(64),
                height: px(64),
                ..default()
            },
            UiTransform::from_xy(px(0.5), px(0.5)),
            SdfShape(shape),
            mode,
        ));
    }
    for i in [50, 51] {
        let parent = commands
            .spawn((
                UiTargetCamera(camera),
                Node {
                    position_type: PositionType::Absolute,
                    left: px((i % 4) * 64),
                    top: px((i / 4) * 64),
                    width: px(64),
                    height: px(64),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .id();
        commands.spawn((
            ChildOf(parent),
            Node {
                width: px(64),
                height: px(64),
                ..default()
            },
            UiTransform::from_xy(px(0.5), px(0.5)),
            SdfShape(Shape::circle(10.).unwrap()),
            SdfInspection::Direction,
            SdfModifiers(if i == 50 {
                vec![Modifier::offset(1.).unwrap(), Modifier::shell(1.).unwrap()]
            } else {
                vec![Modifier::wave(4., core::f32::consts::TAU * 4., 0.).unwrap()]
            }),
        ));
    }
    commands.insert_resource(Target(image));
}
fn capture(mut commands: Commands, target: Res<Target>, mut frame: Local<u32>) {
    *frame += 1;
    if *frame == 12 {
        commands
            .spawn(Screenshot::image(target.0.clone()))
            .observe(check);
    }
}
#[path = "support/archive.rs"]
mod archive;
fn check(event: On<ScreenshotCaptured>, mut commands: Commands) {
    archive::save(&event.image, "fields");
    let at = |i: u32, x: u32, y: u32| {
        let c = event
            .image
            .get_color_at((i % 4) * 64 + x, (i / 4) * 64 + y)
            .unwrap()
            .to_linear();
        Vec3::new(c.red, c.green, c.blue)
    };
    for (i, x, y, d) in [
        (0, 45, 46, 4.),
        (1, 40, 40, 8. - 10. * core::f32::consts::FRAC_1_SQRT_2),
        (2, 36, 32, 2.),
        (3, 28, 32, 2.),
        (5, 32, 32, -20_f32.sqrt()),
        (6, 35, 32, 1.5),
    ] {
        let actual = at(i, x, y);
        assert!(
            actual.abs_diff_eq(Vec3::splat(0.5 + d / 32.), 0.006),
            "cell {i}: got {actual:?}, expected distance {d}"
        );
    }
    assert!(at(0, 17, 17).abs_diff_eq(Vec3::ONE, 0.01));
    assert!(at(4, 32, 32).abs_diff_eq(Vec3::new(1., 0., 1.), 0.01));
    assert!(at(7, 42, 32).x > 0.98);
    assert!(at(8, 32, 38).abs_diff_eq(Vec3::new(0.25, 1., 0.65), 0.01));
    assert!(at(9, 32, 40).abs_diff_eq(Vec3::new(1., 0.7, 0.), 0.01));
    assert!(at(10, 32, 32).abs_diff_eq(Vec3::splat(0.5 + 10. / 32.), 0.006));
    assert!(at(11, 40, 32).abs_diff_eq(Vec3::new(0.1, 1., 0.6), 0.01));
    for i in 12..21 {
        // Perpendicular unit normals at equal distances. Geometric rounding
        // uses the L2-normalized corner vector, the other eight use halves.
        let expected = if i == 20 {
            1.
        } else {
            core::f32::consts::FRAC_1_SQRT_2
        };
        assert!(
            at(i, 32, 32).abs_diff_eq(Vec3::splat(expected), 0.006),
            "profile {}: {:?}",
            i - 12,
            at(i, 32, 32)
        );
    }
    for (i, shape, mode) in probes() {
        let mut checked = 0;
        for (x, y) in [
            (7, 13),
            (15, 21),
            (23, 3),
            (4, 19),
            (28, 27),
            (10, 26),
            (21, 15),
        ] {
            let p = Vec2::new(x as f32, y as f32);
            let expected = if mode == SdfInspection::Direction {
                let slope = |v: Vec2| {
                    (shape.distance((p + v * 0.02).into()).unwrap()
                        - shape.distance((p - v * 0.02).into()).unwrap())
                        / 0.04
                };
                let n = Vec2::new(slope(Vec2::X), slope(Vec2::Y));
                if (n.length() - 1.).abs() > 0.002 {
                    continue;
                }
                (n * 0.5 + 0.5).extend(0.5)
            } else {
                let d = shape
                    .maximum_distance(p, bevy::math::Affine2::IDENTITY)
                    .unwrap();
                Vec3::splat((0.5 + d / 32.).clamp(0., 1.))
            };
            let pixel = at(i, 32 + x, 32 + y);
            assert!(
                pixel.abs_diff_eq(expected, 0.008),
                "case {i} {p}: {pixel:?} vs {expected:?}"
            );
            checked += 1;
        }
        assert!(checked >= 3, "case {i}");
    }
    // The inside of the shell reverses the normal. At the wave's origin
    // the local Y axis pulls back to (-1, 1) before normalization.
    assert!(at(50, 41, 32).abs_diff_eq(Vec3::new(0., 0.5, 0.5), 0.006));
    assert!(at(50, 45, 32).abs_diff_eq(Vec3::new(1., 0.5, 0.5), 0.006));
    let d = 0.5 * core::f32::consts::FRAC_1_SQRT_2;
    assert!(at(51, 32, 40).abs_diff_eq(Vec3::new(0.5 - d, 0.5 + d, 0.5), 0.006));
    println!("All field probes and nine smooth derivative anchors passed");
    commands.write_message(AppExit::Success);
}
