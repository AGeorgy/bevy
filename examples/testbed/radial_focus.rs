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
use std::{fs, path::PathBuf, time::Duration};

fn output_dir(name: &str) -> PathBuf {
    let phase = std::env::var("BEVY_RADIAL_BASELINE").expect("select before or after");
    assert!(matches!(phase.as_str(), "before" | "after"));
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target/focal")
        .join(phase);
    fs::create_dir_all(&root).unwrap();
    for index in 0.. {
        let path = if index == 0 {
            root.join(name)
        } else {
            root.join(format!("{name}-{index}"))
        };
        match fs::create_dir(&path) {
            Ok(()) => {
                println!("Evidence: {}", path.display());
                return path;
            }
            Err(err)
                if err.kind() == std::io::ErrorKind::AlreadyExists && root.ends_with("after") =>
            {
                continue
            }
            Err(err) => panic!("Cannot create {}: {err}", path.display()),
        }
    }
    unreachable!()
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
    performance(false);
}

#[test]
#[ignore = "requires a native GPU; run separately for stable measurements"]
fn offset_performance() {
    performance(true);
}

#[cfg(test)]
fn performance(offset: bool) {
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
                focal_offset: if offset {
                    UiPosition::CENTER.at_px(-10., -5.)
                } else {
                    default()
                },
                stops: vec![
                    Color::WHITE.into(),
                    Color::srgb(0., 0., 1.).into(),
                    Color::BLACK.into(),
                ],
                ..default()
            }),
        ));
    }
    let dir = output_dir(if offset {
        "performance-offset"
    } else {
        "performance"
    });
    let mut runs = Vec::new();
    for _ in 0..5 {
        for _ in 0..120 {
            frame(&mut app);
        }
        let before = structure(&app);
        let mut ms = Vec::with_capacity(600);
        for _ in 0..600 {
            let start = std::time::Instant::now();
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
    let report = json!({"offset":offset,"profile":"debug","adapter":adapter.name,"backend":format!("{:?}",adapter.backend),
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

fn configure_capture_camera(app: &mut App, target: RenderTarget, clear: Option<Color>) {
    app.add_systems(
        PostStartup,
        move |mut commands: Commands,
              mut cameras: Query<(Entity, &mut Camera, &mut RenderTarget)>| {
            let (entity, mut camera, mut output) = cameras.single_mut().unwrap();
            commands.entity(entity).insert(IsDefaultUiCamera);
            *output = target.clone();
            if let Some(color) = clear {
                camera.clear_color = ClearColorConfig::Custom(color);
            }
        },
    );
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReferenceScene {
    Gradients,
    Stacked,
    Control,
}

impl ReferenceScene {
    fn name(self) -> &'static str {
        match self {
            Self::Gradients => "gradients",
            Self::Stacked => "stacked_gradients",
            Self::Control => "control",
        }
    }
}

fn capture(scene: ReferenceScene, transparent: bool, dir: &Path) -> Vec<u8> {
    let mut app = headless();
    match scene {
        ReferenceScene::Gradients => gradients::register(&mut app),
        ReferenceScene::Stacked => {
            app.add_systems(Startup, stacked::setup);
        }
        ReferenceScene::Control => {
            app.add_systems(Startup, control);
        }
    }
    let scene = scene.name();
    app.finish();
    app.cleanup();
    let image = target(&mut app, WIDTH, HEIGHT, 1.);
    configure_capture_camera(&mut app, image.clone(), transparent.then_some(Color::NONE));
    if transparent {
        app.add_systems(
            PostStartup,
            |mut underlays: Query<&mut BackgroundColor, With<BackgroundGradient>>| {
                for mut color in &mut underlays {
                    color.0 = Color::NONE;
                }
            },
        );
    }
    for _ in 0..FRAME {
        frame(&mut app);
    }
    let recv = request_readback(&mut app, image);
    // Inspect the same frame the screenshot was requested for.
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
    let shot = await_readback(&mut app, recv);
    assert_eq!((shot.width(), shot.height()), (WIDTH, HEIGHT));
    let bytes = rgba8(shot, Some(&dir.join(format!("{scene}.png"))));
    assert!(
        bytes
            .chunks_exact(4)
            .any(|p| p[3] != 0 && p[0].abs_diff(p[2]) > 50),
        "empty or blank scene"
    );
    bytes
}

#[test]
#[ignore = "requires a native GPU"]
fn visible_references() {
    let dir = output_dir("visible");
    for scene in [ReferenceScene::Gradients, ReferenceScene::Stacked] {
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
    fn near_rim_rejects_misplaced_or_missing_transition() {
        for scale in [1, 2] {
            for y_peak in [120, 159, 81] {
                // Even a correctly placed white peak must have a blue transition.
                assert!(!near_rim(scale, |x, y| {
                    if x == 120 * scale && y == y_peak * scale {
                        [255; 4]
                    } else {
                        [0, 0, 0, 255]
                    }
                }));
            }
        }
    }

    #[test]
    fn opening_uses_rotated_pixel_corners() {
        let half = Vec2::new(80., 40.);
        let rotation = Rot2::degrees(-15.);
        assert!(inside_opening(
            Vec2::new(0., 25.35),
            half - Vec2::splat(14.),
            10.,
            rotation,
            1.
        ));
        assert!(!inside_opening(
            Vec2::new(0., 25.45),
            half - Vec2::splat(14.),
            10.,
            rotation,
            1.
        ));
    }

    #[test]
    fn outer_curve_excludes_only_wholly_exterior_pixels() {
        // At 2x, (8,4) misses the corner but its right neighbor intersects it.
        let local = |x: f32| (Vec2::new(x + 0.5, 4.5) - Vec2::new(63.75, 64.)) / 2.;
        assert!(outside_border(local(8.), 2.));
        assert!(!outside_border(local(9.), 2.));
        assert!(!outside_border(Vec2::new(32.1, 0.), 2.));
        assert!(outside_border(Vec2::new(32.3, 0.), 2.));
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
    .unwrap();
    assert_eq!((image.width(), image.height()), (WIDTH, HEIGHT));
    rgba8(image, None)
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
            for scene in [
                ReferenceScene::Gradients,
                ReferenceScene::Stacked,
                ReferenceScene::Control,
            ] {
                if !transparent && scene == ReferenceScene::Control {
                    continue;
                }
                let actual = capture(scene, transparent, &folder);
                if scene == ReferenceScene::Control {
                    passed &= check_control(&folder, &actual);
                }
                let original = if transparent {
                    before.join("alpha/run1/transparent")
                } else {
                    before.join("visible")
                };
                if folder != original {
                    passed &= compare(&folder, &original, scene.name(), &actual);
                }
            }
        }
    }
    assert!(passed, "see per-scene reports in {}", dir.display());
}

// Separate from the immutable baseline path. Each invocation gets its own directory.
pub(super) fn run_story() {
    let stage = std::env::var("BEVY_RADIAL_STAGE").unwrap_or_else(|_| "story".into());
    assert!(
        Path::new(&stage)
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
            && !Path::new(&stage).starts_with("before")
    );
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target/focal")
        .join(stage);
    fs::create_dir_all(&dir).unwrap();
    let mut passed = true;
    for scale in [1, 2] {
        let mut app = headless();
        app.add_systems(Startup, super::radial_scene::setup);
        app.finish();
        app.cleanup();
        let image = target(&mut app, WIDTH * scale, HEIGHT * scale, scale as f32);
        configure_capture_camera(&mut app, image.clone(), Some(Color::NONE));
        let capture = StoryCapture {
            image,
            scale,
            dir: &dir,
        };
        for _ in 0..12 {
            frame(&mut app);
        }
        let bytes = capture.rgba8(&mut app, Some("scene"));
        let pixel = |x: usize, y: usize| capture.pixel(&bytes, x as u32, y as u32);
        let markers = contour_markers(&mut app, &capture);
        let oval = geometry(
            &pixel,
            &markers,
            scale as usize,
            0,
            2,
            [30., -10.],
            [80., 40.],
        );
        println!("oval {oval:?}");
        passed &= oval.passed;
        let border = border_checks(&mut app, &capture, &bytes);
        passed &= placement_cases(&mut app, &capture);
        passed &= resize_cases(&mut app, &capture);
        passed &= border;
        passed &= numerical_cases(&mut app, scale, &dir);
        let mut rows = vec![json!(oval), json!({"border":border})];
        for row in 0..2 {
            let focus = if row == 0 { [0., 0.] } else { [-20., -10.] };
            let metrics = geometry(&pixel, &markers, scale as usize, 0, row, focus, [60., 60.]);
            passed &= metrics.passed;
            println!("{metrics:?}");
            rows.push(json!(metrics));
        }
        fs::write(
            dir.join(format!("measurements-{scale}.json")),
            serde_json::to_vec_pretty(&rows).unwrap(),
        )
        .unwrap();
    }
    assert!(passed, "see per-scale measurements in {}", dir.display());
}

// Use only for stable fixtures. First-reveal checks must capture immediately.
#[cfg(test)]
fn warmed_rgba8(app: &mut App, image: RenderTarget, save_as: Option<&Path>) -> Vec<u8> {
    for _ in 0..15 {
        frame(app);
    }
    rgba8(readback(app, image), save_as)
}

// Conversion does not advance the app. Each fixture owns its capture timing.
fn rgba8(image: Image, save_as: Option<&Path>) -> Vec<u8> {
    let rgba = image
        .try_into_dynamic()
        .expect("expected an RGBA-compatible image")
        .into_rgba8();
    if let Some(path) = save_as {
        rgba.save(path).unwrap();
    }
    rgba.into_raw()
}

fn readback(app: &mut App, handle: RenderTarget) -> Image {
    let recv = request_readback(app, handle);
    await_readback(app, recv)
}

fn request_readback(app: &mut App, handle: RenderTarget) -> std::sync::mpsc::Receiver<Image> {
    let (send, recv) = std::sync::mpsc::channel();
    app.world_mut()
        .spawn(Screenshot(handle))
        .observe(move |event: On<ScreenshotCaptured>| {
            send.send(event.image.clone()).unwrap();
        });
    recv
}

fn await_readback(app: &mut App, recv: std::sync::mpsc::Receiver<Image>) -> Image {
    for _ in 0..30 {
        frame(app);
        if let Ok(shot) = recv.try_recv() {
            return shot;
        }
    }
    panic!("GPU readback timed out")
}

struct StoryCapture<'a> {
    image: RenderTarget,
    scale: u32,
    dir: &'a Path,
}

impl StoryCapture<'_> {
    fn rgba8(&self, app: &mut App, save_as: Option<&str>) -> Vec<u8> {
        let shot = readback(app, self.image.clone());
        assert_eq!(
            (shot.width(), shot.height()),
            (WIDTH * self.scale, HEIGHT * self.scale)
        );
        let path = save_as.map(|name| self.dir.join(format!("{name}-{}.png", self.scale)));
        rgba8(shot, path.as_deref())
    }

    fn pixel(&self, bytes: &[u8], x: u32, y: u32) -> [u8; 4] {
        let i = ((y * WIDTH * self.scale + x) * 4) as usize;
        bytes[i..i + 4].try_into().unwrap()
    }
}

// A separate hard stop marks the rim, so the contour measurement does not
// depend on how quickly the ordinary blue-to-black transition becomes dark.
fn contour_markers(app: &mut App, capture: &StoryCapture<'_>) -> Vec<u8> {
    use bevy::ui::ColorStop;
    let world = app.world_mut();
    let mut saved = Vec::new();
    for (entity, mut bg) in world
        .query::<(Entity, &mut BackgroundGradient)>()
        .iter_mut(world)
    {
        if let [Gradient::Radial(g)] = bg.0.as_mut_slice() {
            saved.push((
                entity,
                std::mem::replace(
                    &mut g.stops,
                    vec![
                        ColorStop::new(Color::WHITE, percent(0)),
                        ColorStop::new(Color::WHITE, percent(100)),
                        ColorStop::new(Color::BLACK, percent(100)),
                    ],
                ),
            ));
        }
    }
    let marker = capture.rgba8(app, Some("contours"));
    for (entity, stops) in saved {
        let mut bg = app
            .world_mut()
            .get_mut::<BackgroundGradient>(entity)
            .unwrap();
        let Gradient::Radial(g) = &mut bg.0[0] else {
            unreachable!()
        };
        g.stops = stops;
    }
    marker
}

#[derive(Debug, serde::Serialize)]
struct GeometryMeasurement {
    focus: [f64; 2],
    peak: [f64; 2],
    bounds: [i32; 4],
    midpoint_errors: Vec<f64>,
    holes: usize,
    #[serde(rename = "pass")]
    passed: bool,
}

fn geometry(
    pixel: &impl Fn(usize, usize) -> [u8; 4],
    markers: &[u8],
    scale: usize,
    col: usize,
    row: usize,
    focus: [f64; 2],
    r: [f64; 2],
) -> GeometryMeasurement {
    let origin = [(col * 240 + 120) * scale, (row * 240 + 120) * scale];
    let s = scale as f64;
    let at = |x: f64, y: f64| {
        pixel(
            (origin[0] as f64 + x).floor() as usize,
            (origin[1] as f64 + y).floor() as usize,
        )
    };
    let mut peak = [0.; 2];
    let mut best = 0;
    let mut bounds = [i32::MAX, i32::MIN, i32::MAX, i32::MIN];
    let extent = 100 * scale as i32;
    let mut holes = 0;
    for y in -extent..extent {
        for x in -extent..extent {
            let p = at(x as f64, y as f64);
            if p[3] != 255 {
                holes += 1;
            }
            if p[0] > best {
                best = p[0];
                peak = [x as f64 + 0.5, y as f64 + 0.5];
            }
            let index = (origin[1] as i32 + y) as usize * WIDTH as usize * scale
                + (origin[0] as i32 + x) as usize;
            if markers[4 * index] > 127 {
                bounds[0] = bounds[0].min(x);
                bounds[1] = bounds[1].max(x + 1);
                bounds[2] = bounds[2].min(y);
                bounds[3] = bounds[3].max(y + 1);
            }
        }
    }
    let f = focus.map(|v| v * s);
    let mut errors = Vec::new();
    for end in [[r[0], 0.], [-r[0], 0.], [0., r[1]], [0., -r[1]]] {
        let d = [end[0] * s - f[0], end[1] * s - f[1]];
        let length = d[0].hypot(d[1]);
        // Find the 50% crossing from actual pixel-center intensities. In
        // linear space the sum of red and blue falls from 2 to 0 along this ray.
        let linear = |byte: u8| {
            let v = f64::from(byte) / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        let intensity = |t: f64| {
            let x = f[0] + t * d[0] - 0.5;
            let y = f[1] + t * d[1] - 0.5;
            let mut value = 0.;
            for i in [x.floor(), x.floor() + 1.] {
                for j in [y.floor(), y.floor() + 1.] {
                    let p = at(i + 0.5, j + 0.5);
                    value +=
                        (linear(p[0]) + linear(p[2])) * (1. - (x - i).abs()) * (1. - (y - j).abs());
                }
            }
            value
        };
        let (mut lo, mut hi) = (0., 1.);
        for _ in 0..20 {
            let t = (lo + hi) * 0.5;
            if intensity(t) > 1. {
                lo = t;
            } else {
                hi = t;
            }
        }
        let error = ((lo + hi) * 0.5 - 0.5).abs() * length;
        errors.push(error);
    }
    let contour = (0..2).all(|axis| {
        let lo = bounds[2 * axis] as f64;
        let hi = bounds[2 * axis + 1] as f64;
        (lo + hi).abs() <= 2. && (hi - lo - 2. * r[axis] * s).abs() <= 1.
    });
    let passed = best > 0
        && within_pixel(f, peak)
        && contour
        && holes == 0
        && errors.iter().all(|e| *e <= 1.);
    GeometryMeasurement {
        focus: f,
        peak,
        bounds,
        midpoint_errors: errors,
        holes,
        passed,
    }
}

fn change_target(app: &mut App, scale: u32) -> RenderTarget {
    let handle = app
        .world_mut()
        .resource_mut::<Assets<Image>>()
        .add(Image::new_target_texture(
            WIDTH * scale,
            HEIGHT * scale,
            TextureFormat::Bgra8Unorm,
            None,
        ));
    let image = RenderTarget::Image(ImageRenderTarget {
        handle,
        scale_factor: scale as f32,
    });
    let world = app.world_mut();
    *world
        .query_filtered::<&mut RenderTarget, With<Camera>>()
        .single_mut(world)
        .unwrap() = image.clone();
    for _ in 0..4 {
        frame(app);
    }
    image
}

fn numerical_cases(app: &mut App, scale: u32, dir: &Path) -> bool {
    let capture = StoryCapture {
        image: change_target(app, scale),
        scale,
        dir,
    };
    let source = capture.rgba8(app, None);
    let mut samples = Vec::new();
    let mut max = [0u8; 3];
    for (col, landmarks) in [
        (1, &[0.5][..]),
        (2, &[0.125, 0.25, 0.5, 1.][..]),
        (3, &[0.5, 1., 1.125, 1.25, 1.5][..]),
    ] {
        let f = [-20., -10.];
        let s = scale as f64;
        for end in [[60., 0.], [-60., 0.], [0., 60.], [0., -60.]] {
            for &t in landmarks {
                let x = (f[0] + (end[0] - f[0]) * t) * s;
                let y = (f[1] + (end[1] - f[1]) * t) * s;
                for i in [x.floor() - 0.5, x.floor() + 0.5, x.floor() + 1.5] {
                    for j in [y.floor() - 0.5, y.floor() + 0.5, y.floor() + 1.5] {
                        let u = ray_fraction(f, [i / s, j / s], [60., 60.]);
                        let actual = capture.pixel(
                            &source,
                            ((col * 240 + 120) as f64 * s + i) as u32,
                            (360. * s + j) as u32,
                        );
                        let expected = match col {
                            1 => alpha_byte(u),
                            2 => (255. * intensity(u, 0.25, 1.)).round() as u8,
                            _ => (255. * intensity(u, 0.5, 1.25)).round() as u8,
                        };
                        let error = if col == 1 {
                            actual[3].abs_diff(expected)
                        } else {
                            actual[..3]
                                .iter()
                                .map(|x| x.abs_diff(expected))
                                .max()
                                .unwrap()
                                .max(255 - actual[3])
                        };
                        max[col - 1] = max[col - 1].max(error);
                        samples.push(json!({"case":col,"u":u,"xy":[i,j],"expected":expected,"actual":actual,"error":error}));
                    }
                }
            }
        }
    }
    let world = app.world_mut();
    let stacks: Vec<_> = world
        .query::<(Entity, &BackgroundGradient)>()
        .iter(world)
        .filter(|(_, bg)| bg.0.len() == 3)
        .map(|(e, bg)| (e, bg.0.clone()))
        .collect();
    assert_eq!(stacks.len(), 2);
    let mut neighbor_error = 0;
    for index in [0, 2] {
        for (entity, layers) in &stacks {
            app.world_mut()
                .entity_mut(*entity)
                .insert(BackgroundGradient(vec![layers[index].clone()]));
        }
        let isolated = capture.rgba8(app, None);
        let mut changed = false;
        for y in 0..240 * scale {
            for x in 960 * scale..1200 * scale {
                neighbor_error = neighbor_error.max(
                    *max_errors(
                        &capture.pixel(&isolated, x, y),
                        &capture.pixel(&isolated, x, y + 240 * scale),
                    )
                    .iter()
                    .max()
                    .unwrap(),
                );
                let a = capture.pixel(&source, x, y);
                let b = capture.pixel(&source, x, y + 240 * scale);
                if y < 40 * scale {
                    neighbor_error = neighbor_error.max(*max_errors(&a, &b).iter().max().unwrap());
                }
                changed |= a != b;
            }
        }
        assert!(changed);
    }
    for (entity, layers) in stacks {
        app.world_mut()
            .entity_mut(entity)
            .insert(BackgroundGradient(layers));
    }
    let report =
        json!({"scale":scale,"neighbor_error":neighbor_error,"max_errors":max,"samples":samples});
    fs::write(
        dir.join(format!("samples-{scale}.json")),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    println!("alpha, hinted and extended maximum errors: {max:?}");
    neighbor_error <= 1 && max.into_iter().all(|e| e <= 1)
}

fn near_rim(scale: u32, sample: impl Fn(u32, u32) -> [u8; 4]) -> bool {
    use bevy::color::ColorToPacked;
    let (max, peak, holes) = peak_and_holes(240 * scale, 240 * scale, &sample);
    let s = f64::from(scale);
    let focus = [0., -39.];
    let mut passed = max > 0 && within_pixel(peak, [0., -39. * s]) && holes == 0;
    // The short transition is one logical pixel tall. Sample both columns
    // straddling its axis at every physical pixel center from rim to focus.
    for y in 80 * scale..81 * scale {
        for x in [120 * scale - 1, 120 * scale] {
            let point = [x, y].map(|v| (f64::from(v) + 0.5) / s - 120.);
            let t = ray_fraction(focus, point, [80., 40.]) as f32;
            let white = (1. - 2. * t).max(0.);
            let blue = (2. - 2. * t).clamp(0., 1.);
            let expected = Srgba::from(LinearRgba::new(white, white, blue, 1.)).to_u8_array();
            let actual = sample(x, y);
            passed &= matches_reference(&expected, &actual);
            println!("near rim {scale}x peak={peak:?} holes={holes} point={point:?} expected={expected:?} actual={actual:?}");
        }
    }
    passed
}

#[derive(Clone, Copy)]
struct ClipGeometry {
    width: u32,
    border_width: f32,
    angle: f32,
    shift: f32,
}

// The opening is convex. It contains the entire pixel precisely when
// all four pixel corners lie inside the inset rounded box.
fn inside_opening(point: Vec2, inset_half: Vec2, radius: f32, rotation: Rot2, scale: f32) -> bool {
    [
        Vec2::ONE,
        Vec2::new(1., -1.),
        Vec2::NEG_ONE,
        Vec2::new(-1., 1.),
    ]
    .into_iter()
    .all(|corner| {
        let p = point + rotation * corner * (0.5 / scale);
        let q = (p.abs() - inset_half + Vec2::splat(radius)).max(Vec2::ZERO);
        q.length_squared() <= radius * radius
    })
}

fn border_checks(app: &mut App, capture: &StoryCapture<'_>, original: &[u8]) -> bool {
    let scale = capture.scale;
    use super::radial_scene::{ClipParent, Rotated};
    let pixel = |bytes: &[u8], col: u32, x: u32, y: u32| {
        capture.pixel(bytes, col * 240 * scale + x, 480 * scale + y)
    };
    let mut passed = true;
    let mut band = 0;
    for y in 0..240 * scale {
        for x in 0..240 * scale {
            let border = pixel(original, 1, x, y);
            if border[3] == 255 {
                band += 1;
                passed &= matches_reference(&pixel(original, 0, x, y), &border);
            }
            if (60 * scale..180 * scale).contains(&x) && (100 * scale..140 * scale).contains(&y) {
                assert_eq!(border[3], 0);
            }
        }
    }
    assert!(band > 0);
    passed &= near_rim(scale, |x, y| pixel(original, 4, x, y));
    let mut reports = Vec::new();
    let crop = ClipGeometry {
        width: 110,
        border_width: 160.,
        angle: 0.,
        shift: 0.,
    };
    let mut inspect = |label: &str, bytes: &[u8], reference: &[u8], geometry: ClipGeometry| {
        let ClipGeometry {
            width,
            border_width,
            angle,
            shift,
        } = geometry;
        let mut errors = 0;
        let mut retained = 0;
        let mut spill = 0;
        let mut mask_errors = 0;
        let mut first = None;
        let mut max = [0; 4];
        let s = scale as f32;
        let parent = Rot2::degrees(-angle);
        let half_pixel = (parent.cos.abs() + parent.sin.abs()) * 0.5 / s;
        let pivot = Vec2::new(55., 120.);
        for y in 0..240 * scale {
            for x in 0..240 * scale {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / s;
                let local = parent * (p - pivot - Vec2::new(shift, 0.)) + pivot;
                let edge = (-local.x)
                    .max(local.x - width as f32)
                    .max(-local.y)
                    .max(local.y - 240.);
                let a = pixel(reference, 3, x, y);
                let b = pixel(bytes, 3, x, y);
                let mut bad = false;
                if width == 0 || edge >= half_pixel {
                    if b[3] != 0 {
                        spill += 1;
                        bad = true;
                    }
                } else if edge <= -half_pixel {
                    if a[3] != 0 {
                        retained += 1;
                    }
                    for k in 0..4 {
                        max[k] = max[k].max(a[k].abs_diff(b[k]));
                    }
                    if !matches_reference(&a, &b) {
                        errors += 1;
                        bad = true;
                    }
                }
                // Independent mask in border-local units. The furthest point of a
                // pixel is at most half its diagonal from the center.
                let half = Vec2::new(border_width * 0.5, 40.);
                let point = Rot2::degrees(-15.) * (local - Vec2::new(40. + half.x, 120.));
                let q = point.abs() - half + Vec2::splat(24.);
                let sd = q.max(Vec2::ZERO).length() + q.max_element().min(0.) - 24.;
                let margin = std::f32::consts::FRAC_1_SQRT_2 / s;
                let outside = sd > margin
                    || (sd < -14.
                        && inside_opening(
                            point,
                            half - Vec2::splat(14.),
                            10.,
                            Rot2::degrees(-15.) * parent,
                            s,
                        ));
                let solid = sd < -margin && sd > -14. + margin && edge <= -half_pixel && width > 0;
                if (outside && b[3] != 0) || (solid && b[3] != 255) {
                    mask_errors += 1;
                    bad = true;
                }
                if bad && first.is_none() {
                    first = Some(json!({"xy":[x,y],"expected":a,"actual":b,"distance":sd}));
                }
            }
        }
        let report = json!({"label":label,"width":width,"angle":angle,"translation":shift,"retained":retained,"mismatches":errors,"max_error":max,"spill":spill,"mask_errors":mask_errors,"first_failure":first});
        println!("{report}");
        reports.push(report);
        errors == 0 && spill == 0 && mask_errors == 0 && (width == 0 || retained > 0)
    };

    let set_width = |app: &mut App, width: f32| {
        let w = app.world_mut();
        w.query_filtered::<&mut Node, With<ClipParent>>()
            .single_mut(w)
            .unwrap()
            .width = px(width);
    };
    // Compare the same node at identical screen coordinates without the inner clip.
    set_width(app, 240.);
    let reference = capture.rgba8(app, None);
    passed &= inspect("initial", original, &reference, crop);
    for (aa, dx) in [(true, 0.), (false, 0.), (false, 30.), (true, 30.)] {
        let w = app.world_mut();
        let camera = w
            .query_filtered::<Entity, With<Camera>>()
            .single(w)
            .unwrap();
        w.entity_mut(camera).insert(if aa {
            UiAntiAlias::On
        } else {
            UiAntiAlias::Off
        });
        for mut border in w
            .query_filtered::<&mut BorderGradient, With<Rotated>>()
            .iter_mut(w)
        {
            if let Gradient::Radial(g) = &mut border.0[0] {
                g.focal_offset = if dx == 0. {
                    default()
                } else {
                    UiPosition::CENTER.at_px(dx, -10.)
                };
            }
        }
        set_width(app, 240.);
        frame(app);
        let full = capture.rgba8(app, None);
        set_width(app, 110.);
        let cropped = capture.rgba8(app, None);
        println!("control scale={scale} aa={aa} dx={dx}");
        passed &= inspect(&format!("aa={aa},offset={dx}"), &cropped, &full, crop);
        set_width(app, 240.);
        let w = app.world_mut();
        let scaled = w
            .query_filtered::<Entity, With<super::radial_scene::ScaledClip>>()
            .single(w)
            .unwrap();
        w.get_mut::<Node>(scaled).unwrap().width = px(55);
        let scaled_crop = capture.rgba8(app, None);
        passed &= inspect(
            &format!("scaled aa={aa},offset={dx}"),
            &scaled_crop,
            &full,
            crop,
        );
        app.world_mut().get_mut::<Node>(scaled).unwrap().width = px(120);
    }
    set_width(app, 110.);
    let world = app.world_mut();
    let camera = world
        .query_filtered::<Entity, With<Camera>>()
        .single(world)
        .unwrap();
    let parent = world
        .query_filtered::<Entity, With<ClipParent>>()
        .single(world)
        .unwrap();
    // Translate the enclosing wrapper and undo its motion on the crop.
    // Its fractional edge misses the quad, so coverage must stay identical.
    let wrapper = world.get::<ChildOf>(parent).unwrap().parent();
    let original_transform = *world.get::<UiTransform>(wrapper).unwrap();
    world.entity_mut(camera).insert(UiAntiAlias::Off);
    world.get_mut::<Node>(wrapper).unwrap().overflow = Overflow::clip();
    world.entity_mut(wrapper).insert(UiTransform {
        scale: original_transform.scale,
        ..UiTransform::from_xy(px(0.125), px(0.))
    });
    world
        .entity_mut(parent)
        .insert(UiTransform::from_xy(px(-0.25), px(0.)));
    set_width(app, 240.);
    let full = capture.rgba8(app, None);
    set_width(app, 110.);
    let cut = capture.rgba8(app, None);
    passed &= inspect("enclosing", &cut, &full, crop);
    let world = app.world_mut();
    world.get_mut::<Node>(wrapper).unwrap().overflow = Overflow::visible();
    world.entity_mut(wrapper).insert(original_transform);
    world.entity_mut(parent).insert(UiTransform::IDENTITY);

    // Check both hard coverage and the original smoothed edge cases.
    for aa in [false, true] {
        app.world_mut().entity_mut(camera).insert(if aa {
            UiAntiAlias::On
        } else {
            UiAntiAlias::Off
        });
        for (angle, shift) in [
            (0., 0.3),
            (12., 0.),
            (0., 0.125),
            (0., 0.25),
            (0., 0.375),
            (0., 0.0625),
            (0., 0.001),
            (1., 0.),
            (5., 0.),
            (10., 0.),
            (20., 0.),
            (30., 0.),
            (45., 0.),
        ] {
            let world = app.world_mut();
            world.entity_mut(parent).insert(UiTransform {
                rotation: Rot2::degrees(angle),
                ..UiTransform::from_xy(px(shift), px(0))
            });
            let cropped = capture.rgba8(app, None);
            app.world_mut().get_mut::<Node>(parent).unwrap().overflow = Overflow::visible();
            let full = capture.rgba8(app, None);
            passed &= inspect(
                &format!("transformed aa={aa}"),
                &cropped,
                &full,
                ClipGeometry {
                    angle,
                    shift,
                    ..crop
                },
            );
            app.world_mut().get_mut::<Node>(parent).unwrap().overflow = Overflow::clip();
            app.world_mut()
                .entity_mut(parent)
                .insert(UiTransform::IDENTITY);
        }
    }
    let world = app.world_mut();
    world.entity_mut(camera).insert(UiAntiAlias::Off);
    let border = world.get::<Children>(parent).unwrap()[0];
    let gradient = world.get::<BorderGradient>(border).unwrap().clone();
    for count in [1, 2] {
        app.world_mut()
            .entity_mut(border)
            .insert(BorderGradient::from(RadialGradient {
                stops: vec![Color::WHITE.into(); count],
                ..default()
            }));
        set_width(app, 240.);
        let full = capture.rgba8(app, None);
        set_width(app, 110.);
        let cut = capture.rgba8(app, None);
        passed &= inspect(&format!("solid stops={count}"), &cut, &full, crop);
    }
    app.world_mut().entity_mut(border).insert(gradient);
    app.world_mut().entity_mut(camera).insert(UiAntiAlias::On);
    set_width(app, 0.);
    let hidden = capture.rgba8(app, None);
    passed &= inspect(
        "hidden",
        &hidden,
        &reference,
        ClipGeometry { width: 0, ..crop },
    );
    let w = app.world_mut();
    for (mut node, mut border) in w
        .query_filtered::<(&mut Node, &mut BorderGradient), With<Rotated>>()
        .iter_mut(w)
    {
        node.width = px(150);
        let Gradient::Radial(g) = &mut border.0[0] else {
            unreachable!()
        };
        g.focal_offset = UiPosition::CENTER.at_px(20., 5.);
        g.stops[2].color = Color::srgb(0., 1., 0.);
    }
    frame(app);
    set_width(app, 110.);
    let reveal = capture.rgba8(app, Some("reveal"));
    set_width(app, 240.);
    let edited = capture.rgba8(app, None);
    passed &= inspect(
        "reveal",
        &reveal,
        &edited,
        ClipGeometry {
            border_width: 150.,
            ..crop
        },
    );
    assert!((0..240 * scale)
        .any(|y| (0..110 * scale).any(|x| pixel(original, 3, x, y) != pixel(&reveal, 3, x, y))));
    fs::write(
        capture.dir.join(format!("border-{scale}.json")),
        serde_json::to_vec_pretty(&reports).unwrap(),
    )
    .unwrap();
    passed
}

#[test]
#[ignore = "requires GPU"]
fn all_gradient_pipelines() {
    use bevy::ui_render::UiAntiAlias;
    use InterpolationColorSpace::*;
    let mut app = headless();
    app.finish();
    app.cleanup();
    let image = target(&mut app, 512, 512, 1.);
    let camera = app
        .world_mut()
        .spawn((Camera2d, image, IsDefaultUiCamera))
        .id();
    for (i, color_space) in [
        Oklaba, Oklcha, OklchaLong, Okhsla, OkhslaLong, Srgba, LinearRgba, Hsla, HslaLong, Hsva,
        HsvaLong,
    ]
    .into_iter()
    .enumerate()
    {
        app.world_mut().spawn((
            Node {
                width: px(32),
                height: px(32),
                top: px(36 * i as i32),
                position_type: PositionType::Absolute,
                ..default()
            },
            BackgroundGradient::from(RadialGradient {
                color_space,
                focal_offset: UiPosition::CENTER.at_px(2., 2.),
                stops: vec![Color::WHITE.into(), Color::BLACK.into()],
                ..default()
            }),
        ));
    }
    let mut ids = Vec::new();
    for aa in [UiAntiAlias::On, UiAntiAlias::Off] {
        app.world_mut().entity_mut(camera).insert(aa);
        for _ in 0..12 {
            frame(&mut app);
        }
        let world = app.sub_app(RenderApp).world();
        let cache = world.resource::<PipelineCache>();
        for item in world
            .resource::<ViewSortedRenderPhases<TransparentUi>>()
            .values()
            .flat_map(|p| p.items.values())
        {
            assert!(cache.get_render_pipeline(item.pipeline).is_some());
            assert!(!ids.contains(&item.pipeline));
            ids.push(item.pipeline);
        }
    }
    assert_eq!(ids.len(), 22);
}

#[test]
#[ignore = "requires GPU"]
fn mdn_reference() {
    use super::radial_editor::{Knob, Light};
    use bevy::{
        camera::NormalizedRenderTarget,
        picking::pointer::{Location, PointerId},
    };
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/focal/mdn");
    fs::create_dir_all(&dir).unwrap();
    for scale in [1u32, 2] {
        let mut app = headless();
        app.add_systems(Startup, super::radial_editor::setup);
        app.finish();
        app.cleanup();
        let image = target(&mut app, WIDTH * scale, HEIGHT * scale, scale as f32);
        configure_capture_camera(&mut app, image.clone(), None);
        for _ in 0..15 {
            frame(&mut app);
        }
        let capture = StoryCapture {
            image,
            scale,
            dir: &dir,
        };
        let shot = capture.rgba8(&mut app, Some("mdn"));
        let mut max = 0;
        let mut count = 0;
        for i in 0..100 * scale {
            for j in 0..100 * scale {
                let p = [
                    (i as f64 + 0.5) / scale as f64 - 50.,
                    (j as f64 + 0.5) / scale as f64 - 50.,
                ];
                if p[0].hypot(p[1]) > 49. {
                    continue;
                }
                let u = ray_fraction([-25., -25.], p, [50., 50.]);
                let expected = [
                    ((1. - u) * 255.).round() as u8,
                    0,
                    (u * 255.).round() as u8,
                    255,
                ];
                let actual = capture.pixel(&shot, 850 * scale + i, 310 * scale + j);
                max = max.max(*max_errors(&expected, &actual).iter().max().unwrap());
                count += 1;
            }
        }
        println!("MDN {scale}x {count} samples max channel error {max}");
        assert!(count > 0 && max <= 1);
        for (knob, delta, offset) in [
            (Knob::Center, Vec2::new(30., 10.), Vec2::splat(-100.)),
            (Knob::Focus, Vec2::new(10., -5.), Vec2::new(-90., -105.)),
        ] {
            let world = app.world_mut();
            let entity = world
                .query::<(Entity, &Knob)>()
                .iter(world)
                .find(|(_, k)| **k == knob)
                .unwrap()
                .0;
            world.trigger(PointerDrag {
                entity,
                pointer: Pointer::new(
                    PointerId::Mouse,
                    Location {
                        target: NormalizedRenderTarget::None {
                            width: 1280,
                            height: 720,
                        },
                        position: Vec2::ZERO,
                    },
                ),
                button: PointerButton::Primary,
                delta,
                distance: delta,
            });
            frame(&mut app);
            let world = app.world_mut();
            let light = world.query::<&Light>().single(world).unwrap();
            assert_eq!(light.center, Vec2::new(30., 10.));
            assert_eq!(light.offset, offset);
        }
        let moved = capture.rgba8(&mut app, Some("moved"));
        assert_ne!(shot, moved);
    }
}

fn peak_and_holes(
    width: u32,
    height: u32,
    sample: impl Fn(u32, u32) -> [u8; 4],
) -> (u8, [f64; 2], usize) {
    let mut max = 0;
    let mut peak = [0.; 2];
    let mut holes = 0;
    for y in 0..height {
        for x in 0..width {
            let p = sample(x, y);
            holes += usize::from(p[3] != 255);
            if p[0] > max {
                max = p[0];
                peak = [
                    x as f64 + 0.5 - width as f64 / 2.,
                    y as f64 + 0.5 - height as f64 / 2.,
                ];
            }
        }
    }
    (max, peak, holes)
}

fn placement_cases(app: &mut App, capture: &StoryCapture<'_>) -> bool {
    let scale = capture.scale;
    use super::radial_scene::{configure, Adjustable, Mode::*};
    let mut measurements = vec![];
    let mut passed = true;
    for (mode, expected) in [
        (Centered, [0., 0.]),
        (Shifted, [20., 0.]),
        (Offset, [-20., -10.]),
        (ShiftedOffset, [0., -10.]),
        (Shifted, [20., 0.]),
        (Wide, [50., 0.]),
        (Narrow, [40., 0.]),
        (Centered, [0., 0.]),
    ] {
        let w = app.world_mut();
        let mut count = 0;
        for (mut node, mut bg) in w
            .query_filtered::<(&mut Node, &mut BackgroundGradient), With<Adjustable>>()
            .iter_mut(w)
        {
            configure(&mut node, &mut bg, mode);
            count += 1;
        }
        assert_eq!(count, 2);
        let shot = capture.rgba8(app, None);
        let s = scale as f64;
        for top in [0, 480] {
            let (max, peak, _) = peak_and_holes(240 * scale, 240 * scale, |x, y| {
                capture.pixel(&shot, x, top * scale + y)
            });
            let target = expected.map(|v| v * s);
            let ok = max > 0 && within_pixel(peak, target);
            passed &= ok;
            measurements
                .push(json!({"mode":format!("{mode:?}"),"top":top,"expected":target,"actual":peak,"pass":ok}));
        }
    }
    fs::write(
        capture.dir.join(format!("placement-{scale}.json")),
        serde_json::to_vec_pretty(&measurements).unwrap(),
    )
    .unwrap();
    passed
}

fn resize_cases(app: &mut App, capture: &StoryCapture<'_>) -> bool {
    let scale = capture.scale;
    use super::radial_scene::{configure, resize_dimensions, Adjustable, Mode::*};
    let mut passed = true;
    let mut report = vec![];
    // Compare collapsed shapes separately, then never touch the gradients
    // during the two layout-only resize cycles.
    let set = |app: &mut App, mode, clear| {
        let w = app.world_mut();
        for (mut node, mut bg) in w
            .query_filtered::<(&mut Node, &mut BackgroundGradient), With<Adjustable>>()
            .iter_mut(w)
        {
            configure(&mut node, &mut bg, mode);
            if clear {
                if let Gradient::Radial(g) = &mut bg.0[0] {
                    g.focal_offset = default();
                }
            }
        }
    };
    set(app, Collapsed, false);
    let collapsed = capture.rgba8(app, None);
    set(app, Collapsed, true);
    let control = capture.rgba8(app, None);
    assert!(matches_reference(&collapsed, &control));
    set(app, Original, false);
    for cycle in 0..2 {
        for mode in [Original, Contact, Smaller, Collapsed, Original] {
            let w = app.world_mut();
            for (mut node, bg) in w
                .query_filtered::<(&mut Node, &BackgroundGradient), With<Adjustable>>()
                .iter_mut(w)
            {
                let Gradient::Radial(g) = &bg.0[0] else {
                    unreachable!()
                };
                assert_eq!(g.focal_offset, UiPosition::CENTER.at_px(24., -18.));
                let circle = matches!(g.shape, RadialGradientShape::Circle(_));
                let (width, height) = resize_dimensions(circle, mode);
                node.width = px(if mode == Collapsed { 0 } else { width });
                node.height = px(height);
            }
            let save_as = (cycle == 0 && mode == Contact).then_some("contact");
            let shot = capture.rgba8(app, save_as);
            if mode == Collapsed {
                for top in [0, 480] {
                    assert_eq!(capture.pixel(&shot, 10 * scale, (top + 10) * scale)[3], 0);
                }
                continue;
            }
            for circle in [true, false] {
                let (width, height) = resize_dimensions(circle, mode);
                let top = if circle { 0 } else { 480 * scale };
                let w = width as u32 * scale;
                let h = height as u32 * scale;
                let (max, peak, holes) =
                    peak_and_holes(w, h, |x, y| capture.pixel(&shot, x, top + y));
                let s = scale as f64;
                let length = match mode {
                    Contact => 30. * s - 0.5,
                    Smaller => {
                        if circle {
                            20. * s - 0.5
                        } else {
                            18. * s - 0.5
                        }
                    }
                    _ => 30. * s,
                };
                let expected = [0.8 * length, -0.6 * length];
                let ok = holes == 0 && within_pixel(peak, expected) && max > 0;
                if !ok {
                    println!("resize {mode:?} circle={circle} expected={expected:?} measured={peak:?} holes={holes}");
                }
                report.push(json!({"cycle":cycle,"circle":circle,"mode":format!("{mode:?}"),"expected":expected,"peak":peak,"holes":holes,"pass":ok}));
                passed &= ok;
            }
        }
    }
    fs::write(
        capture.dir.join(format!("resize-{scale}.json")),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    passed
}

#[test]
#[ignore = "requires GPU"]
fn exact_stop_opacity() {
    let (mut app, image) = transparent_target(256);
    // The odd width puts the gradient center on a pixel center. For the
    // displaced circle, the midpoint between x=30 and x=60 is exactly x=45.
    use bevy::ui::ColorStop;
    let blue = Color::srgba(0., 0., 1., 0.5);
    for (left, top, offset, stops) in [
        (
            0,
            0,
            30.,
            vec![Color::WHITE.into(), blue.into(), Color::BLACK.into()],
        ),
        (
            128,
            0,
            0.,
            vec![Color::WHITE.into(), blue.into(), Color::BLACK.into()],
        ),
        // The first interval's normalized t rounds to 1 even just past its end.
        (
            0,
            128,
            30.,
            vec![
                ColorStop::new(Color::WHITE, px(-100.)),
                ColorStop::new(blue, px(30_f32.next_down())),
                ColorStop::new(Color::BLACK, px(60.)),
            ],
        ),
    ] {
        app.world_mut().spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(left),
                top: px(top),
                width: px(121),
                height: px(121),
                ..default()
            },
            BackgroundGradient::from(RadialGradient {
                shape: RadialGradientShape::Circle(px(60)),
                focal_offset: UiPosition::CENTER.at_px(offset, 0.),
                stops,
                ..default()
            }),
        ));
    }
    let shot = warmed_rgba8(&mut app, image, None);
    for (label, x, y) in [
        ("offset", 105, 60),
        ("centered", 218, 60),
        ("past stop", 105, 188),
    ] {
        let alpha = shot[(y * 256 + x) * 4 + 3];
        println!("{label} alpha {alpha}");
        assert!(
            alpha.abs_diff(128) <= 1,
            "{label} alpha {alpha}, expected 128"
        );
    }
}

/// Large unmarked controls for human direction review, taken from the live scene.
#[test]
#[ignore = "requires GPU"]
fn lighting_references() {
    let mut app = headless();
    app.add_systems(Startup, super::radial_scene::setup);
    app.finish();
    app.cleanup();
    let image = target(&mut app, 1440, 640, 4.);
    configure_capture_camera(&mut app, image.clone(), None);
    app.add_systems(
        PostStartup,
        move |mut commands: Commands,
              mut tiles: Query<
            (&Node, Option<&BackgroundGradient>, &mut Visibility),
            Without<ChildOf>,
        >,
              oval: Single<
            &BackgroundGradient,
            (With<super::radial_scene::Adjustable>, With<ChildOf>),
        >| {
            let mut circle = None;
            for (node, bg, mut visibility) in &mut tiles {
                if node.left == px(0) && node.top == px(240) {
                    circle = bg.cloned();
                }
                *visibility = Visibility::Hidden;
            }
            for (left, width, gradient) in [(0, 160, circle.unwrap()), (160, 200, (*oval).clone())]
            {
                commands.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(left),
                        top: px(0),
                        width: px(width),
                        height: px(160),
                        ..default()
                    },
                    gradient,
                ));
            }
        },
    );
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/focal/review");
    fs::create_dir_all(&folder).unwrap();
    warmed_rgba8(&mut app, image, Some(&folder.join("lighting.png")));
}
/// Two nested squares form an octagon. Every edge cuts the full-size fill.
#[test]
#[ignore = "requires GPU"]
fn nested_clip_edges() {
    let (mut app, image) = transparent_target(160);
    let w = app.world_mut();
    let square = Node {
        position_type: PositionType::Absolute,
        width: px(100),
        height: px(100),
        overflow: Overflow::clip(),
        ..default()
    };
    let outer = w
        .spawn(Node {
            left: px(30),
            top: px(30),
            ..square.clone()
        })
        .id();
    let inner = w
        .spawn((
            ChildOf(outer),
            square,
            UiTransform::from_rotation(Rot2::degrees(45.)),
        ))
        .id();
    w.spawn((
        ChildOf(inner),
        Node {
            position_type: PositionType::Absolute,
            left: px(-30),
            top: px(-30),
            width: px(160),
            height: px(160),
            ..default()
        },
        BackgroundGradient::from(RadialGradient {
            stops: vec![Color::WHITE.into(), Color::BLACK.into()],
            focal_offset: UiPosition::CENTER.at_px(20., -10.),
            ..default()
        }),
    ));
    let shot = warmed_rgba8(&mut app, image, None);
    assert_eq!(shot.len(), 160 * 160 * 4);
    for (index, pixel) in shot.chunks_exact(4).enumerate() {
        let (x, y) = (index % 160, index / 160);
        let [dx, dy] = [x, y].map(|p| (p as f32 + 0.5 - 80.).abs());
        let inside = dx.max(dy) < 50. && dx + dy < 50. * std::f32::consts::SQRT_2;
        assert_eq!(pixel[3], if inside { 255 } else { 0 }, "at ({x},{y})");
    }
}

