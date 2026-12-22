//! Test distinct UI cameras on one window. Each capture drives the next edit.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    reflect::TypePath,
    render::render_resource::AsBindGroup,
    render::render_resource::{TextureFormat, TextureUsages},
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
    sdf::Shape,
    sdf_ui::{SdfFill, SdfShape},
    sdf_ui_render::{SdfUiCamera, StockUiVisuals},
};
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct PanelMaterial {
    #[uniform(0)]
    color: Vec4,
}
impl UiMaterial for PanelMaterial {}

fn main() -> AppExit {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: (400, 300).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(UiMaterialPlugin::<PanelMaterial>::default())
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
    offscreen: Handle<Image>,
    stage: usize,
    frame: u32,
}
fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    materials: Res<Assets<PanelMaterial>>,
    mut visuals: ResMut<StockUiVisuals>,
) {
    visuals.register::<MaterialNode<PanelMaterial>>();
    let mut image = Image::new_target_texture(320, 240, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let offscreen = images.add(image);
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
            MaterialNode(materials.reserve_handle()),
            SdfShape(Shape::circle(60.).unwrap()),
            SdfFill::solid(LinearRgba::new(0., 1., 0., 1.)).unwrap(),
        ))
        .id();
    commands.insert_resource(Scene {
        sdf,
        stock,
        disk,
        panel,
        offscreen,
        stage: 0,
        frame: 0,
    });
}
fn capture(mut commands: Commands, mut scene: ResMut<Scene>) {
    scene.frame += 1;
    if scene.frame == 60 {
        let capture = if scene.stage == 9 {
            Screenshot::image(scene.offscreen.clone())
        } else {
            Screenshot::primary_window()
        };
        commands.spawn(capture).observe(check);
    }
    assert!(scene.frame < 300, "No capture received");
}
#[path = "support/archive.rs"]
mod archive;
fn check(
    event: On<ScreenshotCaptured>,
    mut commands: Commands,
    mut scene: ResMut<Scene>,
    mut cameras: Query<&mut Camera>,
    mut window: Single<&mut Window>,
) {
    archive::save(&event.image, &format!("overlay-{:02}", scene.stage));
    let image = &event.image;
    if (8..=10).contains(&scene.stage) {
        let camera = cameras.get(scene.sdf).unwrap();
        let size = if scene.stage == 10 {
            window.physical_size()
        } else {
            UVec2::new(320, 240)
        };
        assert_eq!(camera.physical_target_size(), Some(size));
        assert_eq!(
            camera.target_scaling_factor(),
            Some(if scene.stage == 10 {
                window.scale_factor()
            } else {
                1.
            })
        );
    }
    let scale = if scene.stage == 9 {
        assert_eq!((image.width(), image.height()), (320, 240));
        1.
    } else {
        window.scale_factor()
    };
    let mut colors = String::new();
    for (x, y) in [(15, 15), (80, 80), (120, 120), (280, 220)] {
        let c = image
            .get_color_at((x as f32 * scale) as u32, (y as f32 * scale) as u32)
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
        [
            "RGGB", "RRGB", "RRBB", "BGGB", "RGGB", "RRGB", "RRBB", "RGGB", "RRBB", "BGGB", "RGGB",
            "RRBB"
        ][scene.stage]
    );
    match scene.stage {
        0 => {
            cameras.get_mut(scene.stock).unwrap().order = 3;
        }
        1 => {
            commands
                .entity(scene.disk)
                .remove::<MaterialNode<PanelMaterial>>()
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
            cameras.get_mut(scene.sdf).unwrap().clear_color = ClearColorConfig::Default;
            commands
                .entity(scene.sdf)
                .insert(RenderTarget::Image(scene.offscreen.clone().into()));
        }
        // Verify that the disk left the window before reading the other target.
        8 => {}
        9 => {
            cameras.get_mut(scene.sdf).unwrap().clear_color = ClearColorConfig::None;
            commands.entity(scene.sdf).insert(RenderTarget::default());
        }
        10 => {
            commands.entity(scene.sdf).despawn();
        }
        _ => {
            commands.write_message(AppExit::Success);
        }
    }
    scene.stage += 1;
    scene.frame = 0;
}
