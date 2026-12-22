//! Single-frame RGBA8 transport shared by the clean stock and candidate apps.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{PollType, TextureFormat, TextureUsages},
        renderer::RenderDevice,
        view::screenshot::{Screenshot, ScreenshotCaptured},
        RenderPlugin,
    },
    window::ExitCondition,
    winit::WinitPlugin,
};
use std::path::PathBuf;
pub fn capture(
    size: [u32; 2],
    mask: bool,
    experiment: bool,
    setup: impl FnOnce(&mut App, RenderTarget) -> Result<(), &'static str>,
    ready: impl Fn(&App) -> bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let output = PathBuf::from(std::env::var_os("DUMP").ok_or("Missing DUMP path")?);
    if !output.is_absolute() || output.exists() {
        return Err("Expected a new absolute DUMP path".into());
    }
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
        .disable::<WinitPlugin>();
    app.add_plugins(
        if experiment || std::env::var_os("SDF_BOUNDED_CAPTURE").is_some() {
            plugins.disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>()
        } else {
            plugins
        },
    )
    .insert_resource(ClearColor(if mask {
        Color::BLACK
    } else {
        Color::linear_rgb(0.03, 0.03, 0.03)
    }));
    let [w, h] = size;
    if w.max(h) > 16384 {
        return Err("Unsupported drawable size".into());
    }
    let mut image = Image::new_target_texture(w, h, TextureFormat::Rgba8Unorm, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    setup(&mut app, RenderTarget::Image(image.clone().into()))?;
    app.finish();
    app.cleanup();
    let device = app.world().resource::<RenderDevice>().clone();
    if w.max(h) > device.limits().max_texture_dimension_2d {
        return Err("Unsupported drawable size".into());
    }
    let (send, recv) = std::sync::mpsc::channel();
    let mut pending = false;
    for frame in 0..120 {
        if !pending && frame >= 4 && ready(&app) {
            pending = true;
            let tx = send.clone();
            app.world_mut()
                .spawn(Screenshot::image(image.clone()))
                .observe(move |event: On<ScreenshotCaptured>| {
                    let _ = tx.send(event.image.clone());
                });
        }
        app.update();
        device.wgpu_device().poll(PollType::Wait {
            submission_index: None,
            timeout: Some(std::time::Duration::from_secs(30)),
        })?;
        if let Ok(frame) = recv.try_recv() {
            if !ready(&app)
                || frame.width() != w
                || frame.height() != h
                || frame.texture_descriptor.format != TextureFormat::Rgba8Unorm
            {
                return Err("Incomplete frame or unexpected format".into());
            }
            let pixels = frame.data.ok_or("Missing pixels")?;
            if pixels.len() != w as usize * h as usize * 4
                || pixels.as_chunks::<4>().0.iter().all(|p| p == &pixels[..4])
            {
                return Err("Missing or uniform draw".into());
            }
            super::args::write_new(&output, &pixels)?;
            return Ok(());
        }
    }
    Err("Unsupported or incomplete draw. No capture written".into())
}
