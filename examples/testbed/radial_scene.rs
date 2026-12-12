//! Radial gradient references. Each 240-unit tile uses the same local origin.
use super::Scene;
use bevy::{prelude::*, ui::ColorStop};

pub(super) fn setup(mut commands: Commands) {
    commands.spawn((Camera2d, DespawnOnExit(Scene::RadialFocus)));
    for row in 0..2 {
        for col in 0..5 {
            let stops = match col {
                2 | 3 => vec![
                    ColorStop::new(Color::BLACK, percent(0)).with_hint(if col == 2 {
                        0.25
                    } else {
                        0.5
                    }),
                    ColorStop::new(Color::WHITE, percent(if col == 3 { 125 } else { 100 })),
                ],
                _ => vec![
                    Color::WHITE.into(),
                    Color::srgba(0., 0., 1., if col == 1 || col == 4 { 0.5 } else { 1. }).into(),
                    Color::BLACK.into(),
                ],
            };
            let gradient = RadialGradient {
                shape: RadialGradientShape::Circle(px(60)),
                focal_offset: if row == 0 {
                    default()
                } else {
                    UiPosition::CENTER.at_px(-20., -10.)
                },
                color_space: InterpolationColorSpace::LinearRgba,
                stops,
                ..default()
            };
            let mut layers = vec![gradient.into()];
            if col == 4 {
                layers.insert(
                    0,
                    LinearGradient::to_top_right(vec![Color::WHITE.into(), Color::BLACK.into()])
                        .into(),
                );
                layers.push(
                    LinearGradient::to_top_left(vec![
                        Color::NONE.into(),
                        Color::srgba(1., 0., 0., 0.4).into(),
                    ])
                    .into(),
                );
            }
            let mut sample = commands.spawn((
                DespawnOnExit(Scene::RadialFocus),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(col * 240),
                    top: px(row * 240),
                    width: px(240),
                    height: px(240),
                    ..default()
                },
                BackgroundGradient(layers),
            ));
            if row == 0 && col == 0 {
                sample.insert(Adjustable);
            }
        }
    }

    let oval = RadialGradient {
        shape: RadialGradientShape::Ellipse(px(80), px(40)),
        focal_offset: UiPosition::CENTER.at_px(30., -10.),
        stops: vec![
            Color::WHITE.into(),
            Color::srgb(0., 0., 1.).into(),
            Color::BLACK.into(),
        ],
        color_space: InterpolationColorSpace::LinearRgba,
        ..default()
    };
    for col in 0..5 {
        let root = commands
            .spawn((
                DespawnOnExit(Scene::RadialFocus),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(col * 240),
                    top: px(480),
                    width: px(240),
                    height: px(240),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .id();
        if col == 0 || col == 4 {
            let mut g = oval.clone();
            if col == 4 {
                g.focal_offset = UiPosition::CENTER.at_px(0., -39.);
            }
            let mut sample = commands.spawn((
                ChildOf(root),
                Node {
                    width: px(240),
                    height: px(240),
                    ..default()
                },
                BackgroundGradient::from(g),
            ));
            if col == 0 {
                sample.insert(Adjustable);
            }
        } else {
            // The outer clip contains the whole rotated border. Cancel its scale
            // so the inner crop has the same screen coordinates as the control.
            let root = if col == 3 {
                let wrapper = Node {
                    width: px(240),
                    height: px(240),
                    ..default()
                };
                let outer = commands
                    .spawn((
                        ChildOf(root),
                        Node {
                            overflow: Overflow::clip(),
                            ..wrapper.clone()
                        },
                        UiTransform::from_scale(Vec2::splat(2.)),
                    ))
                    .id();
                // The scaled crop starts at the tile origin. Narrowing it to 55
                // logical units gives the same visible width as the 110-unit crop.
                let scaled = commands
                    .spawn((
                        ChildOf(outer),
                        ScaledClip,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(60),
                            top: px(60),
                            width: px(120),
                            height: px(120),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                    ))
                    .id();
                commands
                    .spawn((
                        ChildOf(scaled),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(-60),
                            top: px(-60),
                            ..wrapper
                        },
                        UiTransform::from_scale(Vec2::splat(0.5)),
                    ))
                    .id()
            } else {
                root
            };
            let mut parent = commands.spawn((
                ChildOf(root),
                Node {
                    width: px(if col == 3 { 110 } else { 240 }),
                    height: px(240),
                    flex_shrink: 0.,
                    overflow: Overflow::clip(),
                    ..default()
                },
            ));
            if col == 3 {
                parent.insert(ClipParent);
            }
            let id = parent.id();
            let mut border = commands.spawn((
                ChildOf(id),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(40),
                    top: px(80),
                    width: px(160),
                    height: px(80),
                    border: UiRect::all(px(14)),
                    border_radius: BorderRadius::all(px(24)),
                    ..default()
                },
                BorderGradient::from(oval.clone()),
            ));
            if col >= 2 {
                border.insert((Rotated, UiTransform::from_rotation(Rot2::degrees(15.))));
            }
        }
    }
}

