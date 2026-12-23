//! Replay live edits on one target. Compare the archived frames with O07.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
        Render, RenderApp, RenderSystems,
    },
    sdf::Shape,
    sdf_ui::*,
    sdf_ui_render::{diagnostics::Experiment, SdfUiCamera},
};
#[path = "support/archive.rs"]
mod archive;
#[path = "support/ready.rs"]
mod ready;
mod support;

#[derive(Resource)]
struct Scene {
    image: Handle<Image>,
    disk: Entity,
    panel: Entity,
    operand: Entity,
    step: usize,
    wait: u8,
}

fn main() -> AppExit {
    let mut app = support::app();
    let mode = std::env::args().nth(1).unwrap();
    assert!(matches!(
        mode.as_str(),
        "o07-empty" | "o08-dirty" | "o09-layer" | "o09-tiles" | "o10-membership"
    ));
    app.sub_app_mut(RenderApp)
        .insert_resource(Experiment::select(&mode).unwrap())
        .add_systems(Render, observe.after(RenderSystems::Render));
    ready::install(&mut app);
    app.add_systems(Startup, setup).add_systems(Update, capture);
    support::run(app)
}
fn observe(e: Res<Experiment>) {
    if let Some(t) = e.tiles() {
        assert_eq!(e.requested(), e.actual());
        if let Some(stats) = t.reuse {
            println!("cache {stats:?}");
        }
        if let Some((changed, dirty)) = t.changes {
            println!(
                "changed {changed} dirty {dirty}/{} edits {:?} kinds {:?}",
                t.cells, t.membership_edits, t.change_kinds
            );
        }
    }
}
fn node(x: i32, y: i32, w: i32, h: i32) -> Node {
    Node {
        left: px(x),
        top: px(y),
        width: px(w),
        height: px(h),
        position_type: PositionType::Absolute,
        ..default()
    }
}
fn panel(x: i32, w: i32) -> Node {
    Node {
        overflow: Overflow::clip(),
        ..node(x, 0, w, 64)
    }
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(193, 129, TextureFormat::Rgba8Unorm, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((
            SdfUiCamera,
            RenderTarget::Image(image.clone().into()),
            Msaa::Off,
        ))
        .id();
    let parent = commands.spawn((UiTargetCamera(camera), panel(0, 90))).id();
    let right = commands.spawn((UiTargetCamera(camera), panel(96, 90))).id();
    let disk = commands
        .spawn((
            ChildOf(parent),
            node(15, 25, 2, 2),
            SdfShape(Shape::circle(12.).unwrap()),
            SdfFill::solid(LinearRgba::WHITE).unwrap(),
        ))
        .id();
    let group = commands
        .spawn((
            UiTargetCamera(camera),
            node(46, 90, 2, 2),
            SdfComposition::default(),
            SdfFill::solid(LinearRgba::WHITE).unwrap(),
        ))
        .id();
    commands.spawn((
        ChildOf(group),
        node(0, 0, 2, 2),
        SdfShape(Shape::circle(13.).unwrap()),
    ));
    let operand = commands
        .spawn((
            ChildOf(group),
            node(16, 0, 2, 2),
            SdfShape(Shape::circle(11.).unwrap()),
        ))
        .id();
    commands.insert_resource(Scene {
        image,
        disk,
        panel: right,
        operand,
        step: 0,
        wait: 2,
    });
}
fn capture(mut commands: Commands, ready: Res<ready::Ready>, mut scene: ResMut<Scene>) {
    if !ready.get() || scene.wait == 0 {
        return;
    }
    scene.wait -= 1;
    if scene.wait == 0 {
        commands
            .spawn(Screenshot::image(scene.image.clone()))
            .observe(check);
    }
}
fn check(
    event: On<ScreenshotCaptured>,
    mut commands: Commands,
    mut scene: ResMut<Scene>,
    mut color: ResMut<ClearColor>,
) {
    archive::save(&event.image, &format!("edit-{:02}", scene.step));
    let white = SdfFill::solid(LinearRgba::WHITE).unwrap();
    let light = |intensity| SdfLighting {
        lights: vec![SdfLight::ambient(white, intensity).unwrap()],
        ..default()
    };
    let shadow = |x| SdfEffects {
        shadow: Some(Shadow::new([x, 14.], white, 4_f32.try_into().unwrap()).unwrap()),
        ..default()
    };
    match scene.step {
        0 => {} // idle
        1 => {
            commands.entity(scene.disk).insert(node(62, 25, 2, 2));
        }
        2 => {
            commands
                .entity(scene.disk)
                .insert(SdfFill::solid(LinearRgba::new(0.9, 0.2, 0.1, 1.)).unwrap());
        }
        3 => {
            commands.entity(scene.disk).insert(ChildOf(scene.panel));
        }
        4 => {
            commands.entity(scene.panel).insert(panel(96, 61));
        }
        5 => {
            commands.entity(scene.operand).insert(node(60, 0, 2, 2));
        }
        6 => {
            commands.entity(scene.disk).insert(shadow(-12.));
        }
        7 => {
            commands.entity(scene.disk).insert(shadow(-40.));
        }
        8 => {
            commands.entity(scene.disk).insert(light(0.2));
        }
        9 => {
            commands.entity(scene.disk).insert(light(0.8));
        }
        10 => {
            commands.entity(scene.disk).despawn();
        }
        11 => {
            color.0 = Color::srgb_u8(22, 155, 202);
        }
        12 => {
            let disk = |x, color| {
                (
                    ChildOf(scene.panel),
                    node(x, 27, 2, 2),
                    SdfShape(Shape::circle(12.).unwrap()),
                    SdfFill::solid(color).unwrap(),
                )
            };
            let first = commands
                .spawn(disk(20, LinearRgba::new(1., 0., 0., 0.7)))
                .id();
            commands.spawn(disk(28, LinearRgba::new(0., 0., 1., 0.7)));
            scene.disk = first;
        }
        13 => {
            commands.entity(scene.disk).insert(ZIndex(1));
        }
        14 => {
            commands
                .entity(scene.disk)
                .insert(SdfShape(Shape::circle(18.).unwrap()));
        }
        15 => {
            commands
                .entity(scene.disk)
                .insert(SdfFill::solid(LinearRgba::new(0., 1., 0., 0.7)).unwrap());
        }
        _ => {
            commands.write_message(AppExit::Success);
            return;
        }
    }
    scene.step += 1;
    scene.wait = 3;
}
