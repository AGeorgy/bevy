//! Compare the CPU fields with a grid rendered through Bevy and Metal.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    sdf::Shape,
    sdf_ui::{SdfAntialias, SdfFill, SdfShape, SdfStroke, StrokeWidth},
    sdf_ui_render::SdfUiCamera,
};
use core::f32::consts::{PI, TAU};
#[derive(Resource)]
struct Scene {
    image: Handle<Image>,
    shapes: Vec<Shape>,
}
fn main() -> AppExit {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(Color::BLACK))
        .add_systems(Startup, setup)
        .add_systems(Update, capture)
        .run()
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(256, 320, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((SdfUiCamera, RenderTarget::Image(image.clone().into())))
        .id();
    let a = [-21., -8.];
    let b = [21., 8.];
    let shapes = vec![
        Shape::circle(23.),
        Shape::ellipse(22., 12.),
        Shape::rounded_box(45., 36., [24., 6., 12., 0.]),
        Shape::capsule(a, b, 6.),
        Shape::segment(a, b, 0.),
        Shape::dashed(a, b, 7., 5., 2., 0.),
        Shape::triangle([a, b, [-5., 25.]]),
        Shape::polygon(&[[-20., -20.], [20., -20.], [0., 0.], [20., 20.], [-20., 20.]]),
        Shape::star(5, 25., 11.),
        Shape::ring(25., 6., 0., TAU),
        Shape::arc(20., 6., 0.5, PI),
        Shape::pie(26., 0.6, 4.),
        Shape::quadratic(a, [3., -34.], b, 0.),
        Shape::segment([0.; 2], [0.; 2], 0.),
        Shape::ring(24., 10., 1., 4.),
        Shape::quadratic(a, b, a, 2.),
        Shape::triangle([[-10., -10.], [0., 0.], [10., 10.]]),
        Shape::segment([0.; 2], [0.; 2], 0.),
        Shape::quadratic([-10., -7.], [5., 20.], [10., -9.], 0.),
        Shape::dashed([-10., 0.], [10., 0.], 3., 4., 2., 0.),
    ]
    .into_iter()
    .collect::<Result<Vec<_>, _>>()
    .unwrap();
    for (i, s) in shapes.iter().enumerate() {
        let mut entity = commands.spawn((
            UiTargetCamera(camera),
            Node {
                position_type: PositionType::Absolute,
                left: px((i % 4) as f32 * 64.),
                top: px((i / 4) as f32 * 64.),
                width: px(64),
                height: px(64),
                ..default()
            },
            SdfShape(s.clone()),
            SdfAntialias(0_f32.try_into().unwrap()),
        ));
        if i >= 16 {
            entity.insert((
                UiTransform::from_scale(Vec2::new(2., 1.)),
                SdfStroke {
                    width: StrokeWidth::Fixed(4_f32.try_into().unwrap()),
                    paint: SdfFill::default(),
                    ..default()
                },
            ));
        }
    }
    commands.insert_resource(Scene { image, shapes });
}
fn capture(mut commands: Commands, scene: Res<Scene>, mut frame: Local<u32>) {
    *frame += 1;
    if *frame == 60 {
        commands
            .spawn(Screenshot::image(scene.image.clone()))
            .observe(check);
    }
    assert!(*frame < 300);
}
fn check(event: On<ScreenshotCaptured>, mut commands: Commands, scene: Res<Scene>) {
    let mut failures = 0;
    for (i, s) in scene.shapes.iter().enumerate() {
        let expected = match i {
            18 => Shape::quadratic([-20., -7.], [10., 20.], [20., -9.], 0.).unwrap(),
            19 => Shape::dashed([-20., 0.], [20., 0.], 6., 8., 4., 0.).unwrap(),
            _ => s.clone(),
        };
        let mut wrong = 0;
        let mut checked = 0;
        for y in 0..64 {
            for x in 0..64 {
                let p = [x as f32 - 31.5, y as f32 - 31.5];
                let d = expected.distance(p).unwrap_or(f32::INFINITY)
                    - if i >= 16 {
                        2.
                    } else if s.is_open() {
                        1.
                    } else {
                        0.
                    };
                if d.abs() < 0.01 {
                    continue;
                }
                let color = event
                    .image
                    .get_color_at((i as u32 % 4) * 64 + x, (i as u32 / 4) * 64 + y)
                    .unwrap()
                    .to_linear();
                checked += 1;
                if (color.green - if d < 0. { 1. } else { 0. }).abs() > 0.02 {
                    if wrong == 0 {
                        println!("cell {i}: first mismatch {p:?}, distance {d} color {color:?}");
                    }
                    wrong += 1;
                }
            }
        }
        println!("cell {i}: {wrong} mismatches in {checked}");
        failures += wrong;
    }
    assert_eq!(failures, 0);
    commands.write_message(AppExit::Success);
}
