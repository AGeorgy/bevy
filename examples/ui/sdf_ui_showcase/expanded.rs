//! Text-free catalogue and appearance controls.
use super::{booleans::Page, catalogue, centered, paint};
use bevy::{prelude::*, sdf::Shape, sdf_ui::*};
use core::f32::consts::TAU;

#[derive(Component)]
pub(super) struct Sheet;
#[derive(Component)]
pub(crate) struct Swatch(pub usize);
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum Control {
    Ramp,
    Light,
    Effects,
    Pause,
}
#[derive(Default)]
pub(super) struct Settings {
    ramp: usize,
    inspection: usize,
    modifier: usize,
    lights: bool,
    effects: bool,
    paused: bool,
    phase: f32,
    elapsed: f32,
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        ..centered(w, h)
    }
}
pub(super) fn spawn(commands: &mut Commands, root: Entity, canvas: Entity) {
    let toggle = commands
        .spawn((
            ChildOf(root),
            super::booleans::Action::Expanded,
            Node {
                position_type: PositionType::Absolute,
                right: px(58),
                top: px(6),
                ..centered(44., 40.)
            },
            ZIndex(10),
            SdfShape(Shape::rounded_box(44., 40., [10.; 4]).unwrap()),
            paint(0x304866),
        ))
        .id();
    for i in 0..4 {
        commands.spawn((
            ChildOf(toggle),
            rect(
                11. + 12. * (i % 2) as f32,
                9. + 12. * (i / 2) as f32,
                10.,
                10.,
            ),
            SdfShape(Shape::rounded_box(9., 9., [2.; 4]).unwrap()),
            paint(super::COLORS[i]),
        ));
    }
    let board = commands
        .spawn((
            Sheet,
            ChildOf(canvas),
            rect(0., 0., 790., 532.),
            Visibility::Hidden,
        ))
        .id();
    for i in 0..48 {
        let tile = commands
            .spawn((
                ChildOf(board),
                Node {
                    overflow: Overflow::clip(),
                    ..rect(99. * (i % 8) as f32, 89. * (i / 8) as f32, 94., 84.)
                },
                SdfShape(Shape::rounded_box(94., 84., [12.; 4]).unwrap()),
                paint(if i < 44 { 0x142137 } else { 0x324969 }),
            ))
            .id();
        if i < catalogue::COUNT {
            commands.entity(tile).insert(super::editor::Target(i + 1));
            let shape = catalogue::example(i + 1).unwrap();
            let open = shape.is_open();
            let scale = if i == 42 { 0.36 } else { 0.60 };
            let mut item = commands.spawn((
                ChildOf(tile),
                Swatch(i + 1),
                super::editor::Draft::new(i + 1),
                centered(120., 120.),
                UiTransform::from_scale(Vec2::splat(scale)),
                SdfShape(shape),
                paint(super::COLORS[i % 5]),
            ));
            if open || i == 42 {
                item.insert(SdfStroke {
                    paint: if open {
                        paint(super::COLORS[i % 5])
                    } else {
                        paint(0x142137)
                    },
                    width: StrokeWidth::Scaled(7_f32.try_into().unwrap()),
                    ..default()
                });
            }
        } else {
            let action = [
                Control::Ramp,
                Control::Light,
                Control::Effects,
                Control::Pause,
            ][i - 44];
            commands.entity(tile).insert(action);
            let icon = match action {
                Control::Ramp => Shape::circle(17.),
                Control::Light => Shape::star(8, 21., 12.),
                Control::Effects => Shape::star(4, 21., 6.),
                Control::Pause => Shape::rectangle(6., 28.),
            };
            let mut child = commands.spawn((
                ChildOf(tile),
                rect(if i == 47 { 18. } else { 27. }, 22., 40., 40.),
                SdfShape(icon.unwrap()),
                paint(0xe4f6ff),
            ));
            if i == 44 {
                child.insert(SdfGradients {
                    fill: Some(gradient(1, 0)),
                    stroke: None,
                });
            }
            if i == 47 {
                commands.spawn((
                    ChildOf(tile),
                    rect(36., 22., 40., 40.),
                    SdfShape(Shape::rectangle(6., 28.).unwrap()),
                    paint(0xe4f6ff),
                ));
            }
        }
    }
}

