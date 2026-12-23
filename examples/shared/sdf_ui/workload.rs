//! Scene construction shared by both examples, isolated from the gallery.
use bevy::math::ops::sin;
use bevy::{
    camera::RenderTarget,
    math::Affine2,
    prelude::*,
    render::RenderApp,
    sdf::Shape,
    sdf_ui_render::{diagnostics::Experiment, SdfSubmission, SdfUiCamera},
    window::{MonitorSelection, PresentMode, WindowMode, WindowResolution},
};
#[path = "args.rs"]
pub(super) mod args;
#[path = "diagnostics.rs"]
mod diagnostics;
#[path = "draw.rs"]
mod draw;
#[path = "fixtures.rs"]
mod fixtures;
#[path = "matched.rs"]
mod matched;
#[path = "offscreen.rs"]
mod offscreen;
#[path = "pan_zoom.rs"]
pub mod pan_zoom;
#[path = "patterns.rs"]
mod patterns;
#[path = "scripts.rs"]
mod scripts;
#[path = "verify.rs"]
mod verify;
use args::{Case, Controls, Request, DISTRIBUTIONS};

fn items(case: &Case, size: [u32; 2], frame: u32) -> fixtures::Result<Vec<fixtures::Item>> {
    match case {
        Case::Stress {
            count,
            distribution,
            animated,
        } => fixtures::stress(*count, *distribution, *animated, size, frame),
        Case::Diagnostic(id) => diagnostics::scene(id, size, frame),
        Case::Script(id) if id == "pan-zoom" && size == pan_zoom::SIZE => {
            pan_zoom::items(pan_zoom::step(f64::from(frame) / 60.))
        }
        Case::Script(id) => scripts::scene(id, size, frame),
        Case::Matched(_) => Err("Use the shared comparison description"),
    }
}

fn root(world: &mut World, camera: Entity) -> Entity {
    world
        .spawn((
            UiTargetCamera(camera),
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
        ))
        .id()
}

fn capture(
    variant: Experiment,
    case: &Case,
    size: [u32; 2],
    frame: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let receipt = SdfSubmission::default();
    enum Scene {
        Array(args::RepeatGrid),
        Check(String),
        Patterns,
        Layers,
        Matched(matched::Stimulus),
        Items(Vec<fixtures::Item>),
    }
    let mask = matches!(case, Case::Matched(_)) && std::env::var_os("SDF_COVERAGE").is_some();
    let expected;
    let compact = variant.requested() == "o13-compact";
    let input = if let Case::Script(id) = case
        && id.starts_with("repeat-")
    {
        if size != [1920, 1080] {
            return Err("Repetition fixtures require Full HD".into());
        }
        if let Some(array) = args::RepeatGrid::parse(id) {
            if frame > 8 {
                return Err("Use repetition phase 0..8".into());
            }
            expected = 1;
            Scene::Array(array)
        } else {
            expected = if id == "repeat-extra" { 5 } else { 1 };
            Scene::Check(id.clone())
        }
    } else if matches!(case,Case::Script(id) if id=="patterns") {
        if size != [1920, 1080] {
            return Err("Pattern replay requires Full HD".into());
        }
        expected = patterns::COUNT;
        Scene::Patterns
    } else if matches!(case,Case::Script(id) if id=="tile-layers") {
        expected = 3;
        Scene::Layers
    } else if let Case::Matched(id) = case {
        let mut data = matched::stimulus(*id, size, frame)?;
        if mask {
            data.coverage_only();
        }
        expected = data.items.len();
        Scene::Matched(data)
    } else {
        let data = items(case, size, frame)?;
        expected = data.len();
        Scene::Items(data)
    };
    offscreen::capture(
        size,
        mask,
        variant.requested() != "untuned",
        |app, target: RenderTarget| {
            if variant.requested() != "untuned" {
                app.sub_app_mut(RenderApp).insert_resource(variant);
            }
            app.sub_app_mut(RenderApp).insert_resource(receipt.clone());
            if std::env::var_os("SDF_BOUNDED_CAPTURE").is_some()
                && matches!(case, Case::Stress { .. } | Case::Diagnostic(_))
            {
                app.sub_app_mut(RenderApp)
                    .insert_resource(bevy::sdf_ui_render::diagnostics::IsolatedTrial);
            }
            let world = app.world_mut();
            let camera = world.spawn((SdfUiCamera, target, Msaa::Off)).id();
            let root = root(world, camera);
            match input {
                Scene::Array(grid) => {
                    grid.spawn(world, root, f64::from(frame) * 0.375, compact)?;
                }
                Scene::Check(id) => patterns::check(world, root, &id, compact)?,
                Scene::Patterns => patterns::spawn(world, root, f64::from(frame) / 60.)?,
                Scene::Layers => draw::tile_layers(world, root, frame)?,
                Scene::Matched(data) => draw::matched_scene(world, root, &data)?,
                Scene::Items(list) => {
                    draw::spawn(world, root, &list)?;
                }
            }
            Ok(())
        },
        |app| {
            let mode = app
                .get_sub_app(RenderApp)
                .and_then(|a| a.world().get_resource::<Experiment>());
            if let Some(e) = mode {
                println!(
                    "requested={} actual={} rejected={} bounded={} tiles={:?} fallback={:?}",
                    e.requested(),
                    e.actual(),
                    e.rejected(),
                    e.bounded(),
                    e.tiles(),
                    e.fallback()
                );
            }
            receipt.accounted(mode) == expected
        },
    )?;
    println!("Accounted for {expected} entries at {size:?}, frame {frame}");
    Ok(())
}

