//! Exercise the real interactive showcase with the isolated feature set.
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
};
#[path = "support/ready.rs"]
mod ready;
#[allow(
    dead_code,
    reason = "The fixture installs the example's plugin with a fixed window instead of calling main."
)]
#[path = "../../../../../examples/ui/sdf_ui_showcase.rs"]
mod showcase;
#[derive(Resource, Default)]
struct Progress {
    stage: u8,
    frame: u32,
}
fn main() -> AppExit {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(bevy::render::RenderPlugin {
                    synchronous_pipeline_compilation: true,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: (900, 636).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins((showcase::gallery, ready::install))
        .init_resource::<Progress>()
        .add_systems(
            PreUpdate,
            (toggle_appearance, drive_editor).after(bevy::input::InputSystems),
        )
        .add_systems(Update, capture)
        .add_systems(Last, verify_editor)
        .run()
}
fn toggle_appearance(progress: Res<Progress>, mut keys: ResMut<ButtonInput<KeyCode>>) {
    if progress.stage == 1 {
        for (frame, key) in [
            (1, KeyCode::KeyN),
            (2, KeyCode::ArrowUp),
            (3, KeyCode::Tab),
            (4, KeyCode::ArrowRight),
            (5, KeyCode::ArrowUp),
        ] {
            if progress.frame == frame {
                keys.press(key);
            }
            if progress.frame == frame + 1 {
                keys.release(key);
            }
        }
    }
    if progress.stage == 3 {
        if progress.frame == 1 {
            keys.press(KeyCode::Escape);
        }
        if progress.frame == 2 {
            keys.release(KeyCode::Escape);
        }
    }
    if matches!(progress.stage, 3 | 4) {
        let keys_to_press = if progress.stage == 3 {
            [KeyCode::KeyG, KeyCode::KeyL, KeyCode::KeyE, KeyCode::Space]
        } else {
            [KeyCode::KeyD, KeyCode::KeyE, KeyCode::KeyL, KeyCode::KeyM]
        };
        for key in keys_to_press {
            if progress.frame == 1 {
                keys.press(key);
            }
            if progress.frame == 2 {
                keys.release(key);
            }
        }
    }
}
fn capture(
    mut commands: Commands,
    mut progress: ResMut<Progress>,
    device: Res<bevy::render::renderer::RenderDevice>,
    ready: Res<ready::Ready>,
    mut waiting: Local<u32>,
) {
    if progress.stage != 6 && progress.frame == 7 && !ready.get() {
        *waiting += 1;
        assert!(*waiting < 240, "SDF pipeline did not become ready");
        return;
    }
    *waiting = 0;
    progress.frame += 1;
    assert!(progress.frame < 300);
    if progress.stage == 6 {
        if progress.frame == 4 {
            device
                .wgpu_device()
                .poll(bevy::render::render_resource::PollType::Wait {
                    submission_index: None,
                    timeout: Some(std::time::Duration::from_secs(30)),
                })
                .unwrap();
            commands.write_message(AppExit::Success);
        }
        return;
    }
    if progress.frame >= 9 && progress.frame < 13 {
        device
            .wgpu_device()
            .poll(bevy::render::render_resource::PollType::Wait {
                submission_index: None,
                timeout: Some(std::time::Duration::from_secs(30)),
            })
            .unwrap();
    }
    if progress.frame == 8 {
        let mut shot = commands.spawn(Screenshot::primary_window());
        match progress.stage {
            0 => {
                shot.observe(check);
            }
            1 => {
                shot.observe(check_boolean);
            }
            2 => {
                shot.observe(check_expanded);
            }
            3 => {
                shot.observe(check_lit);
            }
            4 => {
                shot.observe(check_fields);
            }
            _ => {
                shot.observe(check_audit);
            }
        }
    }
}
fn check(
    event: On<ScreenshotCaptured>,
    mut page: ResMut<showcase::booleans::Page>,
    mut progress: ResMut<Progress>,
) {
    let image = &event.image;
    if let Some(path) = std::env::var_os("SDF_CAPTURE") {
        image
            .clone()
            .try_into_dynamic()
            .unwrap()
            .to_rgb8()
            .save(path)
            .unwrap();
    }
    for i in 0..20 {
        let mut bright = 0;
        for x in 0..120 {
            for y in 0..(if i < 15 { 120 } else { 48 }) {
                let p = image
                    .get_color_at(
                        (70 + 160 * (i % 5) + x) * image.width() / 900,
                        (64 + 156 * (i / 5) + y) * image.height() / 636,
                    )
                    .unwrap()
                    .to_linear();
                if p.red.max(p.green).max(p.blue) > 0.42 {
                    bright += 1;
                }
            }
        }
        println!("tile {i}: {bright} bright samples");
        assert!(bright > 60, "missing sample {i}");
    }
    page.visible = true;
    progress.stage = 1;
    progress.frame = 0;
}

fn check_boolean(
    event: On<ScreenshotCaptured>,
    mut page: ResMut<showcase::booleans::Page>,
    mut progress: ResMut<Progress>,
) {
    assert!(page.visible);
    let image = &event.image;
    if let Some(path) = std::env::var_os("SDF_BOOLEAN_CAPTURE") {
        image
            .clone()
            .try_into_dynamic()
            .unwrap()
            .to_rgb8()
            .save(path)
            .unwrap();
    }
    for i in 0..8 {
        let mut count = 0;
        for x in 0..160 {
            for y in 0..120 {
                let c = image
                    .get_color_at(
                        (70 + 200 * (i % 4) + x) * image.width() / 900,
                        (60 + 146 * (i / 4) + y) * image.height() / 636,
                    )
                    .unwrap()
                    .to_linear();
                if c.red.max(c.green).max(c.blue) > 0.42 {
                    count += 1;
                }
            }
        }
        println!("Boolean tile {i}: {count} bright samples");
        assert!(count > 100);
    }
    let green = |x: u32, y: u32| {
        image
            .get_color_at(x * image.width() / 900, y * image.height() / 636)
            .unwrap()
            .to_linear()
            .green
    };
    // The left-only part of the former union must disappear. At least
    // one end of the intersection stays visible as the circular cut moves.
    assert!(green(350, 410) < 0.1);
    assert!(green(529, 385).max(green(571, 459)) > 0.4);
    page.visible = false;
    page.expanded = true;
    progress.stage = 2;
    progress.frame = 0;
}
fn check_expanded(
    event: On<ScreenshotCaptured>,
    mut progress: ResMut<Progress>,
    page: Res<showcase::booleans::Page>,
) {
    assert!(page.expanded);
    let image = &event.image;
    if let Some(path) = std::env::var_os("SDF_EXPANDED_CAPTURE") {
        image
            .clone()
            .try_into_dynamic()
            .unwrap()
            .to_rgb8()
            .save(path)
            .unwrap();
    }
    for i in 0..48 {
        let mut bright = 0;
        for x in 0..86 {
            for y in 0..76 {
                let c = image
                    .get_color_at(
                        (59 + 99 * (i % 8) + x) * image.width() / 900,
                        (56 + 89 * (i / 8) + y) * image.height() / 636,
                    )
                    .unwrap()
                    .to_linear();
                if c.red.max(c.green).max(c.blue) > 0.25 {
                    bright += 1;
                }
            }
        }
        assert!(bright > 20, "missing tile {}", i + 1);
    }
    println!("All 44 shapes and four appearance controls visible");
    progress.stage = 3;
    progress.frame = 0;
}
fn check_lit(
    event: On<ScreenshotCaptured>,
    mut progress: ResMut<Progress>,
    lit: Query<&bevy::sdf_ui::SdfLighting>,
    effects: Query<&bevy::sdf_ui::SdfEffects>,
) {
    assert_eq!(lit.iter().count(), 44);
    assert_eq!(effects.iter().count(), 44);
    if let Some(path) = std::env::var_os("SDF_LIT_CAPTURE") {
        event
            .image
            .clone()
            .try_into_dynamic()
            .unwrap()
            .to_rgb8()
            .save(path)
            .unwrap();
    }
    println!("Lighting and effects enabled on all 44 shapes");
    let image = &event.image;
    for (x, y) in [(597, 420), (597, 480), (567, 450), (627, 450)] {
        let pixel = image
            .get_color_at(x * image.width() / 900, y * image.height() / 636)
            .unwrap()
            .to_linear();
        assert!(
            pixel.red < 0.015 && pixel.blue < 0.055,
            "detached Q38 tip {pixel:?}"
        );
    }
    progress.stage = 4;
    progress.frame = 0;
}
fn check_fields(
    event: On<ScreenshotCaptured>,
    mut progress: ResMut<Progress>,
    diagnostics: Query<(&bevy::sdf_ui::SdfInspection, &bevy::sdf_ui::SdfModifiers)>,
) {
    assert_eq!(
        diagnostics
            .iter()
            .filter(|(mode, _)| **mode == bevy::sdf_ui::SdfInspection::Bands)
            .count(),
        44
    );
    if let Some(path) = std::env::var_os("SDF_FIELDS_CAPTURE") {
        event
            .image
            .clone()
            .try_into_dynamic()
            .unwrap()
            .to_rgb8()
            .save(path)
            .unwrap();
    }
    println!("Field diagnostics and shell edits active on all 44 shapes");
    progress.stage = 5;
    progress.frame = 0;
}

fn check_audit(
    event: On<ScreenshotCaptured>,
    mut progress: ResMut<Progress>,
    mut cameras: Query<&mut Camera>,
) {
    let image = &event.image;
    let at = |x, y| image.get_color_at(x, y).unwrap().to_linear();
    let center = at(image.width() / 2, image.height() / 2);
    assert!(center.red > 0.95 && center.green > 0.95 && center.blue > 0.95);
    let far = at(image.width() / 4, image.height() / 4);
    assert!(far.red < 0.02 && far.green < 0.02 && far.blue < 0.02);
    println!("Audit viewer replaced the catalogue with the perpendicular smooth join");
    // Stop submitting new scene work before draining the last Metal frame.
    for mut camera in &mut cameras {
        camera.is_active = false;
    }
    progress.stage = 6;
    progress.frame = 0;
}

// Use the real window's logical cursor coordinates and the normal input path.
// The first tile is centered at (102,94) in the 900 by 636 fixture.
fn drive_editor(
    progress: Res<Progress>,
    mut window: Single<&mut Window>,
    mut scroll: ResMut<bevy::input::mouse::AccumulatedMouseScroll>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
) {
    if progress.stage == 5 {
        match progress.frame {
            1 => keys.press(KeyCode::KeyA),
            2 => keys.release(KeyCode::KeyA),
            _ => {}
        }
    }
    if progress.stage != 2 {
        return;
    }
    match progress.frame {
        1 => {
            window.set_cursor_position(Some(Vec2::new(102., 94.)));
            mouse.press(MouseButton::Left);
        }
        2 => window.set_cursor_position(Some(Vec2::new(122., 94.))),
        3 => {
            mouse.release(MouseButton::Left);
            keys.press(KeyCode::ArrowDown);
        }
        4 => {
            keys.release(KeyCode::ArrowDown);
            keys.press(KeyCode::KeyR);
        }
        5 => {
            keys.release(KeyCode::KeyR);
            keys.press(KeyCode::Tab);
        }
        6 | 7 => {
            keys.release(KeyCode::Tab);
            window.set_cursor_position(Some(Vec2::new(450., 318.)));
            scroll.unit = bevy::input::mouse::MouseScrollUnit::Line;
            scroll.delta.y = if progress.frame == 6 { 1. } else { -1. };
        }
        _ => {}
    }
}
fn verify_editor(
    progress: Res<Progress>,
    shapes: Query<&bevy::sdf_ui::SdfShape, With<showcase::expanded::Swatch>>,
    canvas: Single<&UiTransform, With<showcase::Canvas>>,
) {
    if progress.stage != 2 {
        return;
    }
    if progress.frame == 7 {
        assert!(canvas.scale.x > 1.1);
    }
    if progress.frame == 8 {
        assert!((canvas.scale.x - 1.).abs() < 1e-5);
    }
    let r = match progress.frame {
        3 => 55.,
        4 => 54.,
        5 => 50.,
        _ => return,
    };
    assert!(
        shapes
            .iter()
            .any(|s| s.0 == bevy::sdf::Shape::circle(r).unwrap()),
        "Expected radius {r}"
    );
    println!("Editor radius {r} verified");
}
