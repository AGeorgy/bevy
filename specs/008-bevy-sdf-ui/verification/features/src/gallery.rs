//! Exercise the real interactive showcase with the isolated feature set.
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
};
#[allow(
    dead_code,
    reason = "The fixture installs the example's plugin with a fixed window instead of calling main."
)]
#[path = "../../../../../examples/ui/sdf_ui_showcase.rs"]
mod showcase;
fn main() -> AppExit {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: (900, 636).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(showcase::gallery)
        .add_systems(Update, capture)
        .run()
}
fn capture(mut commands: Commands, mut frame: Local<u32>) {
    *frame += 1;
    if *frame == 30 {
        commands.spawn(Screenshot::primary_window()).observe(check);
    }
    if *frame == 60 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(check_boolean);
    }
    assert!(*frame < 300);
}
fn check(event: On<ScreenshotCaptured>, mut page: ResMut<showcase::booleans::Page>) {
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
}

fn check_boolean(
    event: On<ScreenshotCaptured>,
    mut commands: Commands,
    page: Res<showcase::booleans::Page>,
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
    commands.write_message(AppExit::Success);
}
