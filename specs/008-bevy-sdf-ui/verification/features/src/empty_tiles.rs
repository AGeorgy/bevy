//! Reuse a single physical target. Move one disk, remove it, then clear all UI.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
        RenderApp,
    },
    sdf::Shape,
    sdf_ui::{SdfFill, SdfShape},
    sdf_ui_render::{diagnostics::Experiment, SdfUiCamera},
};
#[path = "support/ready.rs"]
mod ready;
mod support;

#[derive(Resource)]
struct Scene {
    image: Handle<Image>,
    moving: Entity,
    anchor: Entity,
    step: usize,
    wait: u8,
}

fn main() -> AppExit {
    let mut app = support::app();
    app.sub_app_mut(RenderApp)
        .insert_resource(Experiment::select("o07-empty").unwrap());
    ready::install(&mut app);
    app.add_systems(Startup, setup).add_systems(Update, capture);
    support::run(app)
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(99, 67, TextureFormat::Rgba8Unorm, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((
            SdfUiCamera,
            RenderTarget::Image(image.clone().into()),
            Msaa::Off,
        ))
        .id();
    let mut disk = |x, y| {
        commands
            .spawn((
                UiTargetCamera(camera),
                Node {
                    width: px(2),
                    height: px(2),
                    position_type: PositionType::Absolute,
                    ..default()
                },
                UiTransform::from_xy(px(x), px(y)),
                SdfShape(Shape::circle(7.).unwrap()),
                SdfFill::solid(LinearRgba::WHITE).unwrap(),
            ))
            .id()
    };
    let moving = disk(15, 15);
    let anchor = disk(47, 47);
    commands.insert_resource(Scene {
        image,
        moving,
        anchor,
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
    let bytes = event.image.data.as_ref().unwrap();
    let backgrounds = [
        [0, 0, 0, 255],
        [255, 0, 0, 255],
        [0, 255, 0, 255],
        [0, 0, 255, 255],
    ];
    let back = backgrounds[scene.step];
    assert_eq!(bytes.len(), 99 * 67 * 4);
    for (i, &pixel) in bytes.as_chunks::<4>().0.iter().enumerate() {
        let p = Vec2::new((i % 99) as f32, (i / 99) as f32) + 0.5;
        let mut d = f32::INFINITY;
        if scene.step < 3 {
            d = d.min(p.distance(Vec2::splat(48.)));
        }
        if scene.step < 2 {
            d = d.min(p.distance(Vec2::new(if scene.step == 0 { 16. } else { 80. }, 16.)));
        }
        if d > 8. {
            assert_eq!(pixel, back, "stale at {p} step {}", scene.step);
        }
        if d < 6. {
            assert_eq!(pixel, [255; 4], "lost disk at {p} step {}", scene.step);
        }
    }
    println!("Verified step {} backdrop {:?}", scene.step, back);
    match scene.step {
        0 => {
            commands
                .entity(scene.moving)
                .insert(UiTransform::from_xy(px(79), px(15)));
        }
        1 => {
            commands.entity(scene.moving).despawn();
        }
        2 => {
            commands.entity(scene.anchor).despawn();
        }
        _ => {
            commands.write_message(AppExit::Success);
            return;
        }
    }
    scene.step += 1;
    let [r, g, b, _] = backgrounds[scene.step];
    color.0 = Color::srgb_u8(r, g, b);
    scene.wait = 3;
}
