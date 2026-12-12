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
        let handle = image.clone();
        app.add_systems(
            PostStartup,
            move |mut commands: Commands,
                  mut cameras: Query<(Entity, &mut Camera, &mut RenderTarget)>| {
                let (entity, mut camera, mut output) = cameras.single_mut().unwrap();
                commands.entity(entity).insert(IsDefaultUiCamera);
                camera.clear_color = ClearColorConfig::Custom(Color::NONE);
                *output = image.clone();
            },
        );
        for _ in 0..12 {
            frame(&mut app);
        }
        let shot = readback(&mut app, handle.clone());
        let rgba = shot.try_into_dynamic().unwrap().to_rgba8();
        rgba.save(dir.join(format!("scene-{scale}.png"))).unwrap();
        let bytes = rgba.as_raw();
        let pixel = |x: usize, y: usize| {
            let i = (y * WIDTH as usize * scale as usize + x) * 4;
            <[u8; 4]>::try_from(&bytes[i..i + 4]).unwrap()
        };
        let oval = geometry(&pixel, scale as usize, 0, 2, [30., -10.], [80., 40.]);
        println!("oval {oval}");
        passed &= oval["pass"] == true;
        let border = border_checks(&mut app, handle.clone(), scale, &dir, bytes);
        passed &= placement_cases(&mut app, handle.clone(), scale, &dir);
        passed &= resize_cases(&mut app, handle, scale, &dir);
        passed &= border;
        passed &= numerical_cases(&mut app, scale, &dir);
        let mut rows = vec![oval, json!({"border":border})];
        for row in 0..2 {
            let focus = if row == 0 { [0., 0.] } else { [-20., -10.] };
            let metrics = geometry(&pixel, scale as usize, 0, row, focus, [60., 60.]);
            passed &= metrics["pass"] == true;
            println!("{metrics}");
            rows.push(metrics);
        }
        fs::write(
            dir.join(format!("measurements-{scale}.json")),
            serde_json::to_vec_pretty(&rows).unwrap(),
        )
        .unwrap();
    }
    assert!(passed, "see per-scale measurements in {}", dir.display());
}

fn readback(app: &mut App, handle: RenderTarget) -> Image {
    let (send, recv) = std::sync::mpsc::channel();
    app.world_mut()
        .spawn(Screenshot(handle))
        .observe(move |event: On<ScreenshotCaptured>| {
            send.send(event.image.clone()).unwrap();
        });
    for _ in 0..30 {
        frame(app);
        if let Ok(shot) = recv.try_recv() {
            return shot;
        }
    }
    panic!("GPU readback timed out")
}

