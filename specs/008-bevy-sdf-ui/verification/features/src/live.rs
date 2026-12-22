//! Shared cutter movement across a seam, reordering and removal.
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
    sdf_ui::*,
    sdf_ui_render::SdfUiCamera,
};
#[derive(Resource)]
struct Scene {
    image: Handle<Image>,
    frame: u32,
    stage: usize,
    panel: Entity,
    source: Entity,
    layer: Entity,
    front: Entity,
}
fn main() -> AppExit {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(Color::BLACK))
        .add_systems(Startup, setup)
        .add_systems(Update, capture)
        .run()
}
fn node(x: i32, y: i32, w: i32, h: i32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        width: px(w),
        height: px(h),
        ..default()
    }
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(300, 100, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((SdfUiCamera, RenderTarget::Image(image.clone().into())))
        .id();
    let red = SdfFill::solid(LinearRgba::new(1., 0., 0., 1.)).unwrap();
    let blue = SdfFill::solid(LinearRgba::new(0., 0., 1., 1.)).unwrap();
    let panel = commands
        .spawn((
            UiTargetCamera(camera),
            Node {
                overflow: Overflow::clip(),
                ..node(0, 0, 10, 10)
            },
        ))
        .id();
    let source = commands
        .spawn((
            ChildOf(panel),
            node(80, 30, 40, 40),
            SdfShape(Shape::circle(20.).unwrap()),
        ))
        .id();
    for x in [0, 100] {
        let group = commands
            .spawn((
                UiTargetCamera(camera),
                node(x, 0, 100, 100),
                SdfComposition(Join {
                    operation: Boolean::Subtract,
                    ..default()
                }),
            ))
            .id();
        let base = commands
            .spawn((
                node(0, 0, 100, 100),
                SdfShape(Shape::rectangle(100., 100.).unwrap()),
                if x == 0 { red } else { blue },
            ))
            .id();
        commands.queue(move |world: &mut World| {
            SdfUse::attach(world, group, source).unwrap();
            world.entity_mut(group).add_child(base);
        });
    }
    let layer = commands
        .spawn((UiTargetCamera(camera), node(200, 0, 100, 100)))
        .id();
    commands.spawn((
        ChildOf(layer),
        node(20, 20, 60, 60),
        SdfShape(Shape::circle(30.).unwrap()),
        red,
    ));
    let front = commands
        .spawn((
            ChildOf(layer),
            node(20, 20, 60, 60),
            SdfShape(Shape::circle(30.).unwrap()),
            blue,
        ))
        .id();
    commands.insert_resource(Scene {
        image,
        frame: 0,
        stage: 0,
        source,
        panel,
        layer,
        front,
    });
}
fn capture(mut commands: Commands, mut scene: ResMut<Scene>) {
    scene.frame += 1;
    if scene.frame == if scene.stage == 0 { 45 } else { 6 } {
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
    mut children: Query<&mut Children>,
) {
    let mut observed = String::new();
    for x in [40, 75, 90, 110, 125, 155, 250] {
        let c = event.image.get_color_at(x, 50).unwrap().to_linear();
        observed.push(if c.red > 0.95 && c.blue < 0.05 {
            'R'
        } else if c.blue > 0.95 && c.red < 0.05 {
            'B'
        } else if c.red + c.green + c.blue < 0.05 {
            '-'
        } else {
            '?'
        });
    }
    println!("stage {} {observed}", scene.stage);
    assert_eq!(
        observed,
        ["RR--BBB", "RRR--BR", "RR----R", "RRRBBBB"][scene.stage]
    );
    match scene.stage {
        0 => {
            commands
                .entity(scene.panel)
                .insert(UiTransform::from_xy(px(25), px(0)));
            commands
                .entity(scene.front)
                .insert(UiTransform::from_xy(px(40), px(0)));
        }
        1 => {
            commands
                .entity(scene.source)
                .insert(SdfShape(Shape::circle(38.).unwrap()));
            commands.entity(scene.front).insert(UiTransform::default());
            children.get_mut(scene.layer).unwrap().swap(0, 1);
        }
        2 => {
            commands.entity(scene.source).despawn();
            children.get_mut(scene.layer).unwrap().swap(0, 1);
        }
        _ => {
            commands.write_message(AppExit::Success);
        }
    }
    scene.stage += 1;
    scene.frame = 0;
}
