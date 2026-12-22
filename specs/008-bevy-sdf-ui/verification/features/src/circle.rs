//! Metal smoke check for the isolated feature consumer.
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
    sdf::Shape,
    sdf_ui::{SdfFill, SdfShape},
    sdf_ui_render::SdfUiCamera,
};

fn main() -> AppExit {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: (400, 300).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::BLACK))
        .add_systems(Startup, setup)
        .add_systems(Update, capture)
        .run()
}
fn setup(mut commands: Commands) {
    let camera = commands.spawn(SdfUiCamera).id();
    commands.spawn((
        UiTargetCamera(camera),
        Node {
            width: px(200),
            height: px(200),
            overflow: Overflow::clip(),
            ..default()
        },
        children![
            (
                Node {
                    width: px(200),
                    height: px(200),
                    ..default()
                },
                UiTransform::from_xy(px(70), px(0)),
                SdfShape(Shape::circle(60.).unwrap()),
                SdfFill::solid(LinearRgba::new(0., 1., 0., 1.)).unwrap()
            ),
            (
                FixedNode,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(260),
                    top: px(40),
                    width: px(40),
                    height: px(40),
                    ..default()
                },
                SdfShape(Shape::circle(16.).unwrap()),
            )
        ],
    ));
}

fn capture(mut commands: Commands, mut frame: Local<u32>) {
    *frame += 1;
    if *frame == 60 {
        commands.spawn(Screenshot::primary_window()).observe(check);
    }
    if *frame == 300 {
        panic!("No screenshot received");
    }
}
fn check(
    event: On<ScreenshotCaptured>,
    mut commands: Commands,
    mut leaf: Single<(&mut SdfShape, &mut SdfFill), Without<FixedNode>>,
    mut parent: Single<&mut UiTransform, With<UiTargetCamera>>,
) {
    let image = &event.image;
    // A fixed descendant escapes both the 200px clip and the later rotation.
    let fixed = image
        .get_color_at(image.width() * 280 / 400, image.height() * 60 / 300)
        .unwrap()
        .to_linear();
    assert!(
        fixed.red > 0.98 && fixed.green > 0.98 && fixed.blue > 0.98,
        "{fixed:?}"
    );
    if matches!(leaf.0 .0, Shape::Rectangle(..)) {
        // The parent pivot is (100,100). After the quarter turn the box
        // is centered at (100,170) and the clip ends at y = 200.
        for (x, y, want) in [
            (100, 170, 0.5),
            (100, 195, 0.5),
            (100, 205, 0.),
            (125, 170, 0.),
            (170, 100, 0.),
        ] {
            let c = image
                .get_color_at(image.width() * x / 400, image.height() * y / 300)
                .unwrap()
                .to_linear();
            println!("edited ({x},{y}) {c:?}");
            assert!(c.red < 0.02 && c.blue < 0.02 && (c.green - want).abs() < 0.02);
        }
        commands.write_message(AppExit::Success);
        return;
    }
    for (x, y, green) in [
        (170, 100, true),
        (115, 100, true),
        (105, 100, false),
        (198, 100, true),
        (205, 100, false),
        (170, 165, false),
    ] {
        let c = image
            .get_color_at(image.width() * x / 400, image.height() * y / 300)
            .unwrap()
            .to_linear();
        println!("({x},{y}) {c:?}");
        assert!(
            c.red < 0.02
                && c.blue < 0.02
                && (if green {
                    c.green > 0.98
                } else {
                    c.green < 0.02
                })
        );
    }
    leaf.0 .0 = Shape::rectangle(100., 40.).unwrap();
    *leaf.1 = SdfFill::solid(LinearRgba::new(0., 1., 0., 0.5)).unwrap();
    parent.rotation = Rot2::degrees(90.);
    commands.spawn(Screenshot::primary_window()).observe(check);
}
