//! Synchronous offscreen replay for stateless correctness checks.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        pipelined_rendering::PipelinedRenderingPlugin,
        render_resource::{PollType, TextureFormat, TextureUsages},
        renderer::RenderDevice,
        view::screenshot::{Screenshot, ScreenshotCaptured},
        RenderApp, RenderPlugin,
    },
    sdf::Shape,
    sdf_ui::SdfShape,
    sdf_ui_render::{diagnostics::Experiment, SdfUiCamera},
    window::ExitCondition,
    winit::WinitPlugin,
};
#[path = "archive.rs"]
pub(super) mod archive;
#[path = "ready.rs"]
mod ready;

pub fn node(size: Vec2, center: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(center.x - size.x / 2.),
        top: px(center.y - size.y / 2.),
        width: px(size.x),
        height: px(size.y),
        ..default()
    }
}

pub fn run<const N: usize>(
    mode: &str,
    label: &str,
    size: [u32; 2],
    background: Color,
    setup: impl FnOnce(&mut World, Entity),
    mut change: impl FnMut(&mut World, usize),
    mut check: impl FnMut(&Image, usize),
) {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(RenderPlugin {
                synchronous_pipeline_compilation: true,
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<PipelinedRenderingPlugin>(),
    )
    .insert_resource(ClearColor(background));
    ready::install(&mut app);
    if mode != "untuned" {
        assert!(matches!(
            mode,
            "o06-tiled"
                | "inspect-raw"
                | "inspect-raw-tiled"
                | "inspect-exhausted"
                | "inspect-exhausted-tiled"
        ));
        app.sub_app_mut(RenderApp)
            .insert_resource(Experiment::select(mode).unwrap());
    }
    let world = app.world_mut();
    let mut target = Image::new_target_texture(size[0], size[1], TextureFormat::Rgba8Unorm, None);
    target.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = world.resource_mut::<Assets<Image>>().add(target);
    let camera = world
        .spawn((
            SdfUiCamera,
            RenderTarget::Image(image.clone().into()),
            Msaa::Off,
        ))
        .id();
    // A witness outside the viewport forces the list path for unbounded controls.
    world.spawn((
        UiTargetCamera(camera),
        node(Vec2::splat(2.), Vec2::splat(-64.)),
        SdfShape(Shape::circle(3.).unwrap()),
    ));
    setup(world, camera);
    app.finish();
    app.cleanup();
    let device = app.world().resource::<RenderDevice>().clone();
    let mut baseline = None;
    for step in 0..N {
        change(app.world_mut(), step);
        let (tx, rx) = std::sync::mpsc::channel();
        let mut pending = false;
        for i in 0..120 {
            if i >= 3 && !pending && app.world().resource::<ready::Ready>().get() {
                let out = tx.clone();
                app.world_mut()
                    .spawn(Screenshot::image(image.clone()))
                    .observe(move |event: On<ScreenshotCaptured>| {
                        out.send(event.image.clone()).unwrap();
                    });
                pending = true;
            }
            app.update();
            device
                .wgpu_device()
                .poll(PollType::Wait {
                    submission_index: None,
                    timeout: Some(std::time::Duration::from_secs(30)),
                })
                .unwrap();
            if let Ok(frame) = rx.try_recv() {
                if mode != "untuned" {
                    let e = app.sub_app(RenderApp).world().resource::<Experiment>();
                    assert_eq!(e.actual(), mode);
                    assert!(e.fallback().is_none());
                    if mode.ends_with("-tiled") {
                        assert!(e.tiles().is_some());
                    }
                }
                archive::save(&frame, &format!("{label}-{step}"));
                if step == 0 {
                    baseline = frame.data.clone();
                } else if step == N - 1 {
                    assert!(frame.data == baseline, "Restoration failed");
                }
                check(&frame, step);
                break;
            }
            assert!(i < 119, "No frame readback");
        }
    }
}
