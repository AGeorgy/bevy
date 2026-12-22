//! Pixel probes for independent coats, light attenuation and effect order.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    sdf::Shape,
    sdf_ui::*,
    sdf_ui_render::SdfUiCamera,
};
use core::f32::consts::FRAC_PI_2;
#[derive(Resource)]
struct Scene {
    image: Handle<Image>,
    frame: u32,
    stage: u32,
    ids: Vec<Entity>,
}
mod support;
fn main() -> AppExit {
    let mut app = support::app();
    app.add_systems(Startup, setup).add_systems(Update, capture);
    support::run(app)
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(400, 300, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((SdfUiCamera, RenderTarget::Image(image.clone().into())))
        .id();
    let red = SdfFill::solid(LinearRgba::new(1., 0., 0., 1.)).unwrap();
    let blue = SdfFill::solid(LinearRgba::new(0., 0., 1., 1.)).unwrap();
    let gradient = |ramp| {
        let mut g = SdfGradient::new(ramp, vec![Stop::auto(red), Stop::auto(blue)]).unwrap();
        g.space = bevy::ui::InterpolationColorSpace::LinearRgba;
        g
    };
    let halo = Halo {
        color: blue,
        radius: 12_f32.try_into().unwrap(),
        intensity: 1_f32.try_into().unwrap(),
    };
    let mut ids = Vec::new();
    for i in 0..12 {
        let tile = commands
            .spawn((
                UiTargetCamera(camera),
                Node {
                    position_type: PositionType::Absolute,
                    left: px((i % 4) * 100),
                    top: px((i / 4) * 100),
                    width: px(100),
                    height: px(100),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .id();
        let mut e = commands.spawn((
            ChildOf(tile),
            Node {
                width: px(100),
                height: px(100),
                ..default()
            },
            SdfShape(Shape::circle(32.).unwrap()),
        ));
        if i < 5 {
            let ramp = [
                Ramp::Linear(FRAC_PI_2),
                Ramp::Radial {
                    center: [0.5; 2],
                    extent: Extent::ClosestCorner,
                },
                Ramp::Conic {
                    center: [0.5; 2],
                    start: 0.,
                },
                Ramp::Distance(-32., 0.),
                Ramp::Direction,
            ][i as usize];
            e.insert(SdfGradients {
                fill: Some(gradient(ramp)),
                stroke: None,
            });
        } else if i == 5 {
            e.insert((
                SdfStroke {
                    width: StrokeWidth::Scaled(10_f32.try_into().unwrap()),
                    ..default()
                },
                SdfGradients {
                    fill: None,
                    stroke: Some(gradient(Ramp::Linear(FRAC_PI_2))),
                },
            ));
        } else if i < 8 {
            let mut lights = vec![
                SdfLight::ambient(blue, 0.25).unwrap(),
                SdfLight::disk(
                    red,
                    1.,
                    [0.5, 0.5],
                    if i == 6 { 0. } else { 10. },
                    40.,
                    Falloff::Squared,
                )
                .unwrap(),
            ];
            lights.push(SdfLight::ambient(red, 0.1).unwrap());
            e.insert(SdfLighting {
                lights,
                blend: if i == 6 {
                    LightBlend::Add
                } else {
                    LightBlend::Maximum
                },
            });
        } else {
            let mut fx = SdfEffects::default();
            match i {
                8 => fx.glow = Some(halo),
                9 => fx.shadow = Some(Shadow::new([12., 0.], red, Default::default()).unwrap()),
                10 => fx.blur = 10_f32.try_into().unwrap(),
                _ => {
                    fx.lens = Some(
                        Lens::new(
                            [32., 0.],
                            10.,
                            2_f32.try_into().unwrap(),
                            12_f32.try_into().unwrap(),
                        )
                        .unwrap(),
                    )
                }
            }
            e.insert(fx);
        }
        ids.push(e.id());
    }
    commands.insert_resource(Scene {
        image,
        frame: 0,
        stage: 0,
        ids,
    });
}
fn capture(mut commands: Commands, mut scene: ResMut<Scene>) {
    scene.frame += 1;
    if scene.frame == if scene.stage == 0 { 45 } else { 8 } {
        commands
            .spawn(Screenshot::image(scene.image.clone()))
            .observe(check);
    }
    assert!(scene.frame < 300);
}
#[path = "support/archive.rs"]
mod archive;
fn check(event: On<ScreenshotCaptured>, mut commands: Commands, mut scene: ResMut<Scene>) {
    archive::save(&event.image, &format!("appearance-{:02}", scene.stage));
    let at = |i: u32, x: u32, y: u32| {
        let c = event
            .image
            .get_color_at((i % 4) * 100 + x, (i / 4) * 100 + y)
            .unwrap()
            .to_linear();
        Vec3::new(c.red, c.green, c.blue)
    };
    if scene.stage == 0 {
        if let Some(path) = std::env::var_os("SDF_CAPTURE") {
            event
                .image
                .clone()
                .try_into_dynamic()
                .unwrap()
                .to_rgb8()
                .save(path)
                .unwrap();
        }
        for (i, x, y, t) in [
            (0, 25, 50, 0.255),
            (1, 70, 50, 0.410),
            (2, 75, 50, 0.253),
            (3, 66, 50, 0.516),
            (4, 50, 75, 0.247),
            (5, 82, 50, 0.825),
        ] {
            let c = at(i, x, y);
            assert!(
                c.abs_diff_eq(Vec3::new(1. - t, 0., t), 0.015),
                "coat {i} {c:?}"
            );
        }
        assert!(at(5, 50, 50).abs_diff_eq(Vec3::ONE, 0.01));
        assert!(at(6, 70, 50).abs_diff_eq(Vec3::new(0.35, 0., 0.25), 0.01));
        assert!(at(7, 70, 50).abs_diff_eq(Vec3::new(0.5625, 0., 0.25), 0.01));
        assert!(at(8, 86, 50).z > 0.1);
        assert!(at(9, 88, 50).abs_diff_eq(Vec3::X, 0.01));
        assert!(at(9, 72, 50).abs_diff_eq(Vec3::ONE, 0.01));
        assert!(at(10, 84, 50).y > 0.01 && at(11, 84, 50).y > 0.01);
        assert_eq!(at(11, 15, 50), Vec3::ZERO);
        commands.entity(scene.ids[6]).insert(SdfOcclusion {
            blockers: vec![Blocker::disk([10.5, 0.5], 4.).unwrap()],
            ..default()
        });
        commands.entity(scene.ids[7]).insert(SdfOcclusion {
            blockers: vec![Blocker::disk([20.5, 0.5], 3.).unwrap()],
            ambient_radius: 32_f32.try_into().unwrap(),
            strength: 0.4_f32.try_into().unwrap(),
            ..default()
        });
        let mut radial = SdfGradient::new(
            Ramp::Radial {
                center: [0.25, 0.5],
                extent: Extent::default(),
            },
            vec![Stop::auto(SdfFill::NONE), Stop::auto(SdfFill::default())],
        )
        .unwrap();
        radial.space = bevy::ui::InterpolationColorSpace::LinearRgba;
        commands.entity(scene.ids[1]).insert(SdfGradients {
            fill: Some(radial),
            stroke: None,
        });
        commands.entity(scene.ids[11]).insert(SdfEffects {
            lens: Some(
                Lens::new(
                    [-32., 0.],
                    10.,
                    2_f32.try_into().unwrap(),
                    12_f32.try_into().unwrap(),
                )
                .unwrap(),
            ),
            ..default()
        });
        scene.stage += 1;
        scene.frame = 0;
    } else if scene.stage == 1 {
        assert!(
            at(6, 70, 50).abs_diff_eq(Vec3::new(0.1, 0., 0.25), 0.01),
            "blocked {:?}",
            at(6, 70, 50)
        );
        assert!(at(6, 30, 50).abs_diff_eq(Vec3::new(0.35, 0., 0.25), 0.01));
        assert!(at(7, 70, 50).abs_diff_eq(Vec3::new(0.06, 0., 0.15), 0.01));
        let v = at(1, 37, 50);
        assert!(v.abs_diff_eq(Vec3::splat(0.25), 0.015), "off-center {v:?}");
        assert!(at(11, 15, 50).y > 0.01 && at(11, 84, 50).y == 0.);
        let red = SdfFill::solid(LinearRgba::new(1., 0., 0., 1.)).unwrap();
        let blue = SdfFill::solid(LinearRgba::new(0., 0., 1., 1.)).unwrap();
        let at_center = |color| Stop {
            position: StopPosition::Fraction(0.5),
            ..Stop::auto(color)
        };
        let split = SdfGradient::new(
            Ramp::Linear(FRAC_PI_2),
            vec![at_center(red), at_center(blue)],
        )
        .unwrap();
        commands.entity(scene.ids[10]).insert(SdfGradients {
            fill: Some(split),
            stroke: None,
        });
        let tail = SdfLight::disk(
            SdfFill::default(),
            0.05,
            [100.5, 0.5],
            0.,
            10.,
            Falloff::Inverse,
        )
        .unwrap();
        for (i, mode) in [
            LightMode::Direct,
            LightMode::Accumulated,
            LightMode::Grouped(3.try_into().unwrap()),
        ]
        .into_iter()
        .enumerate()
        {
            commands
                .entity(scene.ids[i])
                .remove::<SdfGradients>()
                .insert((
                    SdfLighting {
                        lights: vec![tail; 55],
                        ..default()
                    },
                    mode,
                ));
        }
        commands
            .entity(scene.ids[3])
            .remove::<SdfGradients>()
            .insert((
                SdfLighting {
                    lights: vec![tail; 55],
                    ..default()
                },
                SdfOcclusion {
                    blockers: vec![Blocker::disk([70.5, 0.5], 10.).unwrap()],
                    softness: 5_f32.try_into().unwrap(),
                    ..default()
                },
            ));
        scene.stage += 1;
        scene.frame = 0;
    } else if scene.stage == 2 {
        let blend = at(10, 50, 50);
        assert!(
            blend.x > 0.1 && blend.z > 0.1 && (blend.x + blend.z - 1.).abs() < 0.02,
            "unfiltered split {blend}"
        );
        assert!(at(10, 30, 50).x > 0.98 && at(10, 70, 50).z > 0.98);
        for i in 0..3 {
            let c = at(i, 50, 50);
            assert!(c.abs_diff_eq(Vec3::splat(0.25), 0.01), "mode {i} {c:?}");
        }
        assert_eq!(at(3, 50, 50), Vec3::ZERO);
        for &id in &scene.ids {
            commands
                .entity(id)
                .remove::<(SdfGradients, SdfLighting, SdfEffects, SdfOcclusion)>();
        }
        scene.stage += 1;
        scene.frame = 0;
        let red = SdfFill::solid(LinearRgba::new(1., 0., 0., 1.)).unwrap();
        let blue = SdfFill::solid(LinearRgba::new(0., 0., 1., 1.)).unwrap();
        let mut mask = SdfMask::new([2, 1], vec![SdfFill::NONE, red]).unwrap();
        mask.strength = 1_f32.try_into().unwrap();
        commands.entity(scene.ids[0]).insert(mask);
        commands.entity(scene.ids[1]).insert(SdfEffects {
            grid: Some(bevy::sdf_ui::Grid::new([16.; 2], [0.5; 2], 2., red).unwrap()),
            ..default()
        });
        commands.entity(scene.ids[2]).insert(SdfEffects {
            fog: Some(Fog::new([0.5; 2], 20., blue, Falloff::Linear).unwrap()),
            ..default()
        });
        commands.entity(scene.ids[3]).insert(SdfEffects {
            bloom: Some(Halo {
                color: red,
                radius: 12_f32.try_into().unwrap(),
                intensity: 1_f32.try_into().unwrap(),
            }),
            ..default()
        });
        let mut displaced = SdfMask::new(
            [1, 1],
            vec![SdfFill::solid(LinearRgba::new(1., 0.5, 0.5, 1.)).unwrap()],
        )
        .unwrap();
        displaced.set_displacement([10., 0., 0.]).unwrap();
        commands.entity(scene.ids[4]).insert(displaced);
    } else if scene.stage == 3 {
        assert_eq!(at(0, 40, 50), Vec3::ZERO);
        assert_eq!(at(0, 60, 50), Vec3::X);
        assert_eq!(at(1, 50, 50), Vec3::X);
        assert_eq!(at(1, 58, 58), Vec3::ONE);
        assert_eq!(at(2, 70, 50), Vec3::Z);
        assert_eq!(at(2, 50, 50), Vec3::ONE);
        assert!(at(3, 86, 50).x > 0.01);
        let falloff: Vec<_> = (82..89).map(|x| at(3, x, 50).x).collect();
        assert!(
            falloff.windows(2).all(|pair| pair[0] > pair[1]),
            "stepped bloom {falloff:?}"
        );
        assert_eq!(at(4, 86, 50), Vec3::ONE);
        assert_eq!(at(4, 22, 50), Vec3::ZERO);
        for &id in &scene.ids {
            commands.entity(id).remove::<(SdfEffects, SdfMask)>();
        }
        scene.stage += 1;
        scene.frame = 0;
    } else {
        for i in 0..12 {
            assert!(at(i, 50, 50).abs_diff_eq(Vec3::ONE, 0.01));
            assert_eq!(at(i, 90, 50), Vec3::ZERO);
        }
        println!("All twelve appearance and removal cases passed");
        commands.write_message(AppExit::Success);
    }
}