#[derive(Component)]
pub(super) struct ClipParent;
#[derive(Component)]
pub(super) struct ScaledClip;
#[derive(Component)]
pub(super) struct Rotated;

#[derive(Component)]
pub(super) struct Adjustable;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Mode {
    Centered,
    Shifted,
    Offset,
    ShiftedOffset,
    Wide,
    Narrow,
    Original,
    Contact,
    Smaller,
    Collapsed,
}

pub(super) fn labels(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(Scene::RadialFocus),
        Node { position_type:PositionType::Absolute,left:px(12),bottom:px(2),..default() },
        Text::new("1 Reset   2 Shift   3 Offset   4 Both   5/6 Width   7 Original   8 Rim   9 Shrink   0 Collapse   C Clip / show / hide   Space Editor"),
        TextFont {font_size:FontSize::Px(14.),..default()},
    ));
}

pub(super) fn controls(
    keys: Res<ButtonInput<KeyCode>>,
    mut samples: Query<(&mut Node, &mut BackgroundGradient), With<Adjustable>>,
    mut clips: Query<&mut Node, (With<ClipParent>, Without<Adjustable>)>,
) {
    use Mode::*;
    if keys.just_pressed(KeyCode::KeyC) {
        for mut node in &mut clips {
            node.width = if node.width == px(110) {
                px(240)
            } else if node.width == px(240) {
                px(0)
            } else {
                px(110)
            };
        }
    }
    for (mode, key) in [
        (Centered, KeyCode::Digit1),
        (Shifted, KeyCode::Digit2),
        (Offset, KeyCode::Digit3),
        (ShiftedOffset, KeyCode::Digit4),
        (Wide, KeyCode::Digit5),
        (Narrow, KeyCode::Digit6),
        (Original, KeyCode::Digit7),
        (Contact, KeyCode::Digit8),
        (Smaller, KeyCode::Digit9),
        (Collapsed, KeyCode::Digit0),
    ] {
        if keys.just_pressed(key) {
            for (mut node, mut bg) in &mut samples {
                configure(&mut node, &mut bg, mode);
            }
        }
    }
}

pub(super) fn configure(node: &mut Node, bg: &mut BackgroundGradient, mode: Mode) {
    use Mode::*;
    let Gradient::Radial(g) = &mut bg.0[0] else {
        unreachable!()
    };
    let circle = matches!(g.shape, RadialGradientShape::Circle(_));
    let center = UiPosition::CENTER;
    let shifted = center.at_px(20., 0.);
    let offset = center.at_px(-20., -10.);
    let responsive = center.at_percent(25., 0.);
    let (width, position, focal_offset) = match mode {
        Centered => (240., center, center),
        Shifted => (240., shifted, center),
        Offset => (240., center, offset),
        ShiftedOffset => (240., shifted, offset),
        Wide => (200., center, responsive),
        Narrow => (160., center, responsive),
        Original | Contact | Smaller | Collapsed => {
            let (width, height) = resize_dimensions(circle, mode);
            node.left = px(0);
            node.width = px(width);
            node.height = px(height);
            let radius = percent(if mode == Collapsed { 0 } else { 50 });
            g.shape = if circle {
                RadialGradientShape::Circle(radius)
            } else {
                RadialGradientShape::Ellipse(radius, radius)
            };
            g.position = center;
            g.focal_offset = center.at_px(24., -18.);
            return;
        }
    };
    node.left = px((240. - width) / 2.);
    node.width = px(width);
    node.height = px(240);
    g.shape = if circle {
        RadialGradientShape::Circle(px(60))
    } else {
        RadialGradientShape::Ellipse(px(80), px(40))
    };
    g.position = position;
    g.focal_offset = focal_offset;
}

pub(super) fn resize_dimensions(circle: bool, mode: Mode) -> (i32, i32) {
    use Mode::*;
    match (circle, mode) {
        (true, Contact) => (60, 60),
        (true, Smaller) => (40, 40),
        (false, Contact) => (80, 45),
        (false, Smaller) => (48, 27),
        (true, _) => (120, 120),
        (false, _) => (160, 90),
    }
}

#[test]
fn clip_control_cycles_without_moving_the_child() {
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, controls);
    let parent = app
        .world_mut()
        .spawn((
            ClipParent,
            Node {
                width: px(110),
                ..default()
            },
        ))
        .id();
    let child = app
        .world_mut()
        .spawn((
            ChildOf(parent),
            Node {
                left: px(40),
                ..default()
            },
        ))
        .id();
    for width in [240, 0, 110] {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(KeyCode::KeyC);
        app.update();
        assert_eq!(app.world().get::<Node>(parent).unwrap().width, px(width));
        assert_eq!(app.world().get::<Node>(child).unwrap().left, px(40));
    }
}