#[path = "trial.rs"]
mod trial;
use args::native;
pub fn run(args: &[String], show: bool) -> Result<(), Box<dyn std::error::Error>> {
    if let Some((flag, paths)) = args.split_first()
        && flag == "--compare-v1"
    {
        return trial::compare_files(paths);
    }
    if let [flag, id] = args
        && flag == "--schedule-v1"
    {
        let cases = trial::comparisons::cases(id).ok_or("Unknown comparison ID")?;
        println!(
            "v{} {} sweep={} {}",
            trial::comparisons::VERSION,
            id,
            trial::comparisons::sweep(id),
            cases.join(" ")
        );
        return Ok(());
    }
    let (args, mode) = args::selection(args)?;
    let mut variant = Experiment::select(mode)?;
    if mode.starts_with("fx-")
        != args
            .get(1)
            .is_some_and(|s| matches!(s.as_str(), "cards-half" | "cards-full"))
    {
        return Err("Use fx-* selectors only with fixed compound screens".into());
    }
    if args.get(1).is_some_and(|id| id == "lod-10000") {
        variant.stream_only();
    }
    match Request::parse(args, show)? {
        Request::Bench(input) => bench(&input, variant),
        Request::Capture { case, size, frame } => capture(variant, &case, size, frame),
        Request::Verify { case, size, path } => verify::verify(
            &case,
            match size {
                Some(v) => v,
                None => native()?,
            },
            &path,
        ),
        Request::Interactive(count) => {
            let mut app = App::new();
            app.add_plugins(DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "SDF UI stress".into(),
                    resolution: WindowResolution::new(1920, 1080).with_scale_factor_override(1.),
                    present_mode: PresentMode::AutoNoVsync,
                    ..default()
                }),
                ..default()
            }));
            install(&mut app, count);
            if !app.run().is_success() {
                return Err("Stress application failed".into());
            }
            Ok(())
        }
    }
}

pub fn install(app: &mut App, count: usize) {
    let receipt = SdfSubmission::default();
    app.sub_app_mut(RenderApp).insert_resource(receipt.clone());
    app.insert_resource(receipt)
        .insert_resource(ClearColor(Color::linear_rgb(0.03, 0.03, 0.03)))
        .insert_resource(Live::new(count))
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn((SdfUiCamera, Msaa::Off));
        })
        .add_systems(Update, update);
    app.add_systems(Last, status);
}

