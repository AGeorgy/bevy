//! Scene construction shared by both examples, isolated from the gallery.
use bevy::math::ops::sin;
use bevy::{
    camera::RenderTarget,
    math::Affine2,
    prelude::*,
    render::RenderApp,
    sdf::Shape,
    sdf_ui_render::{SdfSubmission, SdfUiCamera},
    window::{MonitorSelection, PresentMode, WindowMode, WindowResolution},
};
#[path = "args.rs"]
mod args;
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

fn capture(case: &Case, size: [u32; 2], frame: u32) -> Result<(), Box<dyn std::error::Error>> {
    let receipt = SdfSubmission::default();
    enum Scene {
        Matched(matched::Stimulus),
        Items(Vec<fixtures::Item>),
    }
    let mask = matches!(case, Case::Matched(_)) && std::env::var_os("SDF_COVERAGE").is_some();
    let expected;
    let input = if let Case::Matched(id) = case {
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
        |app, target: RenderTarget| {
            app.sub_app_mut(RenderApp).insert_resource(receipt.clone());
            let world = app.world_mut();
            let camera = world.spawn((SdfUiCamera, target, Msaa::Off)).id();
            let root = root(world, camera);
            match input {
                Scene::Matched(data) => draw::matched_scene(world, root, &data)?,
                Scene::Items(list) => {
                    draw::spawn(world, root, &list)?;
                }
            }
            Ok(())
        },
        |_| receipt.entries() == expected,
    )?;
    println!("Submitted {expected} entries at {size:?}, frame {frame}");
    Ok(())
}

#[cfg(target_os = "macos")]
fn native() -> fixtures::Result<[u32; 2]> {
    let output = std::process::Command::new("/usr/sbin/system_profiler")
        .arg("SPDisplaysDataType")
        .output()
        .map_err(|_| "Display information unavailable")?;
    let mut size = None;
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if let Some(rest) = line.trim().strip_prefix("Resolution: ") {
            let mut parts = rest.split_whitespace();
            size = match (parts.next(), parts.next(), parts.next()) {
                (Some(x), Some("x"), Some(y)) => x
                    .parse::<u32>()
                    .ok()
                    .zip(y.parse::<u32>().ok())
                    .map(|(x, y)| [x, y]),
                _ => None,
            };
        }
        if line.trim() == "Main Display: Yes" {
            return size.ok_or("Native display dimensions unavailable");
        }
    }
    Err("Main display not identified")
}
#[cfg(not(target_os = "macos"))]
fn native() -> fixtures::Result<[u32; 2]> {
    Err("Supply explicit physical dimensions on this platform")
}

pub fn run(args: &[String], show: bool) -> Result<(), Box<dyn std::error::Error>> {
    match Request::parse(args, show)? {
        Request::Capture { case, size, frame } => capture(&case, size, frame),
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
