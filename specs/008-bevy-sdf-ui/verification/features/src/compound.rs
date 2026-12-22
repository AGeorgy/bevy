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
fn main() -> AppExit {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(Color::BLACK))
        .add_systems(Startup, setup)
        .add_systems(Update, capture)
        .run()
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
    if scene.frame == if scene.stage == 0 { 45 } else { 5 } {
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
