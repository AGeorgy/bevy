//! Hard coverage comparison for all 44 reset shapes.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    sdf::{CornerProfile, PolygonRadius, Shape},
    sdf_ui::{SdfAntialias, SdfFill, SdfShape, SdfStroke, StrokeWidth},
    sdf_ui_render::SdfUiCamera,
};
#[allow(
    dead_code,
    reason = "Readback uses only the reset settings of the interactive editor."
)]
#[path = "../../../../../examples/shared/sdf_ui/catalogue.rs"]
mod catalogue;
#[derive(Resource)]
struct Scene {
    image: Handle<Image>,
}

mod support;
fn main() -> AppExit {
    let mut app = support::app();
    app.add_systems(Startup, setup).add_systems(Update, capture);
    support::run(app)
}
fn entry(i: usize) -> Shape {
    use bevy::sdf::{CornerProfile, Length};
    let a = [-40., 0.];
    let b = [40., 0.];
    match i {
        0..44 => catalogue::example(i + 1).unwrap(),
        44..48 => {
            let style = [
                CornerProfile::Circular,
                CornerProfile::Parabolic,
                CornerProfile::Cosine,
                CornerProfile::Cubic,
            ][i - 44];
            let setback = style.setback(Length::try_from(14.).unwrap()).unwrap().get();
            Shape::profiled_box(100., 100., [setback; 4], style).unwrap()
        }
        48 => Shape::quad([[-30., -30.], [35., -20.], [40., 30.], [-20., 10.]]).unwrap(),
        49 => Shape::polyline(&[[-40., -40.], [40., 40.], [-40., 40.], [40., -40.]], 0.).unwrap(),
        50 => Shape::half_plane([0.; 2], 0.5).unwrap(),
        51 => Shape::corner([0.; 2], 0.4).unwrap(),
        52 => Shape::ring(50., 10., 0., core::f32::consts::PI).unwrap(),
        53 => Shape::cubic([a, [-20., -60.], [20., 60.], b], 0.2).unwrap(),
        54 => Shape::dashed(a, b, 100., 0., 0., 0.).unwrap(),
        55 => Shape::quadratic(a, b, a, 0.).unwrap(),
        56..59 => Shape::circle(22.).unwrap(),
        59 => Shape::circle(10.).unwrap(),
        60..63 => Shape::rectangle(72., 30.).unwrap(),
        _ => Shape::capsule([19., 0.], [38., 0.], 5.).unwrap(),
    }
}
fn changes(i: usize) -> Vec<bevy::sdf::modifiers::Modifier> {
    use bevy::sdf::modifiers::Modifier as M;
    match i {
        56 => vec![M::offset(8.).unwrap(), M::shell(4.).unwrap()],
        57 => vec![M::shell(4.).unwrap(), M::offset(8.).unwrap()],
        58 => vec![M::bands(14., 2., 4.).unwrap()],
        59 => vec![M::grid([32., 32.], [4., 5.]).unwrap()],
        60 => vec![M::wave(8., 40., 1.).unwrap()],
        61 => vec![M::twist(0.03).unwrap()],
        62 => vec![M::bend(0.02).unwrap(), M::mirror(0.).unwrap()],
        63 => vec![M::polar(7, 0.2).unwrap()],
        _ => Vec::new(),
    }
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(8 * 64, 8 * 64, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((SdfUiCamera, RenderTarget::Image(image.clone().into())))
        .id();
    for i in 0..catalogue::COUNT + 20 {
        let shape = entry(i);
        let tile = commands
            .spawn((
                UiTargetCamera(camera),
                Node {
                    position_type: PositionType::Absolute,
                    left: px((i % 8) as f32 * 64.),
                    top: px((i / 8) as f32 * 64.),
                    width: px(64),
                    height: px(64),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .id();
        let open = shape.is_open();
        let mut item = commands.spawn((
            ChildOf(tile),
            Node {
                width: px(64),
                height: px(64),
                ..default()
            },
            UiTransform::from_scale(Vec2::splat(0.5)),
            SdfShape(shape),
            SdfAntialias(0_f32.try_into().unwrap()),
        ));
        if i >= 56 {
            item.insert(bevy::sdf_ui::SdfModifiers(changes(i)));
        }
        if open {
            item.insert(SdfStroke {
                paint: if i == 49 {
                    SdfFill::solid(LinearRgba::new(1., 1., 1., 0.5)).unwrap()
                } else {
                    SdfFill::default()
                },
                width: StrokeWidth::Scaled(6_f32.try_into().unwrap()),
                ..default()
            });
        }
    }
    commands.insert_resource(Scene { image });
}
fn capture(mut commands: Commands, scene: Res<Scene>, mut frame: Local<u32>) {
    *frame += 1;
    if *frame == 12 {
        commands
            .spawn(Screenshot::image(scene.image.clone()))
            .observe(|event: On<ScreenshotCaptured>, mut commands: Commands| {
                check(event.image.clone());
                commands.write_message(AppExit::Success);
            });
    }
    assert!(*frame < 300);
}
fn check(image: Image) {
    let mut failures = 0;
    let mut checked = 0;
    if let Some(path) = std::env::var_os("SDF_CAPTURE") {
        image
            .clone()
            .try_into_dynamic()
            .unwrap()
            .to_rgb8()
            .save(path)
            .unwrap();
    }
    for i in 0..catalogue::COUNT + 20 {
        let s = entry(i);
        let modifiers = changes(i);
        let mut wrong = 0;
        for y in 0..64 {
            for x in 0..64 {
                let p = [x as f32 * 2. - 63., y as f32 * 2. - 63.];
                let d = s.modified_distance(p, &modifiers).unwrap_or(f32::INFINITY)
                    - if s.is_open() { 3. } else { 0. };
                if d.abs() < 0.01 {
                    continue;
                }
                let color = image
                    .get_color_at((i as u32 % 8) * 64 + x, (i as u32 / 8) * 64 + y)
                    .unwrap()
                    .to_linear();
                checked += 1;
                if (color.green
                    - if d < 0. {
                        if i == 49 {
                            0.5
                        } else {
                            1.
                        }
                    } else {
                        0.
                    })
                .abs()
                    > 0.02
                {
                    if wrong == 0 {
                        println!(
                            "Q{}: first mismatch {p:?}, distance {d} color {color:?}",
                            i + 1
                        );
                    }
                    wrong += 1;
                }
            }
        }
        failures += wrong;
    }
    println!("{checked} samples, {failures} mismatches");
    assert_eq!(failures, 0);
}
