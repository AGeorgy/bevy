//! Single-view offscreen trials. One fresh process per repeat.
use super::args::{self, Bench, Case};
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        pipelined_rendering::PipelinedRenderingPlugin,
        render_resource::{PipelineCache, PollType, TextureFormat, TextureUsages},
        renderer::{RenderAdapterInfo, RenderDevice},
        RenderApp, RenderPlugin,
    },
    window::ExitCondition,
    winit::WinitPlugin,
};
use serde_json::{json, Value};
use std::{
    path::Path,
    process::Command,
    sync::{mpsc, Arc, Mutex},
    time::{Duration, Instant},
};
#[path = "report.rs"]
mod report;
#[path = "timing.rs"]
mod timing;
use timing::{Clock, Phase};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Resource, Default)]
struct Layout(Option<Instant>, u64);
fn command(name: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(name).args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}
fn save(path: &Path, record: &Value) -> Result<()> {
    args::write_new(path, &serde_json::to_vec(record)?)?;
    Ok(())
}
pub fn compare_files(paths: &[String]) -> Result<()> {
    let rows = paths
        .iter()
        .map(|p| -> Result<Value> { Ok(serde_json::from_slice(&std::fs::read(p)?)?) })
        .collect::<Result<Vec<_>>>()?;
    if rows.len() != 6 {
        return Err("Expected three alternating stock and candidate pairs".into());
    }
    let matched = rows[0]["case"]
        .as_str()
        .is_some_and(|s| matches!(Case::parse(s, false), Ok(Case::Matched(1..=6))))
        && rows.iter().enumerate().all(|(i, r)| {
            r["variant"] == ["stock", "untuned"][i % 2]
                && r["repeat"] == i / 2 + 1
                && [
                    "case",
                    "device",
                    "dimensions",
                    "version",
                    "build",
                    "revision",
                    "requested",
                ]
                .iter()
                .all(|&k| !r[k].is_null() && r[k] == rows[0][k])
                && r["session"]["source_sha256"].is_string()
                && r["session"]["source_sha256"] == rows[0]["session"]["source_sha256"]
                && r["binary"].is_string()
                && r["binary"] == rows[i % 2]["binary"]
        });
    for key in ["median_ms", "p95_ms"] {
        let runs = |offset| {
            rows.iter()
                .skip(offset)
                .step_by(2)
                .filter_map(|r| {
                    let samples = r["samples"].as_array()?;
                    if !report::valid(
                        r["outcome"].as_str()?,
                        r["independent"].as_bool()?,
                        r["requested"].as_u64()? as usize,
                        r["actual"].as_u64()? as usize,
                        samples.len(),
                    ) || r["stable"] != true
                        || r["diagnostic"] != false
                        || r["timing"]["frames"].as_u64()? as usize != samples.len()
                        || !report::complete_window(
                            &samples
                                .iter()
                                .map(|x| Some([x[0].as_f64()?, x[1].as_f64()?]))
                                .collect::<Option<Vec<_>>>()?,
                        )
                    {
                        return None;
                    }
                    let stats = report::summary(
                        &samples
                            .iter()
                            .map(|s| s[1].as_f64())
                            .collect::<Option<Vec<_>>>()?,
                    )?;
                    let value = if key == "median_ms" {
                        stats.median
                    } else {
                        stats.p95
                    };
                    Some((r["repeat"].as_u64()? as u8, value))
                })
                .collect::<Vec<_>>()
        };
        println!("{key} {:?}", report::compare(&runs(0), &runs(1), matched));
    }
    Ok(())
}

