//! Deterministic offscreen Metal capture for the showcase's visual audits.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{PollType, TextureFormat, TextureUsages},
        renderer::RenderDevice,
        view::screenshot::{Screenshot, ScreenshotCaptured},
        RenderPlugin,
    },
    sdf::{
        composition::{Boolean, Decoration, Join, Profile, Treatment},
        modifiers::{CopyTransform, Modifier, Repetition},
        Shape,
    },
    sdf_ui::*,
    sdf_ui_render::{capture::Capture, SdfUiCamera},
    window::ExitCondition,
    winit::WinitPlugin,
};
use core::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_6};
use std::path::Path;

pub fn run(args: &[String], variant: &str) -> Result<(), Box<dyn std::error::Error>> {
    let request = Capture::parse(args)?;
    let path = std::env::var_os("DUMP").ok_or("Missing DUMP path")?;
    let path = Path::new(&path);
    if !path.is_absolute() || path.exists() {
        return Err("Expected a new absolute DUMP path".into());
    }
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
    if variant != "untuned" {
        app.sub_app_mut(bevy::render::RenderApp).insert_resource(
            bevy::sdf_ui_render::diagnostics::Experiment::select(variant)?,
        );
    }
    app.finish();
    app.cleanup();
    let [w, h] = request.size;
    let device = app.world().resource::<RenderDevice>().clone();
    if w.max(h) > device.limits().max_texture_dimension_2d {
        return Err("Unsupported capture extent".into());
    }
    let mut image = Image::new_target_texture(w, h, TextureFormat::Rgba8Unorm, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    let camera = app
        .world_mut()
        .spawn((SdfUiCamera, RenderTarget::Image(image.clone().into())))
        .id();
    setup(app.world_mut(), camera, &request)?;
    let (send, recv) = std::sync::mpsc::channel();
    for frame in 0..60 {
        if frame == 12 {
            let send = send.clone();
            app.world_mut()
                .spawn(Screenshot::image(image.clone()))
                .observe(move |event: On<ScreenshotCaptured>| {
                    let _ = send.send(event.image.clone());
                });
        }
        app.update();
        device.wgpu_device().poll(PollType::Wait {
            submission_index: None,
            timeout: Some(std::time::Duration::from_secs(30)),
        })?;
        if let Ok(result) = recv.try_recv() {
            if result.width() != w
                || result.height() != h
                || result.texture_descriptor.format != TextureFormat::Rgba8Unorm
            {
                return Err("Unexpected capture format".into());
            }
            let pixels = result.data.ok_or("Missing screenshot bytes")?;
            request.write(path, &pixels)?;
            return Ok(());
        }
    }
    Err("No GPU readback received".into())
}

pub(super) fn setup(
    world: &mut World,
    camera: Entity,
    spec: &Capture,
) -> Result<Entity, &'static str> {
    let [w, h] = spec.size;
    let scale = w.min(h) as f32 / 32.;
    let time = spec.frame as f32 / 60.;
    let motion = bevy::math::ops::sin(time);
    let case = spec.case.as_str();
    let factor = match case {
        "audit-02" => 1.,
        "audit-03" => scale / 5.,
        _ => scale,
    };
    let aa = SdfAntialias(0_f32.try_into()?);
    let centered = || Node {
        width: percent(100),
        height: percent(100),
        position_type: PositionType::Absolute,
        ..default()
    };
    let root = world
        .spawn((
            UiTargetCamera(camera),
            centered(),
            aa,
            UiTransform::from_scale(Vec2::splat(factor)),
        ))
        .id();
    let stroke = |w: f32| SdfStroke {
        paint: SdfFill::default(),
        width: StrokeWidth::Scaled(w.try_into().unwrap()),
        ..default()
    };
    if matches!(
        case,
        "audit-01" | "audit-05" | "audit-06" | "audit-07" | "audit-12"
    ) {
        let mut join = Join::default();
        let mut inputs = Vec::new();
        match case {
            "audit-01" => {
                join.strength = 0.25_f32.try_into()?;
                inputs.extend([
                    (Shape::circle(1.)?, [-1., 0.]),
                    (Shape::circle(1.)?, [0., -1.]),
                ]);
            }
            "audit-05" => {
                inputs.extend([
                    (Shape::circle(5.)?, [-3., 0.]),
                    (Shape::circle(5.)?, [3., 0.]),
                ]);
                world.entity_mut(root).insert((
                    SdfFill::NONE,
                    SdfStroke {
                        alignment: StrokeAlignment::Inner,
                        ..stroke(3.)
                    },
                ));
            }
            "audit-06" => {
                join.operation = Boolean::Xor;
                inputs.extend([
                    (Shape::half_plane([0.; 2], 0.)?, [0.; 2]),
                    (Shape::half_plane([0.; 2], FRAC_PI_2)?, [0.; 2]),
                ]);
            }
            "audit-07" => {
                join.profile = Profile::Cubic;
                join.strength = 2_f32.try_into()?;
                inputs.extend([
                    (Shape::circle(6.)?, [-5., 0.]),
                    (Shape::circle(6.)?, [5., 0.]),
                ]);
            }
            _ => {
                let pos = [3. * motion, 0.];
                inputs.extend([
                    (Shape::half_plane(pos, 0.)?, [0.; 2]),
                    (Shape::half_plane(pos, FRAC_PI_6)?, [0.; 2]),
                ]);
                world.entity_mut(root).insert(SdfDecoration(Decoration::new(
                    Treatment::Chamfer,
                    4.,
                    0.,
                    1,
                )?));
            }
        }
        world.entity_mut(root).insert(SdfComposition(join));
        for (shape, [x, y]) in inputs {
            world.spawn((
                ChildOf(root),
                centered(),
                UiTransform::from_xy(px(x), px(y)),
                SdfShape(shape),
            ));
        }
        return Ok(root);
    }
    let mut entity = world.entity_mut(root);
    let shape = match case {
        "audit-02" => {
            entity.insert((
                // The inspected region rotates with the node. Cover the whole
                // viewport, including the corners outside a rotated screen-sized node.
                Node {
                    width: px(w + h),
                    height: px(w + h),
                    left: px(-0.5 * h as f32),
                    top: px(-0.5 * w as f32),
                    ..centered()
                },
                UiTransform::from_rotation(Rot2::radians(FRAC_PI_4)),
                SdfInspection::Maximum,
            ));
            Shape::rectangle(20., 20.)?
        }
        "audit-03" => {
            entity.insert(stroke(4.));
            Shape::quadratic([-50., -25.], [0., 75.], [50., -25.], 0.)?
        }
        "audit-04a" => {
            let mut copies = Vec::new();
            for (i, r) in [1., 1., 14.].into_iter().enumerate() {
                copies.push(CopyTransform::new(
                    [10. * i as f32 + 4. * motion, 0.],
                    0.,
                    r,
                    false,
                )?);
            }
            entity.insert(SdfCopies(Repetition::new(copies)));
            Shape::circle(1.)?
        }
        "audit-04b" => {
            entity.insert(SdfModifiers(vec![
                Modifier::shell(0.75)?,
                Modifier::grid([12.; 2], [0.; 2])?,
                Modifier::wave(4., 12., time)?,
            ]));
            Shape::circle(4.)?
        }
        "audit-08" => {
            entity.insert(SdfAntialias(2_f32.try_into()?));
            Shape::half_plane([0.; 2], 0.)?
        }
        "audit-09" => {
            let red = SdfFill::solid(LinearRgba::new(1., 0., 0., 1.))?;
            entity.insert(SdfLighting {
                lights: vec![SdfLight::ambient(red, 0.2 / 255.)?; 5],
                ..default()
            });
            Shape::rectangle(1e6, 1e6)?
        }
        "audit-10" => {
            entity.insert(SdfEffects {
                lens: Some(Lens::new(
                    [10. * motion, 0.],
                    8.,
                    3_f32.try_into()?,
                    4_f32.try_into()?,
                )?),
                ..default()
            });
            lens_subject(false, None)?.0
        }
        "audit-11" => {
            entity.insert(SdfStroke {
                paint: SdfFill::solid(LinearRgba::new(1., 1., 1., 0.5))?,
                ..stroke(3.)
            });
            Shape::polyline(&[[-10., -10.], [10., 10.], [-10., 10.], [10., -10.]], 0.)?
        }
        "audit-13" => {
            entity.insert((
                SdfLighting {
                    lights: vec![SdfLight::disk(
                        SdfFill::default(),
                        1.,
                        [12., 0.],
                        0.,
                        32.,
                        Falloff::Inverse,
                    )?],
                    ..default()
                },
                SdfOcclusion {
                    blockers: vec![Blocker::disk([0., 5. * motion], 2.)?],
                    ..default()
                },
            ));
            Shape::rectangle(1e6, 1e6)?
        }
        "audit-14" => {
            entity.insert(stroke(2.));
            Shape::dashed([0.; 2], [6., 0.], 7., 3., time * 10., 0.)?
        }
        "audit-15" => {
            entity.insert(stroke(0.25));
            Shape::quadratic([-1., 0.], [0., 2.], [1., 0.], 0.)?
        }
        _ => return Err("Unsupported capture case"),
    };
    entity.insert(SdfShape(shape));
    Ok(root)
}

/// Case 10 also exercises two stroke-only silhouettes at a fixed width.
pub(super) fn lens_subject(
    triangle: bool,
    width: Option<f32>,
) -> Result<(Shape, Option<SdfStroke>), &'static str> {
    let shape = if triangle {
        Shape::triangle([[-10., -7.], [10., -7.], [0., 7.]])?
    } else {
        Shape::rounded_box(20., 14., [2.; 4])?
    };
    let stroke = if let Some(value) = width {
        Some(SdfStroke {
            width: StrokeWidth::Scaled(value.try_into()?),
            paint: SdfFill::default(),
            ..default()
        })
    } else {
        None
    };
    Ok((shape, stroke))
}