fn geometry(
    pixel: &impl Fn(usize, usize) -> [u8; 4],
    scale: usize,
    col: usize,
    row: usize,
    focus: [f64; 2],
    r: [f64; 2],
) -> serde_json::Value {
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
            if p[2] > 0 {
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
        // The blue stop separates a white-to-blue ramp from a blue-to-black ramp.
        // Look for its minimum red + missing blue along this ray.
        let mut min = u16::MAX;
        let mut error = f64::INFINITY;
        for i in 0..=(length * 4.).ceil() as usize {
            let t = i as f64 / (length * 4.);
            let p = at(f[0] + t * d[0], f[1] + t * d[1]);
            let score = p[0] as u16 + 255 - p[2] as u16;
            if score < min {
                min = score;
                error = (t - 0.5).abs() * length;
            }
        }
        errors.push(error);
    }
    let contour = (0..2).all(|axis| {
        let lo = bounds[2 * axis] as f64;
        let hi = bounds[2 * axis + 1] as f64;
        (lo + hi).abs() <= 2. && (hi - lo - 2. * r[axis] * s).abs() <= 1.
    });
    json!({"focus":f,"peak":peak,"bounds":bounds,"midpoint_errors":errors,"holes":holes,
    "pass":best>0 && within_pixel(f,peak) && contour && holes==0 && errors.iter().all(|e|*e<=1.)})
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
    let image = change_target(app, scale);
    let source = readback(app, image.clone())
        .try_into_dynamic()
        .unwrap()
        .to_rgba8();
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
                        let actual = source
                            .get_pixel(
                                ((col * 240 + 120) as f64 * s + i) as u32,
                                (360. * s + j) as u32,
                            )
                            .0;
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
        let isolated = readback(app, image.clone())
            .try_into_dynamic()
            .unwrap()
            .to_rgba8();
        let mut changed = false;
        for y in 0..240 * scale {
            for x in 960 * scale..1200 * scale {
                neighbor_error = neighbor_error.max(
                    *max_errors(
                        &isolated.get_pixel(x, y).0,
                        &isolated.get_pixel(x, y + 240 * scale).0,
                    )
                    .iter()
                    .max()
                    .unwrap(),
                );
                let a = source.get_pixel(x, y);
                let b = source.get_pixel(x, y + 240 * scale);
                if y < 40 * scale {
                    neighbor_error =
                        neighbor_error.max(*max_errors(&a.0, &b.0).iter().max().unwrap());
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

fn border_checks(
    app: &mut App,
    image: RenderTarget,
    scale: u32,
    dir: &Path,
    original: &[u8],
) -> bool {
    use super::radial_scene::{ClipParent, Rotated};
    let pixel = |bytes: &[u8], col: u32, x: u32, y: u32| {
        let i = (((480 * scale + y) * WIDTH * scale + col * 240 * scale + x) * 4) as usize;
        <[u8; 4]>::try_from(&bytes[i..i + 4]).unwrap()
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
            assert_eq!(pixel(original, 4, x, y)[3], 255);
        }
    }
    assert!(band > 0);
    let inspect = |bytes: &[u8], reference: &[u8], width: u32| {
        let mut errors = 0;
        let mut retained = 0;
        let mut spill = 0;
        for y in 0..240 * scale {
            for x in 0..240 * scale {
                let a = pixel(reference, 3, x, y);
                let b = pixel(bytes, 3, x, y);
                if x < width * scale {
                    if a[3] != 0 {
                        retained += 1;
                    }
                    if !matches_reference(&a, &b) {
                        if errors < 8 {
                            println!("clip mismatch {x} {y} {a:?} {b:?}");
                        }
                        errors += 1;
                    }
                } else if b[3] != 0 {
                    spill += 1;
                }
            }
        }
        println!("clip width {width}, retained {retained}, errors {errors}, spill {spill}");
        errors == 0 && spill == 0 && (width == 0 || retained > 0)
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
    let reference = readback(app, image.clone())
        .try_into_dynamic()
        .unwrap()
        .to_rgba8();
    passed &= inspect(original, &reference, 110);
    for (aa, dx) in [(true, 0.), (false, 0.), (false, 30.), (true, 30.)] {
        let w = app.world_mut();
        let camera = w
            .query_filtered::<Entity, With<Camera>>()
            .single(w)
            .unwrap();
        use bevy::ui_render::UiAntiAlias;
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
        let full = readback(app, image.clone())
            .try_into_dynamic()
            .unwrap()
            .to_rgba8();
        set_width(app, 110.);
        let cropped = readback(app, image.clone())
            .try_into_dynamic()
            .unwrap()
            .to_rgba8();
        println!("control scale={scale} aa={aa} dx={dx}");
        passed &= inspect(&cropped, &full, 110);
    }
    set_width(app, 0.);
    let hidden = readback(app, image.clone())
        .try_into_dynamic()
        .unwrap()
        .to_rgba8();
    passed &= inspect(&hidden, &reference, 0);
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
    let reveal = readback(app, image.clone())
        .try_into_dynamic()
        .unwrap()
        .to_rgba8();
    reveal
        .save(dir.join(format!("reveal-{scale}.png")))
        .unwrap();
    set_width(app, 240.);
    let edited = readback(app, image).try_into_dynamic().unwrap().to_rgba8();
    passed &= inspect(&reveal, &edited, 110);
    assert!((0..240 * scale)
        .any(|y| (0..110 * scale).any(|x| pixel(original, 3, x, y) != pixel(&reveal, 3, x, y))));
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
        let view = image.clone();
        app.add_systems(
            PostStartup,
            move |mut commands: Commands, mut cameras: Query<(Entity, &mut RenderTarget)>| {
                let (entity, mut output) = cameras.single_mut().unwrap();
                commands.entity(entity).insert(IsDefaultUiCamera);
                *output = view.clone();
            },
        );
        for _ in 0..15 {
            frame(&mut app);
        }
        let shot = readback(&mut app, image.clone())
            .try_into_dynamic()
            .unwrap()
            .to_rgba8();
        shot.save(dir.join(format!("mdn-{scale}.png"))).unwrap();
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
                let actual = shot.get_pixel(850 * scale + i, 310 * scale + j).0;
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
        let moved = readback(&mut app, image)
            .try_into_dynamic()
            .unwrap()
            .to_rgba8();
        assert_ne!(shot, moved);
        moved.save(dir.join(format!("moved-{scale}.png"))).unwrap();
    }
}

fn placement_cases(app: &mut App, image: RenderTarget, scale: u32, dir: &Path) -> bool {
    use super::radial_scene::{configure, Adjustable};
    let mut measurements = vec![];
    let mut passed = true;
    for (mode, expected) in [
        (0, [0., 0.]),
        (1, [20., 0.]),
        (2, [-20., -10.]),
        (3, [0., -10.]),
        (1, [20., 0.]),
        (4, [50., 0.]),
        (5, [40., 0.]),
        (0, [0., 0.]),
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
        let shot = readback(app, image.clone())
            .try_into_dynamic()
            .unwrap()
            .to_rgba8();
        let s = scale as f64;
        for top in [0, 480] {
            let mut max = 0;
            let mut peak = [0.; 2];
            for y in 0..240 * scale {
                for x in 0..240 * scale {
                    let p = shot.get_pixel(x, top * scale + y);
                    if p[0] > max {
                        max = p[0];
                        peak = [x as f64 + 0.5 - 120. * s, y as f64 + 0.5 - 120. * s];
                    }
                }
            }
            let target = expected.map(|v| v * s);
            let ok = max > 0 && within_pixel(peak, target);
            passed &= ok;
            measurements
                .push(json!({"mode":mode,"top":top,"expected":target,"actual":peak,"pass":ok}));
        }
    }
    fs::write(
        dir.join(format!("placement-{scale}.json")),
        serde_json::to_vec_pretty(&measurements).unwrap(),
    )
    .unwrap();
    passed
}

fn resize_cases(app: &mut App, image: RenderTarget, scale: u32, dir: &Path) -> bool {
    use super::radial_scene::{configure, resize_dimensions, Adjustable};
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
    set(app, 9, false);
    let collapsed = readback(app, image.clone())
        .try_into_dynamic()
        .unwrap()
        .to_rgba8();
    set(app, 9, true);
    let control = readback(app, image.clone())
        .try_into_dynamic()
        .unwrap()
        .to_rgba8();
    assert!(matches_reference(collapsed.as_raw(), control.as_raw()));
    set(app, 6, false);
    for cycle in 0..2 {
        for mode in [6, 7, 8, 9, 6] {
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
                node.width = px(if mode == 9 { 0 } else { width });
                node.height = px(height);
            }
            let shot = readback(app, image.clone())
                .try_into_dynamic()
                .unwrap()
                .to_rgba8();
            if cycle == 0 && mode == 7 {
                shot.save(dir.join(format!("contact-{scale}.png"))).unwrap();
            }
            if mode == 9 {
                for top in [0, 480] {
                    assert_eq!(shot.get_pixel(10 * scale, (top + 10) * scale)[3], 0);
                }
                continue;
            }
            for circle in [true, false] {
                let (width, height) = resize_dimensions(circle, mode);
                let top = if circle { 0 } else { 480 * scale };
                let w = width as u32 * scale;
                let h = height as u32 * scale;
                let mut max = 0;
                let mut peak = [0.; 2];
                let mut holes = 0;
                for y in 0..h {
                    for x in 0..w {
                        let p = shot.get_pixel(x, top + y);
                        if p[3] != 255 {
                            holes += 1;
                        }
                        if p[0] > max {
                            max = p[0];
                            peak = [
                                x as f64 + 0.5 - w as f64 / 2.,
                                y as f64 + 0.5 - h as f64 / 2.,
                            ];
                        }
                    }
                }
                let s = scale as f64;
                let length = match mode {
                    7 => 30. * s - 0.5,
                    8 => {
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
                    println!("resize {mode} circle={circle} expected={expected:?} measured={peak:?} holes={holes}");
                }
                report.push(json!({"cycle":cycle,"circle":circle,"mode":mode,"expected":expected,"peak":peak,"holes":holes,"pass":ok}));
                passed &= ok;
            }
        }
    }
    fs::write(
        dir.join(format!("resize-{scale}.json")),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    passed
}
