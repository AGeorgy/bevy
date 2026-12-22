//! Test distinct UI cameras on one window. Each capture drives the next edit.
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
    sdf::Shape,
    sdf_ui::{SdfFill, SdfShape},
    sdf_ui_render::SdfUiCamera,
};
fn main() -> AppExit {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: (400, 300).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0., 0., 1.)))
        .add_systems(Startup, setup)
        .add_systems(Update, capture)
        .run()
}
#[derive(Resource)]
struct Scene {
    sdf: Entity,
    stock: Entity,
    disk: Entity,
    panel: Entity,
    stage: usize,
    frame: u32,
}
fn setup(mut commands: Commands) {
    commands.spawn(Camera3d::default());
    let overlay = |order| Camera {
        order,
        clear_color: ClearColorConfig::None,
        ..default()
    };
    let stock = commands
        .spawn((Camera2d, IsDefaultUiCamera, overlay(1)))
        .id();
    let sdf = commands.spawn((SdfUiCamera, overlay(2))).id();
    let panel = commands
        .spawn((
            UiTargetCamera(stock),
            Node {
                width: px(100),
                height: px(100),
                ..default()
            },
            BackgroundColor(Color::srgb(1., 0., 0.)),
        ))
        .id();
    let disk = commands
        .spawn((
            UiTargetCamera(sdf),
            Node {
                width: px(200),
                height: px(200),
                ..default()
            },
            SdfShape(Shape::circle(60.).unwrap()),
            SdfFill::solid(LinearRgba::new(0., 1., 0., 1.)).unwrap(),
        ))
        .id();
    commands.insert_resource(Scene {
        sdf,
        stock,
        disk,
        panel,
        stage: 0,
        frame: 0,
    });
}
fn capture(mut commands: Commands, mut scene: ResMut<Scene>) {
    scene.frame += 1;
    if scene.frame == 60 {
        commands.spawn(Screenshot::primary_window()).observe(check);
    }
    assert!(scene.frame < 300, "No capture received");
}
fn check(
    event: On<ScreenshotCaptured>,
    mut commands: Commands,
    mut scene: ResMut<Scene>,
    mut cameras: Query<&mut Camera>,
    mut window: Single<&mut Window>,
) {
    let image = &event.image;
    let mut colors = String::new();
    for (x, y) in [(15, 15), (80, 80), (120, 120), (280, 220)] {
        let c = image
            .get_color_at(
                (x as f32 * window.scale_factor()) as u32,
                (y as f32 * window.scale_factor()) as u32,
            )
            .unwrap()
            .to_linear();
        colors.push(if c.red > 0.8 && c.blue < 0.05 && c.green < 0.05 {
            'R'
        } else if c.green > 0.8 && c.red < 0.05 && c.blue < 0.05 {
            'G'
        } else if c.blue > 0.8 && c.red < 0.05 && c.green < 0.05 {
            'B'
        } else {
            println!("{c:?}");
            '?'
        });
    }
    println!("stage {} {colors}", scene.stage);
    assert_eq!(
        colors,
        ["RGGB", "RRGB", "RRBB", "BGGB", "RGGB", "RRGB", "RRBB", "RGGB", "RRBB"][scene.stage]
    );
    match scene.stage {
        0 => {
            cameras.get_mut(scene.stock).unwrap().order = 3;
        }
        1 => {
            commands
                .entity(scene.disk)
                .insert(UiTargetCamera(scene.stock));
        }
        2 => {
            commands
                .entity(scene.disk)
                .insert(UiTargetCamera(scene.sdf));
            commands
                .entity(scene.panel)
                .insert(UiTargetCamera(scene.sdf));
        }
        3 => {
            commands
                .entity(scene.panel)
                .insert(UiTargetCamera(scene.stock));
            cameras.get_mut(scene.stock).unwrap().order = 1;
        }
        4 => {
            let scale = window.scale_factor();
            cameras.get_mut(scene.sdf).unwrap().viewport = Some(bevy::camera::Viewport {
                physical_position: (Vec2::new(40., 0.) * scale).as_uvec2(),
                physical_size: (Vec2::new(300., 250.) * scale).as_uvec2(),
                ..default()
            });
        }
        5 => cameras.get_mut(scene.sdf).unwrap().is_active = false,
        6 => {
            window.resolution.set(480., 360.);
            let mut camera = cameras.get_mut(scene.sdf).unwrap();
            camera.viewport = None;
            camera.is_active = true;
        }
        7 => {
            assert_eq!(image.width(), window.physical_width());
            assert!((window.width() - 480.).abs() < 1.);
            commands.entity(scene.sdf).despawn();
        }
        _ => {
            commands.write_message(AppExit::Success);
        }
    }
    scene.stage += 1;
    scene.frame = 0;
}
