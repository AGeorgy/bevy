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

fn frame(app: &mut App) {
    app.update();
    app.world()
        .resource::<RenderDevice>()
        .wgpu_device()
        .poll(PollType::Wait {
            submission_index: None,
            timeout: Some(Duration::from_secs(30)),
        })
        .unwrap();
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
    assert_eq!(ranges.len(), 64);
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
    let image = target(&mut app, 512, 512, 1.);
    app.world_mut().spawn((Camera2d, image, IsDefaultUiCamera));
    for i in 0..64 {
        app.world_mut().spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px((i % 8) * 64),
                top: px((i / 8) * 64),
                width: px(64),
                height: px(64),
                ..default()
            },
            BackgroundGradient::from(RadialGradient {
                focal_offset: if std::env::var_os("OFFSET").is_some() {
                    UiPosition::CENTER.at_px(-10., -5.)
                } else {
                    default()
                },
                shape: RadialGradientShape::Circle(px(30)),
                stops: vec![
                    Color::WHITE.into(),
                    Color::srgb(0., 0., 1.).into(),
                    Color::BLACK.into(),
                ],
                ..default()
            }),
        ));
    }
    let dir = PathBuf::from(std::env::var("RESULT").unwrap());
    let mut runs = Vec::new();
    for _ in 0..1 {
        for _ in 0..120 {
            frame(&mut app);
        }
        let before = structure(&app);
        let mut ms = Vec::with_capacity(600);
        for _ in 0..600 {
            let start = Instant::now();
            frame(&mut app);
            ms.push(start.elapsed().as_secs_f64() * 1000.);
        }
        assert_eq!(before, structure(&app));
        let mut sorted = ms.clone();
        sorted.sort_by(f64::total_cmp);
        let median = (sorted[299] + sorted[300]) / 2.;
        let p95 = sorted[569];
        println!("median {median:.4} ms p95 {p95:.4} ms");
        runs.push(json!({"median_ms":median,"p95_ms":p95,"frames_ms":ms,"structure":before}));
    }
    let adapter = app.world().resource::<RenderAdapterInfo>();
    let report = json!({"profile":"debug","adapter":adapter.name,"backend":format!("{:?}",adapter.backend),
        "dimensions":[512,512],"scale":1,"warmup_frames":120,"nodes":64,"stops":3,
        "clock":"wall time per app update including GPU wait","runs":runs});
    fs::write(
        dir.join("report.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
}
