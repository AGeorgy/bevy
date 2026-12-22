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
#[path = "support/ready.rs"]
mod ready;
mod support;
fn main() -> AppExit {
    let mut app = support::app();
    ready::install(&mut app);
    app.add_systems(Startup, setup).add_systems(Update, capture);
    support::run(app)
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(400, 300, TextureFormat::Rgba8UnormSrgb, None);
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
        Boolean::Union,
        Boolean::Union,
        Boolean::Subtract,
        Boolean::Union,
    ]
    .into_iter()
    .enumerate()
    {
        let tile = commands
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
            ))
            .id();
        let group = commands
            .spawn((
                ChildOf(tile),
                Node {
                    width: px(100),
                    height: px(100),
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
        let delta = [15, 0, 0, 25, 0, 0, 0, 15, 15, 15, 0, 0][i];
        let count = if i == 4 || i == 5 { 1 } else { 2 };
        if i == 0 || i == 7 {
            commands
                .entity(group)
                .insert(bevy::sdf_ui::ApproximateInterior);
        }
        if i == 11 {
            commands
                .entity(group)
                .insert(bevy::sdf_ui::SdfInspection::Probe);
        }
        for j in 0..count {
            let shape = if i == 10 {
                // Both the center and corners of a 32px query square are
                // inside the base, yet the 2px-wide hole lies inside it too.
                if j == 0 {
                    Shape::ellipse(1., 2.)
                } else {
                    Shape::circle(32.)
                }
            } else if i >= 8 {
                Shape::ellipse(25., 30.)
            } else if i == 5 {
                Shape::rectangle(50., 50.)
            } else {
                Shape::circle(if i == 6 && j == 0 { 10. } else { 25. })
            };
            let mut child = commands.spawn((
                ChildOf(group),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(if i == 10 && j == 0 {
                        34
                    } else {
                        25 + (2 * j - 1) * delta
                    }),
                    top: px(25),
                    width: px(50),
                    height: px(50),
                    ..default()
                },
                SdfShape(shape.unwrap()),
            ));
            if i == 11 {
                child.insert(bevy::sdf_ui::SdfModifiers(vec![
                    bevy::sdf::modifiers::Modifier::grid([80.; 2], [0.; 2]).unwrap(),
                ]));
            }
            if i == 9 {
                child.insert(bevy::sdf_ui::SdfModifiers(vec![
                    bevy::sdf::modifiers::Modifier::wave(1., 60., 0.).unwrap(),
                ]));
            }
        }
    }
    commands.insert_resource(Scene { image, frame: 0 });
}
fn capture(mut commands: Commands, mut scene: ResMut<Scene>, ready: Res<ready::Ready>) {
    if scene.frame >= 2 && !ready.get() {
        return;
    }
    scene.frame += 1;
    if scene.frame == 12 {
        commands
            .spawn(Screenshot::image(scene.image.clone()))
            .observe(check);
    }
    assert!(scene.frame < 300);
}
fn check(event: On<ScreenshotCaptured>, mut commands: Commands) {
    let mut wrong = 0;
    for i in 0u32..10 {
        let pixel = |x: u32, y: u32| {
            event
                .image
                .get_color_at((i % 4) * 100 + x, (i / 4) * 100 + y)
                .unwrap()
                .to_linear()
                .green
        };
        let center = pixel(50, 50);
        let edge = pixel(if i == 0 || i >= 7 { 85 } else { 70 }, 50);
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
    let at = |x| event.image.get_color_at(x, 250).unwrap().to_linear();
    println!(
        "hole: {} {} {}",
        at(250).green,
        at(259).green,
        at(242).green
    );
    assert!(at(250).green > 0.99 && at(259).green < 0.01 && at(242).green < 0.01);
    let warning = at(350);
    assert!(warning.red > 0.99 && (warning.green - 0.7).abs() < 0.01 && warning.blue < 0.01);
    assert_eq!(wrong, 0);
    commands.write_message(AppExit::Success);
}