#[cfg(test)]
fn transparent_target(size: u32) -> (App, RenderTarget) {
    let mut app = headless();
    app.finish();
    app.cleanup();
    let image = target(&mut app, size, size, 1.);
    app.world_mut().spawn((
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
        image.clone(),
        IsDefaultUiCamera,
    ));
    (app, image)
}

#[test]
#[ignore = "requires GPU"]
fn touching_clip_edges() {
    let (mut app, image) = transparent_target(128);
    let w = app.world_mut();
    let clip = Node {
        position_type: PositionType::Absolute,
        width: px(64),
        height: px(128),
        overflow: Overflow::clip(),
        ..default()
    };
    let outer = w
        .spawn((clip.clone(), UiTransform::from_xy(px(0.5), px(0.))))
        .id();
    let inner = w
        .spawn((
            ChildOf(outer),
            Node {
                left: px(64),
                ..clip
            },
        ))
        .id();
    w.spawn((
        ChildOf(inner),
        Node {
            position_type: PositionType::Absolute,
            left: px(-64),
            width: px(128),
            height: px(128),
            ..default()
        },
        BackgroundGradient::from(RadialGradient {
            stops: vec![Color::WHITE.into(), Color::BLACK.into()],
            ..default()
        }),
    ));
    for _ in 0..15 {
        frame(&mut app);
    }
    // The outer right edge is x=64.5. At one pixel of overlap only the
    // column centered at 63.5 belongs to both half-open rectangles.
    let mut errors = 0;
    for dx in [0., 1., -1.] {
        app.world_mut()
            .entity_mut(inner)
            .insert(UiTransform::from_xy(px(dx), px(0.)));
        frame(&mut app);
        let shot = rgba8(readback(&mut app, image.clone()), None);
        assert_eq!(shot.len(), 128 * 128 * 4);
        let painted = shot.chunks_exact(4).filter(|p| p[3] != 0).count();
        println!("shift {dx} painted={painted}");
        for (index, p) in shot.chunks_exact(4).enumerate() {
            let expected = if dx == -1. && index % 128 == 63 {
                255
            } else {
                0
            };
            errors += usize::from(p[3] != expected);
        }
    }
    assert_eq!(errors, 0);
}

