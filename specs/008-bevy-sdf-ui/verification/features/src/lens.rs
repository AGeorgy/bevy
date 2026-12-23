//! Case 10. Separate color channels make the two actual ramps observable.
use bevy::{prelude::*, sdf::Shape, sdf_ui::*, sdf_ui_render::capture::Capture};
#[allow(
    dead_code,
    reason = "This probe uses only the shared shape and setup routines."
)]
#[path = "../../../../../examples/shared/sdf_ui/capture.rs"]
mod capture;
#[path = "support/gate.rs"]
mod gate;
#[path = "../../../../../crates/bevy_sdf_ui_render/tests/support/oracle.rs"]
mod oracle;

const POSES: [(f32, f32); 7] = [
    (-3., 0.),
    (-3., 0.00001),
    (-3., 0.5),
    (-3., 1.),
    (0., 1.),
    (3., 1.),
    (-3., 0.),
];
const WIDTH: [f32; 3] = [0.5, 3., 0.];
#[derive(Component)]
struct Subject;

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    if std::env::args().nth(2).as_deref() == Some("filled") {
        return filled(&mode);
    }
    let mut baseline = Vec::new();
    gate::run::<7>(
        &mode,
        "lens",
        [256, 832],
        Color::NONE,
        setup,
        move_lens,
        |frame, step| {
            if step == 0 {
                baseline.clone_from(frame.data.as_ref().unwrap());
            }
            check(frame, step, &baseline);
        },
    );
}
fn setup(world: &mut World, camera: Entity) {
    let paint = |r, g, b| SdfFill::solid(LinearRgba::new(r, g, b, 1.)).unwrap();
    // Independently painted sharp blue/green checker under the first three rows.
    for y in 0..6 {
        for x in 0..4 {
            world.spawn((
                UiTargetCamera(camera),
                gate::node(
                    Vec2::splat(64.),
                    Vec2::new(32. + 64. * x as f32, 32. + 64. * y as f32),
                ),
                SdfShape(Shape::rectangle(64., 64.).unwrap()),
                SdfAntialias(0_f32.try_into().unwrap()),
                if (x + y) % 2 == 0 {
                    paint(0., 0., 1.)
                } else {
                    paint(0., 1., 0.)
                },
            ));
        }
    }
    world.spawn((
        UiTargetCamera(camera),
        gate::node(Vec2::splat(64.), Vec2::new(64., 800.)),
        UiTransform::from_xy(px(0.5), px(0.5)),
        Subject,
        SdfShape(Shape::segment([-24., -7.], [24., -7.], 0.).unwrap()),
        SdfFill::NONE,
        SdfStroke {
            width: StrokeWidth::Scaled(0.25_f32.try_into().unwrap()),
            paint: SdfFill::default(),
            ..default()
        },
        SdfEffects::default(),
    ));
    for row in 0..6 {
        for col in 0..2 {
            let at = Vec2::new(64. + 128. * col as f32, 64. + 128. * row as f32);
            let (shape, stroke) = capture::lens_subject(col == 1, Some(WIDTH[row % 3])).unwrap();
            let mut stroke = stroke.unwrap();
            let fill = if row >= 3 {
                // Red is the surviving opaque fill (inner coverage). Adding
                // the green stroke recovers the outer coverage, even below 50%.
                stroke.paint = paint(0., 1., 0.);
                paint(1., 0., 0.)
            } else {
                SdfFill::NONE
            };
            // Only the triangle has a clip. Its left edge cuts through the
            // lens center at the start of the sweep.
            let mut item = world.spawn_empty();
            let id = item.id();
            let position = if col == 1 {
                let clip = world
                    .spawn((
                        UiTargetCamera(camera),
                        Node {
                            overflow: Overflow::clip(),
                            ..gate::node(Vec2::new(36., 128.), at + Vec2::X * 6.)
                        },
                    ))
                    .id();
                world.entity_mut(id).insert(ChildOf(clip));
                Vec2::new(12., 64.)
            } else {
                item.insert(UiTargetCamera(camera));
                at
            };
            world.entity_mut(id).insert((
                gate::node(Vec2::splat(32.), position),
                UiTransform {
                    scale: Vec2::splat(4.),
                    translation: Val2::px(0.5, 0.5),
                    ..default()
                },
                Subject,
                SdfShape(shape),
                fill,
                stroke,
                SdfEffects::default(),
            ));
        }
    }
}
fn move_lens(world: &mut World, step: usize) {
    let (x, strength) = POSES[step];
    let mut lens = Lens::new(
        [x, -7.],
        5.,
        2_f32.try_into().unwrap(),
        1_f32.try_into().unwrap(),
    )
    .unwrap();
    lens.strength = strength.try_into().unwrap();
    for mut effects in world
        .query_filtered::<&mut SdfEffects, With<Subject>>()
        .iter_mut(world)
    {
        effects.lens = (step != 0 && step != 6).then_some(lens);
    }
}
fn check(frame: &Image, step: usize, baseline: &[u8]) {
    let (x0, strength) = POSES[step];
    let pixels = frame.data.as_ref().unwrap();
    // The open path has one outer transition on either side of an unsigned distance.
    let center = 4 * (256 * 793 + 64);
    let expected = (255. * (0.5 + 0.125 / (1. + 2. * strength))).round() as u8;
    println!("open center {} expected {expected}", pixels[center]);
    assert!(pixels[center..center + 4]
        .iter()
        .all(|&v| v.abs_diff(expected) <= 1));
    let mut errors = [0; 6];
    for y in 0..768 {
        let row = y / 128;
        for x in 0..256 {
            let u = (x % 128) as f64 - 64.;
            let d = 36. - (y % 128) as f64;
            let clipped = x >= 128 && !(-12.0..24.).contains(&u);
            let radius = (u - 4. * f64::from(x0)).hypot(d);
            let j = 4 * (256 * y + x);
            if radius >= 24. {
                assert_eq!(
                    &pixels[j..j + 4],
                    &baseline[j..j + 4],
                    "Changed outside lens at {x},{y}"
                );
            }
            // Both silhouettes have the same horizontal edge across this
            // strip. The closest point stays on it throughout both ramps.
            if !clipped && (u.abs() > 15. || d.abs() > 12.) {
                continue;
            }
            let lens = (0.5 - (radius - 20.) / 8.).clamp(0., 1.) * f64::from(strength);
            let spread = 1. + 8. * lens;
            let [inner, outer] = if clipped {
                [0.; 2]
            } else {
                oracle::lens_ramps(d, f64::from(WIDTH[row % 3]) * 4., spread)
            };
            let a = outer - inner;
            let expected = if row >= 3 {
                [inner, a, 0., outer]
            } else if (x / 64 + y / 64) % 2 == 0 {
                [a, a, 1., 1.]
            } else {
                [a, 1., a, 1.]
            };
            let actual = &pixels[j..j + 4];
            if actual
                .iter()
                .zip(expected)
                .any(|(&v, e)| v.abs_diff((e * 255.).round() as u8) > 1)
            {
                if errors[row] == 0 {
                    println!(
                        "({x},{y}) d={d} spread={spread} expected {expected:?} got {actual:?}"
                    );
                }
                errors[row] += 1;
            }
        }
    }
    println!("lens {step} {errors:?}");
    assert_eq!(errors, [0; 6]);
}
fn filled(mode: &str) {
    gate::run::<3>(
        mode,
        "filled",
        [64, 64],
        Color::BLACK,
        |world, camera| {
            capture::setup(
                world,
                camera,
                &Capture {
                    case: "audit-10".into(),
                    size: [64, 64],
                    frame: 0,
                },
            )
            .unwrap();
        },
        |world, step| {
            for mut fx in world.query::<&mut SdfEffects>().iter_mut(world) {
                fx.lens = Some(
                    Lens::new(
                        [if step == 1 { 10. } else { 0. }, 0.],
                        8.,
                        3_f32.try_into().unwrap(),
                        4_f32.try_into().unwrap(),
                    )
                    .unwrap(),
                );
            }
        },
        |frame, step| {
            for y in 0..64 {
                for x in 0..64 {
                    let [u, v] = [x, y].map(|axis| (axis as f64 - 31.5) / 2.);
                    let value = oracle::reference(
                        "audit-10",
                        u,
                        v,
                        2.,
                        if step == 1 {
                            core::f64::consts::FRAC_PI_2
                        } else {
                            0.
                        },
                    )[0];
                    assert!(
                        frame.data.as_ref().unwrap()[(64 * y + x) * 4]
                            .abs_diff((255. * value).round() as u8)
                            <= 1
                    );
                }
            }
        },
    );
}
