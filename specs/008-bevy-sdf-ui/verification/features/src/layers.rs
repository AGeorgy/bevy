//! Exercise ordered paint, opacity isolation, overrides and live hierarchy changes.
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
    base: Entity,
    ring: Entity,
    override_group: Entity,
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
    let mut image = Image::new_target_texture(400, 200, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((SdfUiCamera, RenderTarget::Image(image.clone().into())))
        .id();
    let half = SdfOpacity(0.5_f32.try_into().unwrap());
    let red = SdfFill::solid(LinearRgba::new(1., 0., 0., 1.)).unwrap();
    let blue = SdfFill::solid(LinearRgba::new(0., 0., 1., 1.)).unwrap();
    let mut groups = Vec::new();
    for i in 0..7 {
        let mut group = commands.spawn((
            UiTargetCamera(camera),
            node((i % 4) * 100, (i / 4) * 100, 100, 100),
        ));
        if i == 0 || i == 2 {
            group.insert(half);
        }
        if i >= 3 {
            group.insert(SdfComposition(Join {
                strength: if i >= 4 { 3_f32 } else { 0. }.try_into().unwrap(),
                ..default()
            }));
        }
        if i == 5 {
            group.insert(HardPaint);
        }
        if i == 6 {
            group.insert(SdfFill::default());
        }
        let mut id = group.id();
        groups.push(id);
        if i == 2 {
            id = commands
                .spawn((ChildOf(id), node(0, 0, 100, 100), half))
                .id();
        }
        for fill in [red, if i == 4 { SdfFill::NONE } else { blue }] {
            let mut disk = commands.spawn((
                ChildOf(id),
                node(20, 20, 60, 60),
                SdfShape(Shape::circle(30.).unwrap()),
                fill,
            ));
            if i == 1 {
                disk.insert(half);
            }
        }
    }
    let panel = commands
        .spawn((
            UiTargetCamera(camera),
            Node {
                overflow: Overflow::clip(),
                ..node(300, 100, 55, 100)
            },
        ))
        .id();
    let cut = commands
        .spawn((
            ChildOf(panel),
            node(0, 0, 100, 100),
            SdfComposition(Join {
                operation: Boolean::Subtract,
                ..default()
            }),
        ))
        .id();
    let ring = commands
        .spawn((
            ChildOf(cut),
            node(25, 25, 50, 50),
            SdfShape(Shape::ring(22., 9., 0., core::f32::consts::TAU).unwrap()),
            blue,
        ))
        .id();
    let base = commands
        .spawn((
            ChildOf(cut),
            node(0, 0, 100, 100),
            SdfComposition::default(),
        ))
        .id();
    for x in [0, 50] {
        commands.spawn((
            ChildOf(base),
            node(x, 0, 50, 100),
            SdfShape(Shape::rectangle(50., 100.).unwrap()),
            red,
        ));
    }
    commands.insert_resource(Scene {
        image,
        frame: 0,
        stage: 0,
        base,
        ring,
        override_group: groups[6],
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
fn check(event: On<ScreenshotCaptured>, mut commands: Commands, mut scene: ResMut<Scene>) {
    let test = |x, y, want: Vec3| {
        let c = event.image.get_color_at(x, y).unwrap().to_linear();
        let actual = Vec3::new(c.red, c.green, c.blue);
        assert!(
            actual.abs_diff_eq(want, 0.012),
            "stage {} {x},{y}: {actual} expected {want}",
            scene.stage
        );
    };
    test(50, 50, Vec3::Z * 0.5);
    test(150, 50, Vec3::new(0.25, 0., 0.5));
    test(250, 50, Vec3::Z * 0.25);
    test(350, 50, Vec3::X);
    test(50, 150, Vec3::X * 0.5);
    test(150, 150, Vec3::X);
    test(
        250,
        150,
        if scene.stage == 0 {
            Vec3::ONE
        } else {
            Vec3::new(0.5, 0., 0.5)
        },
    );
    test(390, 150, Vec3::ZERO);
    let (center, band) = match scene.stage {
        0 => (Vec3::X, Vec3::ZERO),
        1 => (Vec3::ZERO, Vec3::Z),
        _ => (Vec3::ZERO, Vec3::ZERO),
    };
    test(350, 150, center);
    test(333, 150, band);
    test(367, 150, Vec3::ZERO);
    println!("layer stage {} passed", scene.stage);
    match scene.stage {
        0 => {
            commands.entity(scene.override_group).remove::<SdfFill>();
            commands.entity(scene.base).despawn();
        }
        1 => {
            commands.entity(scene.ring).despawn();
        }
        _ => {
            commands.write_message(AppExit::Success);
        }
    }
    scene.stage += 1;
    scene.frame = 0;
}