#[test]
#[ignore = "requires GPU"]
fn magnified_border_clip_parity() {
    check_magnified_border(false);
}

#[test]
#[ignore = "requires GPU, known shared UI antialiasing leak under magnification"]
fn magnified_border_boundaries() {
    check_magnified_border(true);
}

#[cfg(test)]
fn outside_border(point: Vec2, scale: f32) -> bool {
    // The axis-aligned 64-unit box has radius 12. Measure the minimum
    // distance between the entire pixel and the box of corner centers.
    let gap = (point.abs() - Vec2::splat(20. + 0.5 / scale)).max(Vec2::ZERO);
    gap.length_squared() > 12. * 12.
}

#[cfg(test)]
fn check_magnified_border(strict: bool) {
    let (mut app, image) = transparent_target(128);
    let parent = app
        .world_mut()
        .spawn(Node {
            width: px(64),
            height: px(128),
            ..default()
        })
        .id();
    let border = app
        .world_mut()
        .spawn((
            ChildOf(parent),
            Node {
                position_type: PositionType::Absolute,
                left: px(32),
                top: px(32),
                width: px(64),
                height: px(64),
                border: UiRect::all(px(8)),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            BorderGradient::from(RadialGradient {
                stops: vec![Color::WHITE.into(), Color::WHITE.into()],
                ..default()
            }),
        ))
        .id();
    for _ in 0..15 {
        frame(&mut app);
    }
    for scale in [1., 2.] {
        app.world_mut().get_mut::<Node>(parent).unwrap().overflow = Overflow::visible();
        app.world_mut().entity_mut(border).insert(UiTransform {
            scale: Vec2::splat(scale),
            ..UiTransform::from_xy(px(-0.25), px(0.))
        });
        frame(&mut app);
        let full = rgba8(readback(&mut app, image.clone()), None);
        app.world_mut().get_mut::<Node>(parent).unwrap().overflow = Overflow::clip();
        let cropped = rgba8(readback(&mut app, image.clone()), None);
        assert_eq!(full.len(), 128 * 128 * 4);
        assert_eq!(cropped.len(), full.len());
        let mut inner = 0;
        let mut outer = 0;
        for (index, (pixel, actual)) in full
            .chunks_exact(4)
            .zip(cropped.chunks_exact(4))
            .enumerate()
        {
            let (x, y) = (index % 128, index / 128);
            if x < 64 {
                assert!(
                    matches_reference(pixel, actual),
                    "retained ({x},{y}) at {scale}x"
                );
            } else {
                assert_eq!(actual[3], 0, "excluded ({x},{y}) at {scale}x");
            }
            let point = (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - Vec2::new(63.75, 64.)) / scale;
            if pixel[3] != 0 {
                inner += usize::from(inside_opening(
                    point,
                    Vec2::splat(24.),
                    4.,
                    Rot2::IDENTITY,
                    scale,
                ));
                outer += usize::from(outside_border(point, scale));
            }
        }
        println!("scale={scale} opening={inner} exterior={outer}");
        if strict || scale == 1. {
            assert_eq!(
                (inner, outer),
                (0, 0),
                "opening and exterior coverage at {scale}x"
            );
        }
    }
}

#[test]
#[ignore = "requires GPU"]
fn fractional_ellipse_rim_color() {
    let (mut app, image) = transparent_target(512);
    let node = app
        .world_mut()
        .spawn(Node {
            width: px(512),
            height: px(512),
            ..default()
        })
        .id();
    let center = Vec2::new(0.4765625, 0.34375);
    let unit = Vec2::new(3841., 3845.) / 128.;
    let radii = unit * 5.;
    let rim = unit * Vec2::new(3., 4.);
    let inside = Vec2::new(rim.x, rim.y.next_down());
    // Align the interior highlight with the same pixel center as the
    // contact case. Clamping both inputs would make this pixel black twice.
    let mut samples = Vec::new();
    for (offset, origin) in [
        (rim, center),
        (inside, center + (rim - inside)),
        (rim * 2., center),
    ] {
        app.world_mut()
            .entity_mut(node)
            .insert(BackgroundGradient::from(RadialGradient {
                position: UiPosition::CENTER.at_px(origin.x, origin.y),
                shape: RadialGradientShape::Ellipse(px(radii.x), px(radii.y)),
                focal_offset: UiPosition::CENTER.at_px(offset.x, offset.y),
                stops: vec![Color::WHITE.into(), Color::BLACK.into()],
                ..default()
            }));
        let shot = warmed_rgba8(&mut app, image.clone(), None);
        let index = (376 * 512 + 346) * 4;
        samples.push(<[u8; 4]>::try_from(&shot[index..index + 4]).unwrap());
    }
    println!("pixel (346, 376) at contact, one step inside and beyond: {samples:?}");
    let black = [0, 0, 0, 255];
    assert_eq!(samples, [black, [255; 4], black]);
}
