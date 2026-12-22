//! All 40 by 40 ordered pairs of hard and softened Boolean operations.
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
#[path = "support/ready.rs"]
mod ready;
mod support;
const SIDE: u32 = 20;
const COUNT: u32 = 40;
const COLS: u32 = 8;
#[derive(Resource)]
struct Scene {
    image: Handle<Image>,
    outer: u32,
    frame: u32,
    wrong: u32,
}
#[derive(Component)]
struct Outer;

fn join(i: u32) -> Join {
    use Profile::*;
    let profiles = [
        Quadratic,
        Cubic,
        Quartic,
        Exponential,
        Root,
        Sigmoid,
        Circular,
        CircularApproximation,
        Geometric,
    ];
    Join {
        operation: [
            Boolean::Union,
            Boolean::Intersection,
            Boolean::Subtract,
            Boolean::Xor,
        ][(i % 4) as usize],
        profile: profiles[(i / 4).saturating_sub(1) as usize],
        strength: if i < 4 { 0_f32 } else { 0.87 }.try_into().unwrap(),
    }
}
fn rect(x: u32, y: u32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        width: px(SIDE),
        height: px(SIDE),
        ..default()
    }
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(
        COLS * SIDE,
        COUNT / COLS * SIDE,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((SdfUiCamera, RenderTarget::Image(image.clone().into())))
        .id();
    let disk = |parent, x, y, r, color| {
        (
            ChildOf(parent),
            rect(0, 0),
            UiTransform::from_xy(px(x), px(y)),
            SdfShape(Shape::circle(r).unwrap()),
            SdfFill::solid(color).unwrap(),
        )
    };
    for i in 0..COUNT {
        let tile = commands
            .spawn((
                UiTargetCamera(camera),
                Node {
                    overflow: Overflow::clip(),
                    ..rect(i % COLS * SIDE, i / COLS * SIDE)
                },
            ))
            .id();
        let outer = commands
            .spawn((
                Outer,
                ChildOf(tile),
                rect(0, 0),
                SdfComposition(join(0)),
                SdfAntialias(0_f32.try_into().unwrap()),
            ))
            .id();
        commands.spawn(disk(outer, 1., 2., 5.19, LinearRgba::new(0., 1., 0., 1.)));
        let inner = commands
            .spawn((ChildOf(outer), rect(0, 0), SdfComposition(join(i))))
            .id();
        commands.spawn(disk(inner, -3., 0., 6.37, LinearRgba::new(1., 0., 0., 1.)));
        commands.spawn(disk(inner, 3., 0., 6.71, LinearRgba::new(0., 0., 1., 1.)));
    }
    commands.insert_resource(Scene {
        image,
        outer: 0,
        frame: 0,
        wrong: 0,
    });
}
fn update(mut commands: Commands, mut scene: ResMut<Scene>, ready: Res<ready::Ready>) {
    if scene.frame >= 2 && !ready.get() {
        return;
    }
    scene.frame += 1;
    if scene.frame == 3 {
        commands
            .spawn(Screenshot::image(scene.image.clone()))
            .observe(check);
    }
}
#[path = "support/archive.rs"]
mod archive;
fn check(
    event: On<ScreenshotCaptured>,
    mut scene: ResMut<Scene>,
    mut commands: Commands,
    mut groups: Query<&mut SdfComposition, With<Outer>>,
) {
    archive::save(&event.image, &format!("nested-{:02}", scene.outer));
    let outer = join(scene.outer);
    for i in 0..COUNT {
        let inner = join(i);
        for y in 0..SIDE {
            for x in 0..SIDE {
                let p = Vec2::new(x as f32, y as f32) - 9.5;
                let a = inner.evaluate(
                    p.distance(Vec2::new(-3., 0.)) - 6.37,
                    p.distance(Vec2::new(3., 0.)) - 6.71,
                );
                let b = outer.evaluate(p.distance(Vec2::new(1., 2.)) - 5.19, a.distance);
                let want = if b.distance <= 0. {
                    Vec3::Y.lerp(Vec3::X.lerp(Vec3::Z, a.second), b.second)
                } else {
                    Vec3::ZERO
                };
                let c = event
                    .image
                    .get_color_at(i % COLS * SIDE + x, i / COLS * SIDE + y)
                    .unwrap()
                    .to_linear();
                let got = Vec3::new(c.red, c.green, c.blue);
                if !got.abs_diff_eq(want, 0.012) {
                    if scene.wrong < 8 {
                        println!(
                            "outer {} inner {i} {p} got {got} expected {want} d={}",
                            scene.outer, b.distance
                        );
                    }
                    scene.wrong += 1;
                }
            }
        }
    }
    scene.outer += 1;
    scene.frame = 0;
    if scene.outer == COUNT {
        println!(
            "1600 nested expressions, 640000 samples, {} mismatches",
            scene.wrong
        );
        assert_eq!(scene.wrong, 0);
        commands.write_message(AppExit::Success);
    } else {
        for mut group in &mut groups {
            group.0 = join(scene.outer);
        }
    }
}
fn main() -> AppExit {
    let mut app = support::app();
    ready::install(&mut app);
    app.add_systems(Startup, setup).add_systems(Update, update);
    support::run(app)
}
