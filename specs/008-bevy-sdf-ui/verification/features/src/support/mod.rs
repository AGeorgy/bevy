//! Drive offscreen readbacks without tying progress to a window event loop.
use bevy::{
    prelude::*,
    render::{render_resource::PollType, renderer::RenderDevice, RenderPlugin},
    window::ExitCondition,
    winit::WinitPlugin,
};

pub fn app() -> App {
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
            .disable::<WinitPlugin>(),
    )
    .insert_resource(ClearColor(Color::BLACK));
    app
}

pub fn run(mut app: App) -> AppExit {
    app.finish();
    app.cleanup();
    for _ in 0..300 {
        app.update();
        app.world()
            .resource::<RenderDevice>()
            .wgpu_device()
            .poll(PollType::Wait {
                submission_index: None,
                timeout: Some(std::time::Duration::from_secs(30)),
            })
            .unwrap();
        if let Some(result) = app.should_exit() {
            return result;
        }
    }
    panic!("No readback completion within 300 updates");
}
