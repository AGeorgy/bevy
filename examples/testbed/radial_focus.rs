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

fn output_dir(name: &str) -> PathBuf {
    let phase = std::env::var("BEVY_RADIAL_BASELINE").expect("select before or after");
    assert!(matches!(phase.as_str(), "before" | "after"));
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target/focal")
        .join(phase);
    fs::create_dir_all(&root).unwrap();
    let path = root.join(name);
    fs::create_dir(&path).expect("use a new evidence directory, never overwrite a baseline");
    path
}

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

// Each item in this all-gradient workload has one prepared batch and indexed draw.
// Inspect outside the timed interval. Fail on missing pipelines or empty ranges.
fn structure(app: &App) -> serde_json::Value {
    let world = app.sub_app(RenderApp).world();
    let cache = world.resource::<PipelineCache>();
    let phases = world.resource::<ViewSortedRenderPhases<TransparentUi>>();
    let mut pipelines = Vec::new();
    let mut ranges = Vec::new();
    for phase in phases.values() {
        for item in phase.items.values() {
            assert!(cache.get_render_pipeline(item.pipeline).is_some());
            let desc = cache.get_render_pipeline_descriptor(item.pipeline);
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
    assert!(ranges
        .iter()
        .enumerate()
        .all(|(i, r)| *r == [i as u32, i as u32 + 1]));
    assert_eq!(pipelines.len(), 1);
    json!({"phase_draws":ranges.len(),"batch_ranges":ranges,"pipeline_variants":pipelines.len(),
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
    let dir = output_dir("performance");
    let mut runs = Vec::new();
    for _ in 0..5 {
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

// Import the original scene factories so the examples and captures cannot drift.
#[allow(dead_code)]
#[path = "../ui/styling/gradients.rs"]
mod gradients;
#[allow(dead_code)]
#[path = "../ui/styling/stacked_gradients.rs"]
mod stacked;

use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use std::path::Path;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
const FRAME: usize = 100;

fn control(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        Node {
            width: px(240),
            height: px(240),
            ..default()
        },
        BackgroundGradient::from(RadialGradient {
            shape: RadialGradientShape::Circle(px(60)),
            stops: vec![
                Color::WHITE.into(),
                Color::srgba(0., 0., 1., 0.5).into(),
                Color::BLACK.into(),
            ],
            ..default()
        }),
    ));
}

fn capture(scene: &str, transparent: bool, dir: &Path) -> Vec<u8> {
    let mut app = headless();
    match scene {
        "gradients" => gradients::register(&mut app),
        "stacked_gradients" => {
            app.add_systems(Startup, stacked::setup);
        }

        "control" => {
            app.add_systems(Startup, control);
        }
        _ => unreachable!(),
    }
    app.finish();
    app.cleanup();
    let image = target(&mut app, WIDTH, HEIGHT, 1.);
    let handle = image.as_image().unwrap().clone();
    app.add_systems(
        PostStartup,
        move |mut commands: Commands,
              mut cameras: Query<(Entity, &mut Camera, &mut RenderTarget)>,
              mut underlays: Query<&mut BackgroundColor, With<BackgroundGradient>>| {
            let (entity, mut camera, mut output) = cameras.single_mut().unwrap();
            commands.entity(entity).insert(IsDefaultUiCamera);
            *output = image.clone();
            if transparent {
                camera.clear_color = ClearColorConfig::Custom(Color::NONE);
                for mut color in &mut underlays {
                    color.0 = Color::NONE;
                }
            }
        },
    );
    for _ in 0..FRAME {
        frame(&mut app);
    }
    let (send, recv) = std::sync::mpsc::channel();
    app.world_mut().spawn(Screenshot::image(handle)).observe(
        move |event: On<ScreenshotCaptured>| {
            send.send(event.image.clone()).unwrap();
        },
    );
    frame(&mut app);
    let world = app.world_mut();
    let mut layers = Vec::new();
    let mut radial_nodes = 0;
    for (node, transform, bg, border, clip) in world
        .query::<(
            &ComputedNode,
            &UiGlobalTransform,
            &BackgroundGradient,
            Option<&BorderGradient>,
            Option<&CalculatedClip>,
        )>()
        .iter(world)
    {
        if bg.0.iter().any(|g| matches!(g, Gradient::Radial(_))) {
            assert!(node.size().min_element() > 0.0, "no radial node area");
            radial_nodes += 1;
        }
        layers.push(format!(
            "size={:?} transform={transform:?} background={bg:?} border={border:?} clip={clip:?}",
            node.size()
        ));
    }
    layers.sort();
    assert!(radial_nodes > 0);
    let adapter = world.resource::<RenderAdapterInfo>();
    let metadata = json!({"name":scene,"frame":FRAME,"step_ms":16,"size":[WIDTH,HEIGHT],"scale":1,
        "adapter":adapter.name,"backend":format!("{:?}",adapter.backend),"format":"Rgba8UnormSrgb",
        "transparent":transparent,"radial_nodes":radial_nodes,"layers":layers});
    fs::write(
        dir.join(format!("{scene}.json")),
        serde_json::to_vec_pretty(&metadata).unwrap(),
    )
    .unwrap();
    for _ in 0..30 {
        frame(&mut app);
        if let Ok(shot) = recv.try_recv() {
            let rgba = shot.try_into_dynamic().unwrap().to_rgba8();
            assert_eq!(rgba.dimensions(), (WIDTH, HEIGHT));
            rgba.save(dir.join(format!("{scene}.png"))).unwrap();
            let bytes = rgba.into_raw();
            assert!(
                bytes
                    .chunks_exact(4)
                    .any(|p| p[3] != 0 && p[0].abs_diff(p[2]) > 50),
                "empty or blank scene"
            );
            return bytes;
        }
    }
    panic!("GPU readback timed out: {scene}");
}

#[test]
#[ignore = "requires a native GPU"]
fn visible_references() {
    let dir = output_dir("visible");
    for scene in ["gradients", "stacked_gradients"] {
        capture(scene, false, &dir);
    }
}
#[cfg(test)]
mod comparison {
    use super::*;
    #[test]
    fn channels_and_coverage() {
        let p = [10, 100, 200, 255, 0, 0, 0, 0];
        assert_eq!(max_errors(&p, &p), [0; 4]);
        let mut candidate = p;
        candidate[2] += 1;
        assert!(matches_reference(&p, &candidate));
        candidate[2] += 1;
        assert!(!matches_reference(&p, &candidate));
        assert!(!matches_reference(&p, &[0; 8]));
        let mut spill = p;
        spill[7] = 1;
        assert!(!matches_reference(&p, &spill));
        let mut hole = p;
        hole[3] = 254;
        assert!(!matches_reference(&p, &hole));
        assert!(!matches_reference(&[], &[]));
    }

    #[test]
    fn position_tolerance() {
        assert!(within_pixel([1., 2.], [2., 1.]));
        assert!(!within_pixel([1., 2.], [3., 2.]));
        assert!(!within_pixel([f64::NAN, 0.], [0., 0.]));
    }

    #[test]
    fn off_grid_midpoint() {
        let u = ray_fraction([-20., -10.], [-40.5, -5.5], [60., 60.]);
        assert_eq!(alpha_byte(u), 131);
        assert!(!matches_reference(&[0, 0, 0, 131], &[0, 0, 0, 133]));
        assert_eq!(alpha_byte(0.5), 128);
        assert_eq!(alpha_byte(1.25), 255);
        assert_eq!(ray_fraction([1., 0.], [1., 0.], [80., 40.]), 0.);
        assert!((ray_fraction([30., -10.], [15., 15.], [80., 40.]) - 0.5).abs() < 1e-10);
    }

    #[test]
    fn hint_and_extended_stop() {
        for (u, y) in [(0.125, 0.25), (0.25, 0.5), (0.5, 2. / 3.), (1., 1.)] {
            assert!((intensity(u, 0.25, 1.) - y).abs() < 1e-10);
        }
        for (u, y) in [(0.5, 0.4), (1., 0.8), (1.125, 0.9), (1.25, 1.), (1.5, 1.)] {
            assert!((intensity(u, 0.5, 1.25) - y).abs() < 1e-10);
        }
    }
}

fn max_errors(a: &[u8], b: &[u8]) -> [u8; 4] {
    assert_eq!(a.len(), b.len());
    assert!(!a.is_empty() && a.len().is_multiple_of(4));
    let mut max = [0; 4];
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        max[i % 4] = max[i % 4].max(x.abs_diff(*y));
    }
    max
}

fn matches_reference(a: &[u8], b: &[u8]) -> bool {
    !a.is_empty()
        && a.len() == b.len()
        && a.len().is_multiple_of(4)
        && a.chunks_exact(4).zip(b.chunks_exact(4)).all(|(p, q)| {
            // A one-step rounding allowance must not introduce coverage or an opaque hole.
            (!matches!(p[3], 0 | 255) || p[3] == q[3])
                && p.iter().zip(q).all(|(x, y)| x.abs_diff(*y) <= 1)
        })
}

fn within_pixel(a: [f64; 2], b: [f64; 2]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1.)
}

// Intersect the reference ray geometrically by bisection. This deliberately
// avoids using the shader's distance expression as its own test oracle.
fn ray_fraction(f: [f64; 2], x: [f64; 2], r: [f64; 2]) -> f64 {
    assert!(r.iter().all(|v| v.is_finite() && *v > 0.));
    let dx = x[0] - f[0];
    let dy = x[1] - f[1];
    let length = dx.hypot(dy);
    assert!(length.is_finite());
    let inside = |d: f64| {
        let a = (f[0] + d * dx / length) / r[0];
        let b = (f[1] + d * dy / length) / r[1];
        a * a + b * b < 1.
    };
    if length == 0. {
        return 0.;
    }
    assert!(inside(0.));
    let mut lo = 0.;
    let mut hi = 2. * r[0].max(r[1]);
    for _ in 0..56 {
        let mid = (lo + hi) * 0.5;
        if inside(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    length / hi
}

fn alpha_byte(u: f64) -> u8 {
    assert!(u.is_finite() && u >= 0.);
    (255. * (0.5 + (u - 0.5).abs()).min(1.)).round() as u8
}

fn intensity(u: f64, hint: f64, end: f64) -> f64 {
    assert!(u.is_finite() && hint > 0. && hint < 1. && end > 0.);
    let t = (u / end).clamp(0., 1.);
    if t < hint {
        0.5 * t / hint
    } else {
        0.5 + 0.5 * (t - hint) / (1. - hint)
    }
}

fn read_reference(path: &Path) -> Vec<u8> {
    use bevy::image::{CompressedImageFormats, ImageType};
    let bytes = fs::read(path).unwrap_or_else(|e| panic!("reference {}: {e}", path.display()));
    let image = Image::from_buffer(
        &bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        default(),
        default(),
    )
    .unwrap()
    .try_into_dynamic()
    .unwrap()
    .to_rgba8();
    assert_eq!(image.dimensions(), (WIDTH, HEIGHT));
    image.into_raw()
}

fn compare(dir: &Path, reference: &Path, scene: &str, actual: &[u8]) -> bool {
    let expected = read_reference(&reference.join(format!("{scene}.png")));
    let max = max_errors(&expected, actual);
    let mut first = None;
    let mut failures = 0;
    for (i, (a, b)) in expected
        .chunks_exact(4)
        .zip(actual.chunks_exact(4))
        .enumerate()
    {
        if !matches_reference(a, b) {
            failures += 1;
            if first.is_none() {
                first =
                    Some(json!({"xy":[i%WIDTH as usize,i/WIDTH as usize],"expected":a,"actual":b}));
            }
        }
    }
    let report = json!({"scene":scene,"frame":FRAME,"scale":1,"samples":actual.len()/4,"max_rgba":max,
        "failure_count":failures,"first_failure":first});
    fs::write(
        dir.join(format!("{scene}-diff.json")),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    println!("{report}");
    failures == 0
}

fn check_control(dir: &Path, rgba: &[u8]) -> bool {
    // All pixel centers in the disk and an eight-pixel band beyond its rim.
    let mut max = 0;
    let mut failures = 0;
    let mut first = None;
    let mut samples = [0usize; 2];
    for row in 52..188 {
        for col in 52..188 {
            let p = [col as f64 + 0.5 - 120., row as f64 + 0.5 - 120.];
            let u = p[0].hypot(p[1]) / 60.;
            let expected = alpha_byte(u);
            let actual = rgba[(row * WIDTH as usize + col) * 4 + 3];
            if expected > 0 && expected < 255 && actual > 0 && actual < 255 {
                samples[usize::from(u > 0.5)] += 1;
            }
            let error = expected.abs_diff(actual);
            max = max.max(error);
            if error > 1 {
                failures += 1;
                if first.is_none() {
                    first = Some(json!({"xy":[col,row],"expected":expected,"actual":actual}));
                }
            }
        }
    }
    let report = json!({"frame":FRAME,"scale":1,"max_alpha_error":max,"failure_count":failures,
        "partial_samples_by_side":samples,"first_failure":first});
    fs::write(
        dir.join("alpha-samples.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    println!("{report}");
    failures == 0 && samples.iter().all(|n| *n > 0)
}

#[test]
#[ignore = "requires a native GPU and explicit before or after mode"]
fn baseline_equivalence() {
    let dir = output_dir("alpha");
    let before = dir.parent().unwrap().parent().unwrap().join("before");
    let mut passed = true;
    for run in ["run1", "run2"] {
        let out = dir.join(run);
        fs::create_dir(&out).unwrap();
        for mode in ["visible", "transparent"] {
            let folder = out.join(mode);
            fs::create_dir(&folder).unwrap();
            let transparent = mode == "transparent";
            for scene in ["gradients", "stacked_gradients", "control"] {
                if !transparent && scene == "control" {
                    continue;
                }
                let actual = capture(scene, transparent, &folder);
                if scene == "control" {
                    passed &= check_control(&folder, &actual);
                }
                let original = if transparent {
                    before.join("alpha/run1/transparent")
                } else {
                    before.join("visible")
                };
                if folder != original {
                    passed &= compare(&folder, &original, scene, &actual);
                }
            }
        }
    }
    assert!(passed, "see per-scene reports in {}", dir.display());
}