fn gradient(id: usize, mode: usize) -> SdfGradient {
    let colors = [
        [0x71ffe4, 0x3373fb],
        [0xffde80, 0xff5078],
        [0xb6edff, 0x8857ff],
        [0xfb95ee, 0x7654ef],
        [0xcffa76, 0x08bfa5],
    ];
    let [a, b] = colors[id % colors.len()];
    let axis = match mode {
        0 => Ramp::Linear(2.4),
        1 => Ramp::Radial {
            center: [0.38, 0.38],
            extent: Extent::ClosestCorner,
        },
        2 => Ramp::Conic {
            center: [0.5; 2],
            start: 0.,
        },
        3 => Ramp::Distance(-22., 0.),
        _ => Ramp::Direction,
    };
    let mut stops = vec![Stop::auto(paint(a)), Stop::auto(paint(b))];
    if matches!(mode, 2 | 4) {
        stops.push(Stop::auto(paint(a)));
    }
    SdfGradient::new(axis, stops).unwrap()
}

pub(super) fn update(
    mut commands: Commands,
    page: Res<Page>,
    mut settings: Local<Settings>,
    editor: Res<super::editor::Editor>,
    time: Res<Time>,
    mut sheet: Single<&mut Visibility, With<Sheet>>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    window: Single<&Window>,
    controls: Query<(&Control, &ComputedNode, &UiGlobalTransform)>,
    shapes: Query<(
        Entity,
        &Swatch,
        &super::editor::Draft,
        &SdfShape,
        &UiGlobalTransform,
        &ComputedNode,
    )>,
) {
    **sheet = if page.expanded {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if !page.expanded {
        return;
    }
    let press = touches
        .iter_just_pressed()
        .next()
        .map(|t| t.position())
        .or_else(|| {
            buttons
                .just_pressed(MouseButton::Left)
                .then(|| window.cursor_position())
                .flatten()
        });
    let active = |action, key| {
        keys.just_pressed(key)
            || !editor.captured
                && press.is_some_and(|p| {
                    controls.iter().any(|(c, n, t)| {
                        *c == action && n.contains_point(*t, p * window.scale_factor())
                    })
                })
    };
    if keys.just_pressed(KeyCode::KeyD) || editor.shortcut == Some(KeyCode::KeyD) {
        settings.inspection = (settings.inspection + 1) % 8;
    }
    if keys.just_pressed(KeyCode::KeyM) || editor.shortcut == Some(KeyCode::KeyM) {
        settings.modifier = (settings.modifier + 1) % 6;
    }
    if active(Control::Ramp, KeyCode::KeyG) {
        settings.ramp = (settings.ramp + 1) % 6;
    }
    if active(Control::Light, KeyCode::KeyL) {
        settings.lights = !settings.lights;
    }
    if active(Control::Effects, KeyCode::KeyE) {
        settings.effects = !settings.effects;
    }
    if active(Control::Pause, KeyCode::Space) {
        settings.paused = !settings.paused;
    }
    if !settings.paused {
        settings.elapsed += time.delta_secs();
        settings.phase = settings.elapsed % TAU;
    }
    let cursor = touches
        .iter()
        .next()
        .map(|t| t.position())
        .or_else(|| window.cursor_position());
    for (id, swatch, draft, shape, transform, node) in &shapes {
        let mut item = commands.entity(id);
        use bevy::sdf::modifiers::{Modifier, Repetition};
        use SdfInspection::*;
        let mode = [
            Paint, Bands, Distance, Maximum, Direction, Magnitude, Bounds, Probe,
        ][settings.inspection];
        item.insert(mode);
        item.remove::<SdfProbe>();
        if matches!(mode, Probe | Maximum)
            && let Some(pos) = cursor
            && let Some(point) = bevy::sdf_ui_render::local_sample(
                pos * window.scale_factor(),
                Vec2::ZERO,
                transform,
                node.inverse_scale_factor(),
                None,
            )
            && point.abs().max_element() <= 60.
            && let Some(probe) = SdfProbe::new(point)
        {
            item.insert(probe);
        }
        item.remove::<(SdfCopies, SdfModifiers)>();
        match settings.modifier {
            1 => {
                item.insert(SdfModifiers(vec![
                    Modifier::offset(3.).unwrap(),
                    Modifier::shell(3.).unwrap(),
                ]));
            }
            2 => {
                item.insert(SdfModifiers(vec![Modifier::bands(
                    14.,
                    2.,
                    settings.phase * 2.,
                )
                .unwrap()]));
            }
            3 => {
                item.insert(SdfModifiers(vec![
                    Modifier::wave(7., 42., settings.phase).unwrap()
                ]));
            }
            4 => {
                item.insert(SdfModifiers(vec![Modifier::twist(0.018).unwrap()]));
            }
            5 => {
                let copies =
                    Repetition::grid([42.; 2], [-1, 1], [-1, 1], true, [true, false]).unwrap();
                item.insert(SdfCopies(copies));
            }
            _ => {}
        }
        if settings.ramp == 5 {
            item.remove::<SdfGradients>();
        } else {
            let g = gradient(swatch.0, settings.ramp);
            item.insert(if shape.0.is_open() {
                SdfGradients {
                    stroke: Some(g),
                    fill: None,
                }
            } else {
                SdfGradients {
                    fill: Some(g),
                    stroke: None,
                }
            });
        }
        let offset = Vec2::from_angle(settings.phase) * 30.;
        if settings.lights {
            if matches!(swatch.0, 3 | 27 | 39) {
                item.insert(SdfOcclusion {
                    blockers: vec![Blocker::disk([6., 3.], 7.).unwrap()],
                    softness: 8_f32.try_into().unwrap(),
                    ambient_radius: 32_f32.try_into().unwrap(),
                    strength: 0.4_f32.try_into().unwrap(),
                });
            }
            item.insert(SdfLighting {
                lights: vec![
                    SdfLight::ambient(SdfFill::default(), 0.28).unwrap(),
                    SdfLight::disk(
                        SdfFill::default(),
                        1.1,
                        offset.into(),
                        8.,
                        115.,
                        Falloff::Squared,
                    )
                    .unwrap(),
                ],
                ..default()
            });
        } else {
            item.remove::<(SdfLighting, SdfOcclusion)>();
        }
        if settings.effects {
            let halo = Halo {
                color: paint(super::COLORS[swatch.0 % 5]),
                radius: 14_f32.try_into().unwrap(),
                intensity: 0.85_f32.try_into().unwrap(),
            };
            let mut fx = SdfEffects::default();
            let offset = cursor
                .and_then(|pos| {
                    bevy::sdf_ui_render::local_sample(
                        pos * window.scale_factor(),
                        Vec2::ZERO,
                        transform,
                        node.inverse_scale_factor(),
                        None,
                    )
                })
                .filter(|local| local.abs().max_element() <= 70.)
                .unwrap_or(offset);
            match if matches!(swatch.0, 2 | 12) {
                4
            } else {
                swatch.0 % 5
            } {
                0 => fx.glow = Some(halo),
                1 => {
                    fx.shadow = Some(
                        Shadow::new([6., 8.], paint(0x020818), 6_f32.try_into().unwrap()).unwrap(),
                    )
                }
                2 => fx.bloom = Some(halo),
                3 => fx.blur = 5_f32.try_into().unwrap(),
                _ => {
                    fx.lens = Some(
                        Lens::new(
                            offset.into(),
                            40.,
                            12_f32.try_into().unwrap(),
                            6_f32.try_into().unwrap(),
                        )
                        .unwrap(),
                    )
                }
            }
            if swatch.0 == 4 {
                let grid_color = SdfFill::solid(LinearRgba::new(1., 1., 1., 0.2)).unwrap();
                fx.grid = Some(bevy::sdf_ui::Grid::new([16.; 2], [0.; 2], 1., grid_color).unwrap());
            }
            if swatch.0 == 9 {
                fx.fog =
                    Some(Fog::new([-25., 0.], 110., paint(0x243450), Falloff::Linear).unwrap());
            }
            item.insert(fx);
        } else {
            item.remove::<SdfEffects>();
        }
        draft.apply(&mut item, settings.elapsed);
    }
}
