//! Check stroke placement using physical pixel centers on an offscreen target.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    sdf::Shape,
    sdf_ui::{SdfAntialias, SdfFill, SdfStroke, StrokeAlignment, StrokeWidth},
    sdf_ui_render::SdfUiCamera,
};

#[derive(Resource)]
struct Probe {
    image: Handle<Image>,
    stage: u32,
    frame: u32,
}

fn main() -> AppExit {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(Color::BLACK))
        .add_systems(Startup, setup)
        .add_systems(Update, capture)
        .run()
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(256, 256, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((SdfUiCamera, RenderTarget::Image(image.clone().into())))
        .id();
    commands.spawn((
        UiTargetCamera(camera),
        Node {
            width: px(256),
            height: px(256),
            ..default()
        },
        UiTransform {
            rotation: Rot2::degrees(45.),
            scale: Vec2::new(2., 1.),
            ..default()
        },
        bevy::sdf_ui::SdfShape(Shape::rectangle(60., 60.).unwrap()),
        SdfFill::NONE,
        SdfStroke {
            paint: SdfFill::default(),
            width: StrokeWidth::Fixed(4_f32.try_into().unwrap()),
            ..default()
        },
        SdfAntialias(0_f32.try_into().unwrap()),
    ));
    commands.insert_resource(Probe {
        image,
        stage: 0,
        frame: 0,
    });
}
fn capture(mut commands: Commands, mut probe: ResMut<Probe>) {
    probe.frame += 1;
    if probe.frame == 45 {
        commands
            .spawn(Screenshot::image(probe.image.clone()))
            .observe(check);
    }
    assert!(probe.frame < 300);
}
fn check(
    event: On<ScreenshotCaptured>,
    mut commands: Commands,
    mut probe: ResMut<Probe>,
    mut stroke: Single<&mut SdfStroke>,
    mut transform: Single<&mut UiTransform, With<SdfStroke>>,
    mut shape: Single<&mut bevy::sdf_ui::SdfShape>,
) {
    let (lo, hi) = [
        (-2., 2.),
        (-4., 4.),
        (-4., 0.),
        (0., 4.),
        (0., 0.),
        (-2., 2.),
        (-2., 2.),
        (-2., 2.),
    ][probe.stage as usize];
    let mut count = 0;
    for y in 0..256 {
        for x in 0..256 {
            let p = Vec2::new(x as f32 - 127.5, y as f32 - 127.5);
            let q = if probe.stage == 0 || probe.stage >= 6 {
                Rot2::degrees(-45.) * p
            } else {
                p
            };
            if probe.stage < 6
                && (q.y.abs() > 12. || q.x < 0. || (probe.stage == 5 && q.y.abs() > 0.51))
            {
                continue;
            }
            let d = match probe.stage {
                6 => Shape::ellipse(60., 18.)
                    .unwrap()
                    .distance(q.to_array())
                    .unwrap(),
                7 => Shape::ellipse(30., 18.)
                    .unwrap()
                    .distance([q.x * 0.5, q.y])
                    .unwrap(),
                _ => q.x - 60.,
            };
            if (d.abs() - 2.).abs() < 0.01 {
                continue;
            }
            let expected = d >= lo && d < hi;
            let c = event.image.get_color_at(x, y).unwrap().to_linear();
            assert!(
                (c.green - if expected { 1. } else { 0. }).abs() < 0.02,
                "stage {} at {x},{y} distance {d} got {c:?}",
                probe.stage
            );
            count += 1;
        }
    }
    println!("stage {} passed {count} samples", probe.stage);
    transform.rotation = Rot2::IDENTITY;
    match probe.stage {
        0 => stroke.width = StrokeWidth::Scaled(4_f32.try_into().unwrap()),
        1 => {
            stroke.width = StrokeWidth::Fixed(4_f32.try_into().unwrap());
            stroke.alignment = StrokeAlignment::Inner;
        }
        2 => stroke.alignment = StrokeAlignment::Outer,
        3 => stroke.width = StrokeWidth::Fixed(0_f32.try_into().unwrap()),
        4 => {
            shape.0 = Shape::circle(30.).unwrap();
            stroke.width = StrokeWidth::Fixed(4_f32.try_into().unwrap());
            stroke.alignment = StrokeAlignment::Center;
        }
        5 => {
            shape.0 = Shape::ellipse(30., 18.).unwrap();
            transform.rotation = Rot2::degrees(45.);
        }
        6 => {
            transform.rotation = Rot2::degrees(45.);
            stroke.width = StrokeWidth::Scaled(4_f32.try_into().unwrap());
        }
        _ => {
            commands.write_message(AppExit::Success);
        }
    }
    probe.stage += 1;
    probe.frame = 0;
}