fn status(live: Res<Live>, receipt: Res<SdfSubmission>, mut window: Single<&mut Window>) {
    let actual = receipt.entries();
    let state = if actual != live.input.count {
        "pending"
    } else if live.paused {
        "paused"
    } else {
        "submitted"
    };
    let title = format!(
        "SDF UI · {} requested · {actual} {state} · {} · {} · {}×{}",
        live.input.count,
        DISTRIBUTIONS[live.scenario / 2],
        if live.scenario % 2 == 1 {
            "animated"
        } else {
            "static"
        },
        live.size[0],
        live.size[1]
    );
    if window.title != title {
        window.title = title;
    }
}

#[derive(Resource)]
struct Live {
    input: Controls,
    scenario: usize,
    paused: bool,
    root: Option<Entity>,
    entities: Vec<Entity>,
    size: [u32; 2],
    origin: f64,
    dirty: bool,
}
impl Live {
    fn new(count: usize) -> Self {
        Self {
            input: Controls::new(count),
            scenario: 0,
            paused: false,
            root: None,
            entities: Vec::new(),
            size: [0, 0],
            origin: 0.,
            dirty: true,
        }
    }
    fn render(&mut self, world: &mut World) -> fixtures::Result<()> {
        use KeyCode::*;
        let keys = world.resource::<ButtonInput<KeyCode>>();
        if keys.just_pressed(Escape) {
            self.input.cancel();
            return Ok(());
        }
        let full = keys.just_pressed(KeyF);
        let reset = keys.just_pressed(KeyR);
        let now = world.resource::<Time<Real>>().elapsed_secs_f64();
        if keys.just_pressed(Space) {
            self.paused = !self.paused;
            self.origin = now - self.input.phase;
        }
        let old = (self.input.count, self.scenario, self.size);
        for (key, n) in [(Digit1, 1000), (Digit2, 10000), (Digit3, 100000)] {
            if keys.just_pressed(key) {
                self.input.count = n;
            }
        }
        if keys.just_pressed(ArrowUp) {
            self.input.count = self.input.count.checked_mul(2).ok_or("Count overflow")?;
        }
        if keys.just_pressed(ArrowDown) {
            self.input.count = (self.input.count / 2).max(1);
        }
        if keys.just_pressed(Equal) {
            self.input.count = self.input.count.checked_add(1).ok_or("Count overflow")?;
        }
        if keys.just_pressed(Minus) {
            self.input.count = self.input.count.saturating_sub(1).max(1);
        }
        if keys.just_pressed(ArrowLeft) {
            self.scenario = (self.scenario + 5) % 6;
        }
        if keys.just_pressed(ArrowRight) {
            self.scenario = (self.scenario + 1) % 6;
        }
        let mut window = world
            .query::<&mut Window>()
            .single_mut(world)
            .map_err(|_| "Expected one window")?;
        if full {
            window.mode = if matches!(window.mode, WindowMode::Windowed) {
                WindowMode::BorderlessFullscreen(MonitorSelection::Current)
            } else {
                WindowMode::Windowed
            };
        }
        let size = window.physical_size().to_array();
        if size.contains(&0) {
            return Ok(());
        }
        self.size = size;
        self.dirty |= old != (self.input.count, self.scenario, self.size);
        let animated = self.scenario % 2 == 1;
        let distribution = self.scenario / 2;
        if self.dirty || reset {
            self.origin = now;
            self.input.reset();
        } else if !self.paused && animated {
            self.input.phase = (now - self.origin) % 10.;
        } else {
            if self.entities.len() != self.input.count
                || self
                    .entities
                    .iter()
                    .any(|id| world.get::<bevy::sdf_ui::SdfShape>(*id).is_none())
            {
                return Err("Missing stress entries");
            }
            return Ok(());
        }
        let angle = core::f32::consts::TAU * (self.input.phase / 10.) as f32;
        let list = fixtures::stress_pose(self.input.count, distribution, size, angle)?;
        if self.dirty {
            let camera = world
                .query_filtered::<Entity, With<SdfUiCamera>>()
                .single(world)
                .map_err(|_| "Expected one SDF view")?;
            if let Some(old) = self.root.take() {
                world.despawn(old);
            }
            let parent = root(world, camera);
            self.entities = draw::spawn(world, parent, &list)?;
            self.root = Some(parent);
            self.dirty = false;
        } else {
            if self.entities.len() != list.len() {
                return Err("Scene count changed");
            }
            for (&id, item) in self.entities.iter().zip(&list) {
                *world
                    .get_mut::<UiTransform>(id)
                    .ok_or("Missing stress item")? = draw::transform(item);
            }
        }
        Ok(())
    }
}
fn update(world: &mut World, mut drain: Local<u8>) {
    world.resource_scope(|world, mut live: Mut<Live>| {
        if live.input.cancelled {
            // Let the pipelined renderer consume the inactive camera before
            // waiting on the last submission and closing the window.
            *drain += 1;
            if *drain >= 3 {
                use bevy::render::{render_resource::PollType, renderer::RenderDevice};
                let device = world.resource::<RenderDevice>();
                let result = device.wgpu_device().poll(PollType::Wait {
                    submission_index: None,
                    timeout: Some(std::time::Duration::from_secs(30)),
                });
                if let Err(error) = result {
                    eprintln!("Could not finish the pending stress draw: {error}");
                    world.write_message(AppExit::error());
                } else {
                    world.write_message(AppExit::Success);
                }
            }
            return;
        }
        if let Err(error) = live.render(world) {
            eprintln!("Unsupported stress scene: {error}");
            world.write_message(AppExit::error());
        } else if live.input.cancelled {
            for mut camera in world
                .query_filtered::<&mut Camera, With<SdfUiCamera>>()
                .iter_mut(world)
            {
                camera.is_active = false;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repetition_counts_and_zoom_are_drawing_probe_only() {
        for count in [10, 100, 1000, 10000] {
            for scale in ["half", "one", "two", "animated"] {
                let id = format!("repeat-{count}-{scale}");
                let args =
                    ["--capture-v1", &id, "--size", "1920x1080", "--frame", "0"].map(String::from);
                assert!(Request::parse(&args, false).is_err());
                assert!(
                    matches!(Request::parse(&args,true),Ok(Request::Capture {case:Case::Script(s),..}) if s==id)
                );
            }
        }
    }

    #[test]
    fn pattern_capture_and_screen_share_a_script() {
        let path = std::env::temp_dir().join(format!("patterns-{}.json", std::process::id()));
        for args in [
            vec![
                "--screen-v1",
                "patterns",
                "--report",
                path.to_str().unwrap(),
            ],
            vec![
                "--capture-v1",
                "patterns",
                "--size",
                "1920x1080",
                "--frame",
                "0",
            ],
        ] {
            let args = args.into_iter().map(String::from).collect::<Vec<_>>();
            assert!(Request::parse(&args, false).is_err());
            let case = match Request::parse(&args, true).unwrap() {
                Request::Bench(input) => input.case,
                Request::Capture { case, .. } => case,
                _ => panic!("Expected a replay"),
            };
            assert!(matches!(case, Case::Script(id) if id=="patterns"));
        }
    }

    #[test]
    fn pan_zoom_screen_has_a_live_foreground_and_exposed_strip() {
        let path = std::env::temp_dir().join(format!("pan-zoom-{}.json", std::process::id()));
        let args = [
            "--screen-v1",
            "pan-zoom",
            "--report",
            path.to_str().unwrap(),
        ]
        .map(String::from);
        assert!(Request::parse(&args, false).is_err());
        let Request::Bench(input) = Request::parse(&args, true).unwrap() else {
            panic!("Expected an offscreen trial");
        };
        assert_eq!(input.size, [1920, 1080]);
        let initial = items(&input.case, input.size, 0).unwrap();
        let moved = items(&input.case, input.size, 12).unwrap();
        assert_eq!(initial.len(), 24);
        assert!(initial[0].center.x < initial[0].half.x);
        for (start, end) in initial.iter().zip(&moved) {
            assert_eq!(start.shape, end.shape);
            assert_eq!(end.center - start.center, Vec2::new(24., -16.));
        }
    }

    #[test]
    fn replay_changes_only_the_stress_hierarchy() {
        let mut world = World::new();
        world.insert_resource(Time::<Real>::default());
        world.spawn(Window {
            resolution: WindowResolution::new(480, 320),
            ..default()
        });
        world.spawn(SdfUiCamera);
        let unrelated = world.spawn_empty().id();
        let mut live = Live::new(13);
        let mut step = |state: &mut Live, key| {
            let mut keys = ButtonInput::default();
            keys.press(key);
            world.insert_resource(keys);
            state.render(&mut world).unwrap();
            assert!(world.get_entity(unrelated).is_ok());
            assert_eq!(
                world
                    .query::<&bevy::sdf_ui::SdfShape>()
                    .iter(&world)
                    .count(),
                state.input.count
            );
        };
        use KeyCode::*;
        for i in 1..=6 {
            step(&mut live, ArrowRight);
            assert_eq!(live.scenario, i % 6);
        }
        step(&mut live, Equal);
        assert_eq!(live.input.count, 14);
        step(&mut live, ArrowDown);
        assert_eq!(live.input.count, 7);
        step(&mut live, Space);
        assert!(live.paused);
        step(&mut live, KeyR);
        assert_eq!(live.input.phase, 0.);
        step(&mut live, Escape);
        assert!(live.input.cancelled);
    }
}

fn bench(input: &args::Bench, variant: Experiment) -> Result<(), Box<dyn std::error::Error>> {
    use bevy::sdf_ui::{SdfComposition, SdfShape};
    use bevy::sdf_ui_render::diagnostics::FrameProfile;
    use fixtures::Group;
    let size = input.size;
    let case = &input.case;
    let array = args::RepeatGrid::parse(&input.id);
    let compact = variant.requested() == "o13-compact";
    let expected = if array.is_some() {
        1
    } else if input.id == "patterns" {
        patterns::COUNT
    } else if let Case::Matched(n) = case {
        matched::stimulus(*n, size, 0)?.items.len()
    } else {
        items(case, size, 0)?.len()
    };
    let receipt = SdfSubmission::default();
    trial::run(
        input,
        variant.requested(),
        expected,
        |app, target, profile| {
            if variant.requested() != "untuned" {
                app.sub_app_mut(RenderApp).insert_resource(variant);
            }
            app.sub_app_mut(RenderApp).insert_resource(receipt.clone());
            if matches!(case, Case::Stress { .. } | Case::Diagnostic(_)) || input.id == "lod-10000"
            {
                app.sub_app_mut(RenderApp)
                    .insert_resource(bevy::sdf_ui_render::diagnostics::IsolatedTrial);
            }
            if profile {
                app.sub_app_mut(RenderApp).init_resource::<FrameProfile>();
            }
            let world = app.world_mut();
            let camera = world.spawn((SdfUiCamera, target, Msaa::Off)).id();
            if input.id == "pan-zoom" {
                return pan_zoom::spawn(world, camera);
            }
            let root = root(world, camera);
            if let Some(grid) = array {
                Ok(vec![root, grid.spawn(world, root, 0., compact)?])
            } else if input.id == "patterns" {
                patterns::spawn(world, root, 0.)?;
                Ok(vec![root])
            } else if let Case::Matched(n) = case {
                draw::matched_scene(world, root, &matched::stimulus(*n, size, 0)?)?;
                Ok(vec![])
            } else {
                draw::spawn(world, root, &items(case, size, 0)?)
            }
        },
        |world, entities, t| {
            if let Some(grid) = array {
                if grid.fixed.is_none() {
                    world
                        .get_mut::<UiTransform>(entities[0])
                        .ok_or("Missing repeat root")?
                        .scale = Vec2::splat(grid.scale(t));
                }
                return Ok(());
            }
            if input.id == "patterns" {
                *world
                    .get_mut::<UiTransform>(entities[0])
                    .ok_or("Missing pattern root")? = patterns::pose(t);
                return Ok(());
            }
            if input.id == "pan-zoom" {
                return pan_zoom::advance(world, entities, pan_zoom::step(t));
            }
            if input.id.starts_with("cards-") {
                return Ok(());
            }
            // One common clock for idle and local-edit development samples.
            let t = if input.screen && input.id == "reuse" {
                if t < 1.5 {
                    return Ok(());
                }
                t - 1.5
            } else {
                t
            };
            let angle = core::f32::consts::TAU * (t.rem_euclid(10.) / 10.) as f32;
            let u = (1. - Vec2::from_angle(angle).x) * 0.5;
            if input.id == "lod-10000" {
                let scale = Vec2::splat(scripts::zoom(t));
                for &entity in entities {
                    world
                        .get_mut::<UiTransform>(entity)
                        .ok_or("Missing LOD transform")?
                        .scale = scale;
                }
                return Ok(());
            }
            if input.screen && input.id == "recolor" {
                for &entity in entities.iter().take(130).skip(2).step_by(13) {
                    *world
                        .get_mut::<bevy::sdf_ui::SdfFill>(entity)
                        .ok_or("Missing recolor fill")? = draw::fill([u, 0.2, 1. - u], 1.);
                }
                return Ok(());
            }
            let list = match case {
                Case::Stress {
                    count,
                    distribution,
                    animated: true,
                } => fixtures::stress_pose(*count, *distribution, size, angle)?,
                Case::Script(id) => scripts::scene_at(id, size, u)?,
                Case::Diagnostic(id) if id != "diag-sparse" => {
                    diagnostics::scene_at(id, size, u, angle)?
                }
                _ => return Ok(()),
            };
            if list.len() != entities.len() {
                return Err("Lost scene entries");
            }
            for (i, (item, &entity)) in list.iter().zip(entities).enumerate() {
                match case {
                    Case::Script(id) if id == "radius" => {
                        if i < 130 && i % 13 == 2 {
                            world.get_mut::<SdfShape>(entity).unwrap().0 = item.shape.clone();
                        }
                    }
                    Case::Script(id) if id == "smooth" => {
                        if let Some(Group::Pair {
                            cutoff,
                            nested: true,
                            ..
                        }) = item.group
                            && i >= 138
                        {
                            world.get_mut::<SdfComposition>(entity).unwrap().0.strength =
                                (cutoff / 4.).try_into()?;
                        }
                    }
                    Case::Diagnostic(id) if id == "diag-panels" => {
                        if let Some(Group::Panel { hole }) = item.group
                            && i == 0
                        {
                            let cutter = world.get::<Children>(entity).unwrap()[0];
                            world.get_mut::<SdfShape>(cutter).unwrap().0 = Shape::circle(hole)?;
                        }
                    }
                    _ => *world.get_mut::<UiTransform>(entity).unwrap() = draw::transform(item),
                }
            }
            Ok(())
        },
        |app, entities| {
            let mode = app.sub_app(RenderApp).world().get_resource::<Experiment>();
            trial::Observation {
                count: receipt.accounted(mode),
                tiles: mode
                    .and_then(Experiment::tiles)
                    .map(|t| trial::TileObservation {
                        side: t.side,
                        cells: t.cells,
                        empty: t.empty,
                        detail: t.detail,
                        upload_bytes: t.upload_bytes,
                        reductions: t.reductions,
                        pan_zoom: t.pan_zoom,
                        patterns: t.patterns,
                        compact: t.compact,
                        array: array.and_then(|grid| grid.measured(app.world(), entities[1])),
                        selector: mode.map(Experiment::actual),
                        changes: t.changes,
                        edits: t.membership_edits,
                        kinds: t.change_kinds,
                        reuse: t
                            .reuse
                            .map(|s| [s.bytes, s.misses, s.invalidated, s.saved_pixels]),
                        memberships: t.memberships,
                        unrestricted: t.unrestricted,
                        bands: t.bands,
                        entries: t.entries,
                        bytes: t.bytes,
                        build_ns: t.build_ns,
                    }),
                mode: mode.map(|e| (e.actual(), e.fallback(), e.rejected(), e.bounded())),
            }
        },
        |app| {
            let s = app
                .sub_app(RenderApp)
                .world()
                .resource::<FrameProfile>()
                .take();
            serde_json::json!({"extract_ns":s.extract_ns,"prepare_ns":s.prepare_ns,"upload_ns":s.upload_ns,"bytes_uploaded":s.bytes_uploaded,"band_wait_ns":s.band_wait_ns,"encode_ns":s.encode_ns,"passes":s.passes,"draws":s.draws,"candidates":s.candidates,"entries":s.entries,"gpu_ns":s.gpu_ns,"evaluations":s.evaluations})
        },
    )
}