#[path = "comparisons.rs"]
#[allow(
    dead_code,
    reason = "Only the candidate binary exposes the schedule command"
)]
pub mod comparisons;
pub struct TileObservation {
    pub side: u32,
    pub cells: usize,
    pub empty: Option<(usize, usize)>,
    pub detail: Option<[usize; 5]>,
    pub reductions: Option<[usize; 5]>,
    pub pan_zoom: Option<[usize; 6]>,
    pub patterns: Option<[usize; 6]>,
    pub compact: Option<[usize; 4]>,
    pub selector: Option<&'static str>,
    pub array: Option<(usize, usize, f32)>,
    pub upload_bytes: u64,
    pub changes: Option<(usize, usize)>,
    pub edits: Option<usize>,
    pub kinds: Option<[bool; 5]>,
    pub reuse: Option<[usize; 4]>,
    pub memberships: usize,
    pub unrestricted: usize,
    pub bands: usize,
    pub entries: usize,
    pub bytes: usize,
    pub build_ns: u64,
}

pub struct Observation {
    pub tiles: Option<TileObservation>,
    pub count: usize,
    pub mode: Option<(&'static str, Option<&'static str>, usize, usize)>,
}

#[test]
fn folded_arrays_do_not_require_tile_rejection() {
    let active = [0, 1, 0, 0, 0, 1];
    let fallback = [0, 0, 0, 0, 0, 2];
    assert!(patterns_active(&[active], 1));
    assert!(!patterns_active(&[active], 2));
    assert!(!patterns_active(&[active, fallback], 2));
    assert!(!patterns_active(&[], 0));
}

// Each field can span the whole screen. Folding still avoids copy evaluations.
fn patterns_active(counts: &[[usize; 6]], frames: usize) -> bool {
    frames > 0 && counts.len() == frames && counts.iter().all(|c| c[..5].iter().any(|&v| v > 0))
}

