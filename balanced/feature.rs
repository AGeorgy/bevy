//! Native-only, explicitly requested GPU baselines. No changes to the example's runner.
use bevy::{
    camera::{ImageRenderTarget, RenderTarget},
    prelude::*,
    render::{
        pipelined_rendering::PipelinedRenderingPlugin,
        render_phase::ViewSortedRenderPhases,
        render_resource::{PipelineCache, PollType, TextureFormat},
        renderer::{RenderAdapterInfo, RenderDevice},
        RenderApp, RenderPlugin,
    },
    time::TimeUpdateStrategy,
    ui_render::render_pass::TransparentUi,
    window::ExitCondition,
    winit::WinitPlugin,
};
use serde_json::json;
use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

fn headless() -> App {
    let mut app = App::new();
    let plugins = DefaultPlugins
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
        .disable::<PipelinedRenderingPlugin>();
    #[cfg(feature = "bevy_audio")]
    let plugins = plugins.disable::<bevy::audio::AudioPlugin>();
    #[cfg(feature = "bevy_log")]
    let plugins = plugins.disable::<bevy::log::LogPlugin>();
    app.add_plugins(plugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            16,
        )));
    app
}

fn target(app: &mut App, width: u32, height: u32, scale_factor: f32) -> RenderTarget {
    let handle = app
        .world_mut()
        .resource_mut::<Assets<Image>>()
        .add(Image::new_target_texture(
            width,
            height,
            TextureFormat::Rgba8UnormSrgb,
            None,
        ));
    RenderTarget::Image(ImageRenderTarget {
        handle,
        scale_factor,
    })
}

fn frame(app: &mut App) -> u64 {
    let t = Instant::now();
    app.update();
    let update = t.elapsed().as_nanos() as u64;
    app.world()
        .resource::<RenderDevice>()
        .wgpu_device()
        .poll(PollType::Wait {
            submission_index: None,
            timeout: Some(Duration::from_secs(30)),
        })
        .unwrap();
    update
}

// Inspect outside the timed interval. Fail on missing pipelines or empty ranges.
fn structure(app: &App) -> serde_json::Value {
    let world = app.sub_app(RenderApp).world();
    let cache = world.resource::<PipelineCache>();
    let phases = world.resource::<ViewSortedRenderPhases<TransparentUi>>();
    let mut pipelines = Vec::new();
    let mut ranges = Vec::new();
    let mut ui_ranges = Vec::new();
    for phase in phases.values() {
        for (i, item) in phase.items.values().enumerate() {
            assert!(cache.get_render_pipeline(item.pipeline).is_some());
            let desc = cache.get_render_pipeline_descriptor(item.pipeline);
            if desc.label.as_deref() == Some("ui_pipeline") {
                ui_ranges.push([item.batch_range.start, item.batch_range.end]);
                continue;
            }
            assert_eq!(item.batch_range, i as u32..i as u32 + 1);
            assert_eq!(desc.label.as_deref(), Some("ui_gradient_pipeline"));
            let layout = &desc.vertex.buffers[0];
            assert_eq!((layout.array_stride, layout.attributes.len()), (148, 15));
            if !pipelines.contains(&item.pipeline) {
                pipelines.push(item.pipeline);
            }
            ranges.push([item.batch_range.start, item.batch_range.end]);
        }
    }
    assert_eq!(
        ranges.len(),
        if std::env::var_os("BIG").is_some() {
            4
        } else {
            64
        }
    );
    assert_eq!(pipelines.len(), 1);
    json!({"ui_ranges":ui_ranges,"phase_draws":ranges.len(),"batch_ranges":ranges,"pipeline_variants":pipelines.len(),
           "stride":148,"attributes":15})
}

#[test]
#[ignore = "requires a native GPU; run separately for stable measurements"]
fn centered_performance() {
    assert!(cfg!(debug_assertions), "compare debug with debug");
    let mut app = headless();
    app.finish();
    app.cleanup();
    let big = std::env::var_os("BIG").is_some();
    let (side, tile) = if big { (2, 512) } else { (8, 64) };
    let image = target(&mut app, side * tile, side * tile, 1.);
    app.world_mut().spawn((Camera2d, image, IsDefaultUiCamera));
    for i in 0..side * side {
        app.world_mut().spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px((i % side) * tile),
                top: px((i / side) * tile),
                width: px(tile),
                height: px(tile),
                ..default()
            },
            BackgroundGradient::from(RadialGradient {
                focal_offset: if std::env::var_os("OFFSET").is_some() {
                    UiPosition::CENTER.at_px(-0.15625 * tile as f32, -0.078125 * tile as f32)
                } else {
                    default()
                },
                shape: RadialGradientShape::Circle(px(tile as f32 * 0.46875)),
                stops: vec![
                    Color::WHITE.into(),
                    Color::srgb(0., 0., 1.).into(),
                    Color::BLACK.into(),
                ],
                ..default()
            }),
        ));
    }
    use std::io::Write;
    let adapter = app.world().resource::<RenderAdapterInfo>();
    assert_eq!(format!("{:?}", adapter.backend), "Metal");
    for _ in 0..120 {
        frame(&mut app);
    }
    let before = structure(&app);
    println!("READY");
    std::io::stdout().flush().unwrap();
    for cmd in std::io::stdin().lines() {
        let cmd = cmd.unwrap();
        if cmd == "quit" {
            break;
        }
        let w = app.world_mut();
        let mut query = w.query::<&mut BackgroundGradient>();
        for mut bg in query.iter_mut(w) {
            let Gradient::Radial(g) = &mut bg.0[0] else {
                unreachable!()
            };
            g.focal_offset = if cmd == "D" {
                UiPosition::CENTER.at_px(-0.15625 * tile as f32, -0.078125 * tile as f32)
            } else {
                default()
            };
        }
        for _ in 0..15 {
            frame(&mut app);
        }
        assert_eq!(before, structure(&app));
        let mut ns = Vec::with_capacity(80);
        for _ in 0..80 {
            let t = Instant::now();
            let update = frame(&mut app);
            ns.push([t.elapsed().as_nanos() as u64, update]);
        }
        assert_eq!(before, structure(&app));
        println!("SAMPLES {}", json!(ns));
        std::io::stdout().flush().unwrap();
    }
}
