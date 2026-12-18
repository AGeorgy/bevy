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
                shape: RadialGradientShape::Circle(percent(46.875)),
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

    println!(
        "READY {} {:?}",
        app.world().resource::<RenderAdapterInfo>().name,
        before
    );
    std::io::stdout().flush().unwrap();
    let mut query = app
        .world_mut()
        .query::<(&mut Node, &mut BackgroundGradient)>();
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        if line == "quit" {
            break;
        }
        let mode = line.as_str();
        assert!(matches!(mode, "static" | "animate" | "resize"));
        for (mut node, mut bg) in query.iter_mut(app.world_mut()) {
            node.width = px(tile);
            node.height = px(tile);
            let Gradient::Radial(g) = &mut bg.0[0] else {
                unreachable!()
            };
            g.position = UiPosition::CENTER;
        }
        let mut ns = Vec::with_capacity(80);
        for k in 0..96 {
            let t = Instant::now();
            let phase = (k % 16) as f32;
            if mode == "animate" {
                let x = (phase - 8.).abs() - 4.;
                let offset = std::hint::black_box(UiPosition::CENTER.at_px(3. * x, 1.5 * x));
                for (_, mut bg) in query.iter_mut(app.world_mut()) {
                    let Gradient::Radial(g) = &mut bg.0[0] else {
                        unreachable!()
                    };
                    g.position = std::hint::black_box(UiPosition::CENTER);
                }
            } else if mode == "resize" {
                let side = tile as f32 - 2. * (phase - 8.).abs();
                for (mut node, _) in query.iter_mut(app.world_mut()) {
                    node.width = px(side);
                    node.height = px(side);
                }
            }
            let edit = t.elapsed().as_nanos() as u64;
            let update = frame(&mut app);
            let total = t.elapsed().as_nanos() as u64;
            if k >= 16 {
                ns.push([total, edit, update]);
            }
            if k == 15 {
                assert_eq!(before, structure(&app));
            }
        }
        assert_eq!(before, structure(&app));
        println!("SAMPLES {}", json!(ns));
        std::io::stdout().flush().unwrap();
    }
}
