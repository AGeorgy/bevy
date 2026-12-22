//! Pan with a drag, zoom with the wheel or pinch, and press R to reset.
//! Use the arrow keys to change the disk radius.

use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit},
    prelude::*,
    sdf::Shape,
    sdf_ui::{SdfFill, SdfShape},
    sdf_ui_render::SdfUiCamera,
};

#[path = "sdf_ui_showcase/navigation.rs"]
mod navigation;

#[derive(Component)]
struct Canvas;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(Color::srgb(0.035, 0.055, 0.10)))
        .add_systems(Startup, setup)
        .add_systems(Update, navigate)
        .run();
}

fn setup(mut commands: Commands) {
    let camera = commands.spawn(SdfUiCamera).id();
    commands.spawn((
        UiTargetCamera(camera),
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Canvas,
            Node {
                width: px(320),
                height: px(240),
                overflow: Overflow::clip(),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            UiTransform::from_rotation(Rot2::degrees(-12.)),
            children![(
                Node {
                    width: px(200),
                    height: px(200),
                    ..default()
                },
                UiTransform::from_xy(px(92), px(0)),
                SdfShape(Shape::circle(100.).unwrap()),
                SdfFill::solid(LinearRgba::new(0.025, 0.62, 0.88, 1.)).unwrap(),
            )]
        )],
    ));
}

fn navigate(
    mut view: Local<navigation::Navigation>,
    mut canvas: Single<&mut UiTransform, With<Canvas>>,
    mut shape: Single<&mut SdfShape>,
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    touches: Res<Touches>,
) {
    let center = window.size() * 0.5;
    if buttons.pressed(MouseButton::Left) {
        view.pan(motion.delta);
    }
    if let Some(cursor) = window.cursor_position() {
        let rate = match scroll.unit {
            MouseScrollUnit::Line => 0.12,
            MouseScrollUnit::Pixel => 0.002,
        };
        view.zoom_at(cursor - center, bevy::math::ops::exp(scroll.delta.y * rate));
    }
    let mut fingers = touches.iter();
    if let Some(first) = fingers.next() {
        if let Some(second) = fingers.next() {
            let span = first.position() - second.position();
            let previous = (span - first.delta() + second.delta()).length();
            if previous > 0. {
                view.zoom_at(
                    (first.position() + second.position()) * 0.5 - center,
                    span.length() / previous,
                );
            }
        } else {
            view.pan(first.delta());
        }
    }
    if keys.just_pressed(KeyCode::KeyR) {
        view.reset_view();
        shape.0 = Shape::circle(100.).unwrap();
    }
    let step = i32::from(keys.just_pressed(KeyCode::ArrowUp))
        - i32::from(keys.just_pressed(KeyCode::ArrowDown));
    if step != 0
        && let Shape::Circle(radius) = shape.0
    {
        view.selected = Some(0);
        shape.0 = Shape::circle((radius.get() + step as f32 * 5.).max(0.)).unwrap();
    }
    canvas.translation = Val2::px(view.offset.x, view.offset.y);
    canvas.scale = Vec2::splat(view.zoom);
}