pub fn run<T>(
    input: &Bench,
    variant: &str,
    expected: usize,
    setup: impl FnOnce(&mut App, RenderTarget, bool) -> std::result::Result<T, &'static str>,
    mut advance: impl FnMut(&mut World, &T, f64) -> std::result::Result<(), &'static str>,
    count: impl Fn(&mut App, &T) -> Observation,
    profile: impl Fn(&App) -> Value,
) -> Result<()> {
    let diagnostic = std::env::var_os("SDF_O01").is_some();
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
    .insert_resource(ClearColor(Color::linear_rgb(0.03, 0.03, 0.03)));
    if diagnostic {
        app.init_resource::<Layout>().add_systems(
            PostUpdate,
            (
                (|mut l: ResMut<Layout>| l.0 = Some(Instant::now()))
                    .before(bevy::ui::UiSystems::Layout),
                (|mut l: ResMut<Layout>| l.1 = l.0.unwrap().elapsed().as_nanos() as u64)
                    .after(bevy::ui::UiSystems::Layout),
            ),
        );
    }
    let [w, h] = input.size;
    let mut image = Image::new_target_texture(w, h, TextureFormat::Rgba8Unorm, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    let scene = setup(&mut app, RenderTarget::Image(handle.into()), diagnostic)?;
    app.finish();
    app.cleanup();
    let device = app.world().resource::<RenderDevice>().clone();
    let info = app.world().resource::<RenderAdapterInfo>();
    let binary = std::env::current_exe()?;
    let digest = command(
        "shasum",
        &["-a", "256", binary.to_str().ok_or("Invalid binary path")?],
    );
    let env = |name| std::env::var(name).ok();
    let metadata = env("SDF_SESSION")
        .map(|s| serde_json::from_str::<Value>(&s))
        .transpose()?
        .unwrap_or(Value::Null);
    let mut clock = if input.screen {
        Clock::screen()
    } else {
        Clock::default()
    };
    let stall = Duration::from_secs(clock.timeout());
    let mut record = json!({
        "protocol":if input.screen{"screen-v1"}else{"bench-v1"},
        "version":1,"case":input.id,"variant":variant,"repeat":input.repeat,"dimensions":input.size,
        "device":{"gpu":info.name,"backend":format!("{:?}",info.backend),"model":command("sysctl",&["-n","hw.model"]),"os":command("sw_vers",&[]),"display_hz":metadata["display_hz"]},
        "revision":command("git",&["rev-parse","HEAD"]),"binary":digest,"session":metadata,
        "build":{"debug":cfg!(debug_assertions),"runtime_rustc":command("rustc",&["-Vv"]),"format":"Rgba8Unorm","msaa":false,"edge_aa":true,"pixels_per_unit":1,"seed":42,"pipelined":false,"target":"offscreen","sync":"poll Wait after update"},
        "thermal_before":command("pmset",&["-g","therm"]),
        "missing":{"display_hz":"not reported by system_profiler","gpu_ns":"timestamp queries not enabled","memory_traffic":"only encoded upload payload available","evaluations":"no fragment counter","blend":"fused with field evaluation","dirty_area":"no dirty region tracking","binning":"no binning in direct control"},
        "requested":expected,"actual":null,"independent":true,"timing":null,"profile":null,
        "scene":format!("{:?}",input.case),"phases":{"warmup_s":clock.warmup(),"sample_s":clock.interval(),"stall_s":clock.timeout(),"period_s":10},
        "samples":[], "stable":false,"outcome":"pending","diagnostic":diagnostic
    });
    let repetition = args::RepeatGrid::parse(&input.id);
    if repetition.is_some() || matches!(input.id.as_str(), "lod-10000" | "pan-zoom" | "patterns") {
        record["phases"]["period_s"] = json!(3);
    }
    if input.id == "lod-10000" {
        record["complexity"] = json!({"top_level":10000,"per_category":2000,"boolean_operands":8000,"input_primitives":16000,
            "display_policy":"physical pixels","field_evaluations":null,"solver_iterations":null,"hardware_traffic":null});
    }
    if !cfg!(debug_assertions)
        || !cfg!(target_os = "macos")
        || format!("{:?}", info.backend) != "Metal"
    {
        record["outcome"] = json!("unsupported");
        return save(&input.path, &record);
    }
    // A blocked driver call cannot be relied on to observe a poll timeout.
    let samples = Arc::new(Mutex::new(Vec::<[f64; 2]>::new()));
    let (tx, rx) = mpsc::channel::<Instant>();
    let start = Instant::now();
    let watchdog = {
        let mut timeout = record.clone();
        let data = samples.clone();
        let path = input.path.clone();
        std::thread::spawn(move || {
            let mut last = start;
            loop {
                match rx.recv_timeout(stall.saturating_sub(last.elapsed())) {
                    Ok(t) => last = t,
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        timeout["outcome"] = json!("timeout");
                        timeout["samples"] = json!(*data.lock().unwrap());
                        save(&path, &timeout).expect("Write stalled attempt");
                        std::process::exit(124);
                    }
                }
            }
        })
    };

    let mut pending = 0;
    let mut actual = 0;
    let mut executed = None;
    let mut fallback = None;
    let mut rejected = 0u64;
    let mut bounded = 0u64;
    let mut tile_samples = Vec::new();
    let run = (|| -> Result<&str> {
        loop {
            let begin = Instant::now();
            let phase = clock.phase(begin.duration_since(start).as_secs_f64());
            let t = match phase {
                Phase::Ready => -(clock.warmup() as f64),
                Phase::Warmup(t) | Phase::Sample(t) => t,
                Phase::Done => return Ok("complete"),
            };
            advance(app.world_mut(), &scene, t)?;
            let updated = Instant::now();
            app.update();
            let submitted = Instant::now();
            device.wgpu_device().poll(PollType::Wait {
                submission_index: None,
                timeout: None,
            })?;
            let end = Instant::now();
            let now = end.duration_since(start).as_secs_f64();
            if clock.stalled(now) {
                return Ok("timeout");
            }

            let observation = count(&mut app, &scene);
            actual = observation.count;
            let cache = app.sub_app(RenderApp).world().resource::<PipelineCache>();
            let ready = actual == expected && cache.waiting_pipelines().next().is_none();
            if cache.waiting_pipelines().next().is_none()
                && cache.pipelines().any(|p| {
                    matches!(
                        p.state,
                        bevy::render::render_resource::CachedPipelineState::Err(_)
                    )
                })
            {
                return Err("Pipeline compilation failed".into());
            }
            if phase == Phase::Ready && !ready {
                pending += 1;
                if pending == 120 {
                    return Err(format!("No ready scene after 120 updates, {actual}/{expected} entries, {} waiting pipelines",cache.waiting_pipelines().count()).into());
                }
                if diagnostic {
                    profile(&app);
                }
                continue;
            }
            if !ready {
                return Err("Lost entries or pending pipeline".into());
            }
            tx.send(end)?;
            clock.complete(now);
            if diagnostic && phase == Phase::Ready {
                profile(&app);
                continue;
            }
            if (diagnostic || matches!(phase, Phase::Sample(_)))
                && let Some((name, reason, n, guards)) = observation.mode
            {
                executed = Some(name);
                fallback = fallback.or(reason);
                rejected += n as u64;
                bounded += guards as u64;
                if let Some(tiles) = observation.tiles {
                    tile_samples.push(tiles);
                }
            }
            if diagnostic {
                record["profile"] = json!({"t":t,"advance_ns":updated.duration_since(begin).as_nanos(),"layout_window_ns":app.world().resource::<Layout>().1,
                "app_update_ns":submitted.duration_since(updated).as_nanos(),"completion_wait_ns":end.duration_since(submitted).as_nanos(),"renderer":profile(&app)});
                return Ok("profiled");
            }
            if let Phase::Sample(t) = phase {
                samples
                    .lock()
                    .unwrap()
                    .push([t, end.duration_since(begin).as_secs_f64() * 1000.]);
            }
        }
    })();
    drop(tx);
    watchdog.join().unwrap();
    let samples = samples.lock().unwrap();
    record["samples"] = json!(*samples);
    record["actual"] = json!(actual);
    record["outcome"] = json!(run.as_ref().copied().unwrap_or("failed"));
    if let Err(e) = &run {
        record["failure"] = json!(e.to_string());
    }
    if report::valid(
        record["outcome"].as_str().unwrap(),
        true,
        expected,
        actual,
        samples.len(),
    ) {
        let stats = report::summary(&samples.iter().map(|x| x[1]).collect::<Vec<_>>())
            .ok_or("Invalid samples")?;
        record["timing"] = json!({"median_ms":stats.median,"p95_ms":stats.p95,"in_budget":stats.in_budget,"frames":stats.count,"within_60hz":stats.passes()});
        if input.screen {
            record["outcome"] = json!("screened");
            record["timing"]
                .as_object_mut()
                .unwrap()
                .remove("within_60hz");
        }
        record["thermal_after"] = json!(command("pmset", &["-g", "therm"]));
        record["stable"] = json!(
            !input.screen
                && record["thermal_after"] == record["thermal_before"]
                && record["thermal_after"]
                    .as_str()
                    .is_some_and(|s| s.contains("No thermal warning")
                        && s.contains("No performance warning"))
                && report::complete_window(&samples)
        );
        if matches!(input.case, Case::Stress { .. } | Case::Diagnostic(_)) {
            record["visible_min_max"] = json!([actual, actual]);
        }
    }
    if let Some(name) = executed {
        let mut active = (rejected > 0 || bounded > 0) && fallback.is_none() && name == variant;
        let persistent = variant.starts_with("o11-")
            || matches!(variant, "o09-layer" | "o09-tiles" | "o10-membership");
        let compact = variant.starts_with("fx-")
            || variant.starts_with("o12-")
            || matches!(variant, "o13-patterns" | "o13-compact")
            || persistent
            || variant.starts_with("o05-")
            || matches!(variant, "o06-tiled" | "o07-empty" | "o08-dirty");
        if variant.starts_with("o04-") || compact {
            let frame_count = if diagnostic { 1 } else { samples.len() };
            active &= tile_samples
                .iter()
                .any(|t| t.memberships < t.entries * t.cells)
                && tile_samples.len() == frame_count;
            if (persistent || variant == "o08-dirty") && input.id != "lod-10000" {
                let changes: Vec<_> = tile_samples.iter().filter_map(|t| t.changes).collect();
                active = fallback.is_none()
                    && name == variant
                    && changes.len() == frame_count
                    && tile_samples
                        .iter()
                        .any(|t| t.changes.is_some_and(|(_, dirty)| dirty < t.cells));
                if tile_samples.iter().all(|t| t.edits.is_some()) {
                    record["membership_edits"] = json!(tile_samples
                        .iter()
                        .filter_map(|t| t.edits)
                        .collect::<Vec<_>>());
                }
                if variant == "o10-membership" || variant.starts_with("o11-") {
                    record["change_kinds"] = json!(tile_samples
                        .iter()
                        .filter_map(|t| t.kinds)
                        .collect::<Vec<_>>());
                }
                record["incremental"] = json!({
                    "changed_instructions":changes.iter().map(|t|t.0).collect::<Vec<_>>(),
                    "dirty_tiles":changes.iter().map(|t|t.1).collect::<Vec<_>>()
                });
            }
            if persistent || matches!(variant, "o07-empty" | "o08-dirty") {
                let empty: Vec<_> = tile_samples.iter().filter_map(|t| t.empty).collect();
                if variant == "o07-empty" {
                    active &=
                        empty.len() == frame_count && empty.iter().any(|&(cells, _)| cells > 0);
                }
                record["early_exit"] = json!({
                    "empty_cells":empty.iter().map(|t|t.0).collect::<Vec<_>>(),
                    "eligible_pixels":empty.iter().map(|t|t.1).collect::<Vec<_>>(),
                    "avoided_fragment_launches":0,
                    "additional_field_evaluations_saved_vs_o06":0
                });
            }
            if persistent && input.id != "lod-10000" {
                let reuse: Vec<_> = tile_samples.iter().filter_map(|t| t.reuse).collect();
                active &= reuse.len() == frame_count && reuse.iter().any(|r| r[3] > 0);
                if let Some(first) = reuse.first() {
                    record["cache"] = json!({
                        "layer_bytes":first[0],
                        "misses":reuse.iter().map(|r|r[1]).collect::<Vec<_>>(),
                        "invalidated":reuse.iter().map(|r|r[2]).collect::<Vec<_>>(),
                        "saved_pixels":reuse.iter().map(|r|r[3]).collect::<Vec<_>>()
                    });
                }
            }
            if let Some(grid) = repetition {
                // A single repeated field occupies every tile. Zero skipped tiles
                // still exercises the explicit placement loop and both alternatives.
                let count = (grid.columns * grid.rows) as usize;
                active = name == variant
                    && fallback.is_none()
                    && frame_count > 0
                    && tile_samples.len() == frame_count
                    && tile_samples.iter().all(|t| {
                        let representation = match (variant, t.compact) {
                            ("o13-compact", Some([1, 0, bytes, 0])) => bytes > 0,
                            ("o06-tiled" | "o13-patterns", Some([0, 0, 0, n])) => n == count,
                            _ => false,
                        };
                        let dots = usize::from(variant != "o06-tiled");
                        t.selector == Some(variant)
                            && representation
                            && t.patterns.unwrap_or_default() == [0, dots, 0, 0, 0, 0]
                            && t.entries == 1
                            && t.memberships == t.cells
                            && t.array.is_some_and(|(authored, visible, _)| {
                                authored == count && visible == count
                            })
                    });
                record["array"] = json!({
                    "authored":count,
                    "fixed_scale":grid.fixed,
                    "placements":tile_samples.iter().map(|t|t.array).collect::<Vec<_>>(),
                    "storage":tile_samples.iter().map(|t|t.compact).collect::<Vec<_>>(),
                    "selectors":tile_samples.iter().map(|t|t.selector).collect::<Vec<_>>(),
                });
                record["patterns"] = json!(tile_samples
                    .iter()
                    .map(|t| t.patterns.unwrap_or_default())
                    .collect::<Vec<_>>());
            } else if variant == "o13-patterns" {
                let counts: Vec<_> = tile_samples.iter().filter_map(|t| t.patterns).collect();
                active =
                    name == variant && fallback.is_none() && patterns_active(&counts, frame_count);
                record["patterns"] = json!(counts);
            }
            if variant.starts_with("o12-") {
                let counts: Vec<_> = tile_samples.iter().filter_map(|t| t.pan_zoom).collect();
                let pixels = input.size[0] as usize * input.size[1] as usize;
                active &= counts.len() == frame_count
                    && counts.iter().all(|c| c[0] + c[1] == pixels)
                    && counts.iter().any(|c| c[2] > 0)
                    && (variant == "o12-shift"
                        || (counts.iter().any(|c| c[3] > 0) && counts.iter().any(|c| c[4] > 0)))
                    && (variant != "o12-world" || counts.iter().any(|c| c[5] > 0));
                // RGBA32Float source and destination, plus a prior level for world reuse.
                let surfaces = if variant == "o12-world" { 3 } else { 2 };
                record["pan_zoom"] = json!({"pixels":counts, "max_layer_bytes":pixels*16*surfaces});
            }
            if variant.starts_with("fx-") {
                let counts: Vec<_> = tile_samples.iter().filter_map(|t| t.reductions).collect();
                let geometry = matches!(variant, "fx-geometry" | "fx-both");
                let effects = matches!(variant, "fx-effects" | "fx-both");
                active = active
                    && counts.len() == frame_count
                    && frame_count > 0
                    && counts.iter().all(|c| {
                        c[2] == expected
                            && c[0] == usize::from(geometry) * expected
                            && c[1] == usize::from(effects) * expected
                    });
                record["fixed"] = json!({"counts":counts,"layers":expected,"width":128,"height":128,"bytes":expected*128*128*8,"scale":if input.id=="cards-half"{0.5}else{1.0}});
            }
            if variant.starts_with("o11-") {
                let levels: Vec<_> = tile_samples.iter().filter_map(|t| t.detail).collect();
                active = fallback.is_none()
                    && name == variant
                    && levels.len() == frame_count
                    && levels.iter().any(|l| l[1..].iter().sum::<usize>() > 0);
                record["detail_counts"] = json!(levels);
                if variant == "o11-extended" {
                    record["reductions"] = json!(tile_samples
                        .iter()
                        .filter_map(|t| t.reductions)
                        .collect::<Vec<_>>());
                }
            }
            if let Some(first) = tile_samples.first() {
                let storage = if compact { "list_bytes" } else { "mask_bytes" };
                record["tiles"] = json!({"side":first.side,"cells":first.cells,"frames":tile_samples.len(),
                    "upload_bytes":tile_samples.iter().map(|t|t.upload_bytes).collect::<Vec<_>>(),
                    "entries":tile_samples.iter().map(|t|t.entries).collect::<Vec<_>>(),
                    "memberships":tile_samples.iter().map(|t|t.memberships).collect::<Vec<_>>(),
                    "bands":tile_samples.iter().map(|t|t.bands).collect::<Vec<_>>(),
                    "unrestricted":tile_samples.iter().map(|t|t.unrestricted).collect::<Vec<_>>(),
                    (storage):tile_samples.iter().map(|t|t.bytes).collect::<Vec<_>>(),
                    "build_ns":tile_samples.iter().map(|t|t.build_ns).collect::<Vec<_>>()});
            }
        }
        record["experiment"] = json!({"actual":name,"fallback":fallback,"rejected_total":rejected,"bounded_total":bounded,"engaged":active,
            "eligible_for_pairing":comparisons::eligible(active,name==variant,record["outcome"]=="complete" && record["stable"]==true)});
    }
    save(&input.path, &record)?;
    run.map(|_| ())
}
