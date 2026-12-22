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
#[derive(Resource)]
struct Target(Handle<Image>);
fn main() -> AppExit {
    let mut app = support::app();
    app.add_systems(Startup, setup).add_systems(Update, capture);
    support::run(app)
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(256, 192, TextureFormat::Rgba8UnormSrgb, None);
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
fn check(event: On<ScreenshotCaptured>, mut commands: Commands) {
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
    assert!(at(4, 32, 32).abs_diff_eq(Vec3::new(1., 0., 1.), 0.01));
    assert!(at(7, 42, 32).x > 0.98);
    assert!(at(8, 32, 38).abs_diff_eq(Vec3::new(0.25, 1., 0.65), 0.01));
    assert!(at(9, 32, 40).abs_diff_eq(Vec3::new(1., 0.7, 0.), 0.01));
    assert!(at(10, 32, 32).abs_diff_eq(Vec3::splat(0.5 + 10. / 32.), 0.006));
    assert!(at(11, 40, 32).abs_diff_eq(Vec3::new(0.1, 1., 0.6), 0.01));
    println!("All twelve field probes passed");
    commands.write_message(AppExit::Success);
}
