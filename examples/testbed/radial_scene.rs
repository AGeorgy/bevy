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
pub(super) struct Rotated;

#[derive(Component)]
pub(super) struct Adjustable;

pub(super) fn controls(
    keys: Res<ButtonInput<KeyCode>>,
    mut samples: Query<(&mut Node, &mut BackgroundGradient), With<Adjustable>>,
) {
    for (mode, key) in [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
        KeyCode::Digit0,
    ]
    .into_iter()
    .enumerate()
    {
        if keys.just_pressed(key) {
            for (mut node, mut bg) in &mut samples {
                configure(&mut node, &mut bg, mode);
            }
        }
    }
}

pub(super) fn configure(node: &mut Node, bg: &mut BackgroundGradient, mode: usize) {
    let Gradient::Radial(g) = &mut bg.0[0] else {
        unreachable!()
    };
    let circle = matches!(g.shape, RadialGradientShape::Circle(_));
    if mode >= 6 {
        let (width, height) = resize_dimensions(circle, mode);
        node.left = px(0);
        node.width = px(width);
        node.height = px(height);
        let radius = if mode == 9 { percent(0) } else { percent(50) };
        g.shape = if circle {
            RadialGradientShape::Circle(radius)
        } else {
            RadialGradientShape::Ellipse(radius, radius)
        };
        g.position = UiPosition::CENTER;
        g.focal_offset = UiPosition::CENTER.at_px(24., -18.);
        return;
    }
    node.height = px(240);
    g.shape = if circle {
        RadialGradientShape::Circle(px(60))
    } else {
        RadialGradientShape::Ellipse(px(80), px(40))
    };
    let width = match mode {
        4 => 200.,
        5 => 160.,
        _ => 240.,
    };
    node.left = px((240. - width) / 2.);
    node.width = px(width);
    g.position = UiPosition::CENTER.at_px(if (1..=3).contains(&mode) { 20. } else { 0. }, 0.);
    g.focal_offset = match mode {
        2 | 3 => UiPosition::CENTER.at_px(-20., -10.),
        4 | 5 => UiPosition::CENTER.at_percent(25., 0.),
        _ => default(),
    };
    if mode == 2 {
        g.position = UiPosition::CENTER;
    }
}

pub(super) fn resize_dimensions(circle: bool, mode: usize) -> (i32, i32) {
    match (circle, mode) {
        (true, 7) => (60, 60),
        (true, 8) => (40, 40),
        (false, 7) => (80, 45),
        (false, 8) => (48, 27),
        (true, _) => (120, 120),
        (false, _) => (160, 90),
    }
}
