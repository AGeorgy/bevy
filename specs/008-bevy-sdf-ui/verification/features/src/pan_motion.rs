//! Capture consecutive live O12 poses, including the first frame after movement.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        pipelined_rendering::PipelinedRenderingPlugin,
        render_resource::{PollType, TextureFormat, TextureUsages},
        renderer::RenderDevice,
        view::screenshot::{Screenshot, ScreenshotCaptured},
        RenderApp, RenderPlugin,
    },
    sdf_ui_render::{diagnostics::Experiment, SdfUiCamera},
    window::ExitCondition,
    winit::WinitPlugin,
};
#[path = "support/archive.rs"]
mod archive;
#[path = "support/ready.rs"]
mod ready;
#[allow(
    dead_code,
    reason = "This probe uses only the pan and zoom scene from the showcase."
)]
#[path = "../../../../../examples/shared/sdf_ui/workload.rs"]
mod workload;
use workload::pan_zoom::{self, SIZE};

fn main() {
    let mode = std::env::args().nth(1).expect("Expected variant");
    assert!(matches!(
        mode.as_str(),
        "o06-tiled" | "o12-shift" | "o12-resample" | "o12-world"
    ));
    let output = std::env::var_os("SDF_EVIDENCE").expect("Missing capture directory");
    let reference = (mode != "o06-tiled").then(|| {
        let dir = std::fs::canonicalize(
            std::env::var_os("SDF_REFERENCE").expect("Missing O06 reference"),
        )
        .unwrap();
        assert_ne!(
            dir,
            std::fs::canonicalize(output).unwrap(),
            "Use a separate O06 reference directory"
        );
        dir
    });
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
    ready::install(&mut app);
    app.sub_app_mut(RenderApp)
        .insert_resource(Experiment::select(&mode).unwrap());
    let world = app.world_mut();
    let mut image = Image::new_target_texture(SIZE[0], SIZE[1], TextureFormat::Rgba8Unorm, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = world.resource_mut::<Assets<Image>>().add(image);
    let camera = world
        .spawn((
            SdfUiCamera,
            RenderTarget::Image(image.clone().into()),
            Msaa::Off,
        ))
        .id();
    let entities = pan_zoom::spawn(world, camera).unwrap();
    app.finish();
    app.cleanup();
    let device = app.world().resource::<RenderDevice>().clone();
    let (sender, receiver) = std::sync::mpsc::channel();
    let mut index = 0;
    let mut captured = [false; 15];
    for _ in 0..120 {
        let request = index < captured.len() && app.world().resource::<ready::Ready>().get();
        if request {
            // Queue the screenshot before updating the camera pose's first frame.
            let step = index;
            pan_zoom::advance(app.world_mut(), &entities, step).unwrap();
            let sender = sender.clone();
            app.world_mut()
                .spawn(Screenshot::image(image.clone()))
                .observe(move |event: On<ScreenshotCaptured>| {
                    sender.send((step, event.image.clone())).unwrap();
                });
        }
        app.update();
        device
            .wgpu_device()
            .poll(PollType::Wait {
                submission_index: None,
                timeout: Some(std::time::Duration::from_secs(30)),
            })
            .unwrap();
        if request {
            let e = app.sub_app(RenderApp).world().resource::<Experiment>();
            assert_eq!(e.actual(), mode);
            let tiles = e.tiles().unwrap();
            assert_eq!(tiles.entries, 24);
            if mode != "o06-tiled" {
                let pixels = tiles.pan_zoom.unwrap();
                assert_eq!(pixels[0] + pixels[1], 1920 * 1080);
                if index == 1 {
                    assert_eq!(pixels[2], (1920 - 24) * (1080 - 16));
                }
                if mode != "o12-shift" {
                    if matches!(index, 3 | 5 | 12) {
                        assert!(pixels[3] > 0, "No temporary resampling on step {index}");
                    }
                    if matches!(index, 4 | 6 | 13) {
                        assert_eq!(
                            pixels[4],
                            1920 * 1080,
                            "No settled regeneration on step {index}"
                        );
                    }
                }
                if mode == "o12-world" && index == 8 {
                    assert!(pixels[5] > 0, "Missing the revisited 1x world level");
                }
                println!("{index} {pixels:?}");
            }
            index += 1;
        }
        for (step, frame) in receiver.try_iter() {
            assert_eq!(frame.texture_descriptor.format, TextureFormat::Rgba8Unorm);
            assert_eq!([frame.width(), frame.height()], SIZE);
            assert!(!captured[step]);
            captured[step] = true;
            let data = frame.data.as_ref().unwrap();
            assert!(data.as_chunks::<4>().0.iter().any(|pixel| pixel[0] > 160));
            let name = format!("pan-{step:02}");
            archive::save(&frame, &name);
            if let Some(dir) = &reference {
                let expected = std::fs::read(dir.join(format!("{name}.rgba"))).unwrap();
                assert_eq!(expected.len(), data.len());
                if let Some(i) = data.iter().zip(&expected).position(|(a, b)| a != b) {
                    let x = i / 4 % SIZE[0] as usize;
                    let y = i / 4 / SIZE[0] as usize;
                    panic!("{mode} {name} differs from O06 at pixel ({x}, {y})");
                }
            }
        }
        if captured.iter().all(|&ok| ok) {
            return;
        }
    }
    panic!("Incomplete motion capture {captured:?}");
}
