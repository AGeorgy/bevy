//! Hard contour checks with a three-unit inset into two overlapping disks.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    sdf::{
        composition::{Boolean, Join},
        Shape,
    },
    sdf_ui::{
        SdfAntialias, SdfComposition, SdfFill, SdfShape, SdfStroke, StrokeAlignment, StrokeWidth,
    },
    sdf_ui_render::SdfUiCamera,
};
#[derive(Resource)]
struct Scene {
    image: Handle<Image>,
    frame: u32,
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
    let mut image = Image::new_target_texture(400, 200, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((SdfUiCamera, RenderTarget::Image(image.clone().into())))
        .id();
    for (i, operation) in [
        Boolean::Union,
        Boolean::Subtract,
        Boolean::Xor,
        Boolean::Intersection,
        Boolean::Union,
        Boolean::Union,
        Boolean::Subtract,
        Boolean::Union,
    ]
    .into_iter()
    .enumerate()
    {
        let group = commands
            .spawn((
                UiTargetCamera(camera),
                Node {
                    position_type: PositionType::Absolute,
                    left: px((i % 4) as f32 * 100.),
                    top: px((i / 4) as f32 * 100.),
                    width: px(100),
                    height: px(100),
                    overflow: Overflow::clip(),
                    ..default()
                },
                UiTransform::from_xy(px(0.5), px(0.5)),
                SdfComposition(Join {
                    operation,
                    ..default()
                }),
                SdfFill::NONE,
                SdfStroke {
                    paint: SdfFill::default(),
                    width: if i == 0 {
                        StrokeWidth::Fixed(15_f32.try_into().unwrap())
                    } else {
                        StrokeWidth::Scaled(15_f32.try_into().unwrap())
                    },
                    alignment: StrokeAlignment::Inner,
                },
                SdfAntialias(0_f32.try_into().unwrap()),
            ))
            .id();
        let delta = [15, 0, 0, 25, 0, 0, 0, 15][i];
        let count = if i == 4 || i == 5 { 1 } else { 2 };
        if i == 0 || i == 7 {
            commands
                .entity(group)
                .insert(bevy::sdf_ui::ApproximateInterior);
        }
        for j in 0..count {
            let shape = if i == 5 {
                Shape::rectangle(50., 50.)
            } else {
                Shape::circle(if i == 6 && j == 0 { 10. } else { 25. })
            };
            commands.spawn((
                ChildOf(group),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(25 + (2 * j - 1) * delta),
                    top: px(25),
                    width: px(50),
                    height: px(50),
                    ..default()
                },
                SdfShape(shape.unwrap()),
            ));
        }
    }
    commands.insert_resource(Scene { image, frame: 0 });
}
fn capture(mut commands: Commands, mut scene: ResMut<Scene>) {
    scene.frame += 1;
    if scene.frame == 40 {
        commands
            .spawn(Screenshot::image(scene.image.clone()))
            .observe(check);
    }
    assert!(scene.frame < 300);
}
fn check(event: On<ScreenshotCaptured>, mut commands: Commands) {
    let mut wrong = 0;
    for i in 0u32..8 {
        let pixel = |x: u32, y: u32| {
            event
                .image
                .get_color_at((i % 4) * 100 + x, (i / 4) * 100 + y)
                .unwrap()
                .to_linear()
                .green
        };
        let center = pixel(50, 50);
        let edge = pixel(if i == 0 || i == 7 { 85 } else { 70 }, 50);
        println!("cell {i}: center {center}, edge {edge}");
        if (center - if i == 7 { 1. } else { 0. }).abs() > 0.01
            || (edge - if (1..=3).contains(&i) { 0. } else { 1. }).abs() > 0.01
        {
            wrong += 1;
        }
        if (1..=3).contains(&i) {
            for y in 0..100 {
                for x in 0..100 {
                    if pixel(x, y) > 0.01 {
                        wrong += 1;
                    }
                }
            }
        }
    }
    assert_eq!(wrong, 0);
    commands.write_message(AppExit::Success);
}
