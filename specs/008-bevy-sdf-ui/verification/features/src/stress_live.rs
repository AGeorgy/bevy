//! Exercise the real stress application in a small physical window without timing.
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
    sdf_ui::SdfShape,
    sdf_ui_render::SdfSubmission,
};
#[allow(
    dead_code,
    reason = "This fixture invokes the interactive scene directly."
)]
#[path = "../../../../../examples/shared/sdf_ui/workload.rs"]
mod workload;
#[derive(Resource, Default)]
struct Steps {
    stage: usize,
    frame: u32,
}
fn main() -> AppExit {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            resolution:
                bevy::window::WindowResolution::new(480, 320).with_scale_factor_override(1.),
            ..default()
        }),
        ..default()
    }));
    workload::install(&mut app, 37);
    app.init_resource::<Steps>()
        .add_systems(PreUpdate, drive.after(bevy::input::InputSystems))
        .add_systems(Last, capture)
        .run()
}
fn drive(state: Res<Steps>, mut keys: ResMut<ButtonInput<KeyCode>>) {
    if state.stage == 0 {
        return;
    }
    let key = match state.stage {
        1 => KeyCode::Equal,
        2..=6 => KeyCode::ArrowRight,
        7 => KeyCode::Space,
        8 => KeyCode::KeyR,
        _ => KeyCode::Escape,
    };
    if state.frame == 1 {
        keys.press(key);
    }
    if state.frame == 2 {
        keys.release(key);
    }
}
fn capture(
    mut commands: Commands,
    mut state: ResMut<Steps>,
    receipt: Res<SdfSubmission>,
    items: Query<&SdfShape>,
    window: Single<&Window>,
) {
    if state.stage == 9 {
        state.frame += 1;
        return;
    }
    state.frame += 1;
    assert!(
        state.frame < 300,
        "stage {}, entries {}, title {}",
        state.stage,
        receipt.entries(),
        window.title
    );
    let count = if state.stage == 0 { 37 } else { 38 };
    if state.frame >= 5 && receipt.entries() == count && state.frame < 100 {
        assert_eq!(items.iter().count(), count);
        let mode = state.stage.saturating_sub(1).min(5);
        assert!(window
            .title
            .contains(["spread100", "dense100", "dense50"][mode / 2]));
        assert!(window.title.contains(if mode.is_multiple_of(2) {
            "static"
        } else {
            "animated"
        }));
        state.frame = 100;
        commands.spawn(Screenshot::primary_window()).observe(check);
    }
}
fn check(event: On<ScreenshotCaptured>, mut state: ResMut<Steps>) {
    let frame = &event.image;
    assert_eq!((frame.width(), frame.height()), (480, 320));
    let bytes = frame.data.as_ref().unwrap();
    assert!(bytes
        .as_chunks::<4>()
        .0
        .iter()
        .any(|pixel| pixel[..3].iter().any(|&v| v > 100)));
    println!("Verified live stage {}", state.stage);
    state.stage += 1;
    state.frame = 0;
}
