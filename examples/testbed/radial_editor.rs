//! Interactive gradient controls and a fixed SVG reference.
use super::Scene;
use bevy::prelude::*;

#[derive(Component, Copy, Clone, PartialEq, Debug)]
pub(super) enum Knob {
    Center,
    Focus,
}

#[derive(Component, Default, PartialEq, Debug, Clone, Copy)]
pub(super) struct Light {
    pub center: Vec2,
    pub offset: Vec2,
}

const RADIUS: f32 = 200.;
const HALF: f32 = 240.;

fn rect(left: f32, top: f32, width: f32, height: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(left),
        top: px(top),
        width: px(width),
        height: px(height),
        ..default()
    }
}

fn gradient(radius: f32, position: UiPosition, focal_offset: UiPosition) -> BackgroundGradient {
    RadialGradient {
        position,
        focal_offset,
        shape: RadialGradientShape::Circle(px(radius)),
        color_space: InterpolationColorSpace::Srgba,
        stops: vec![
            Color::srgb(1., 0., 0.).into(),
            Color::srgb(0., 0., 1.).into(),
        ],
    }
    .into()
}

impl Light {
    fn drag(&mut self, knob: Knob, delta: Vec2) {
        match knob {
            Knob::Center => {
                self.center = (self.center + delta).clamp(Vec2::splat(-40.), Vec2::splat(40.))
            }
            Knob::Focus => self.offset = (self.offset + delta).clamp_length_max(RADIUS - 12.),
        }
    }

    fn paint(self) -> BackgroundGradient {
        gradient(
            RADIUS,
            UiPosition::CENTER.at_px(self.center.x, self.center.y),
            UiPosition::CENTER.at_px(self.offset.x, self.offset.y),
        )
    }

    fn locate(self, knob: Knob, node: &mut Node) {
        let p = self.center
            + match knob {
                Knob::Center => Vec2::ZERO,
                Knob::Focus => self.offset,
            };
        node.left = px(HALF + p.x - 12.);
        node.top = px(HALF + p.y - 12.);
    }
}

fn on_drag(
    drag: On<PointerDrag>,
    mut light: Single<(&mut Light, &mut BackgroundGradient)>,
    mut handles: Query<(&Knob, &mut Node)>,
) {
    let Ok((&knob, _)) = handles.get_mut(drag.entity) else {
        return;
    };
    let (state, paint) = &mut *light;
    state.drag(knob, drag.delta);
    **paint = state.paint();
    for (&kind, mut node) in &mut handles {
        state.locate(kind, &mut node);
    }
}

pub(super) fn setup(mut commands: Commands) {
    let light = Light {
        center: Vec2::ZERO,
        offset: Vec2::splat(-100.),
    };
    let exit = || DespawnOnExit(Scene::RadialFocusEditor);
    commands.spawn((Camera2d, exit()));
    let panel = commands
        .spawn((rect(140., 120., 480., 480.), light, light.paint(), exit()))
        .id();
    for knob in [Knob::Center, Knob::Focus] {
        let mut node = Node {
            border: UiRect::all(px(4)),
            border_radius: if knob == Knob::Focus {
                BorderRadius::MAX
            } else {
                BorderRadius::ZERO
            },
            ..rect(0., 0., 24., 24.)
        };
        light.locate(knob, &mut node);
        commands
            .spawn((
                ChildOf(panel),
                knob,
                node,
                BorderColor::all(Color::WHITE),
                BackgroundColor(Color::BLACK),
            ))
            .observe(on_drag);
    }
    // MDN's 100 × 100 rectangle has a 50-unit radius and focus at (25,25).
    commands.spawn((
        Node {
            border_radius: BorderRadius::all(px(15)),
            ..rect(850., 310., 100., 100.)
        },
        gradient(
            50.,
            UiPosition::CENTER,
            UiPosition::CENTER.at_percent(-25., -25.),
        ),
        exit(),
    ));
    for (x, y, size, label) in [
        (140., 55., 30., "Radial gradient"),
        (140., 622., 17., "Drag the square to move both points."),
        (140., 650., 17., "Drag the circle to move the focus."),
        (740., 230., 22., "MDN reference"),
        (740., 450., 17., "Center    (50%, 50%)"),
        (740., 478., 17., "Focus     (25%, 25%)"),
        (740., 506., 17., "Radius    50 px"),
    ] {
        commands.spawn((
            rect(x, y, 480., 46.),
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(size),
                ..default()
            },
            exit(),
        ));
    }
}
#[test]
fn dragging_the_focus_and_center_has_distinct_effects() {
    let mut light = Light {
        center: Vec2::ZERO,
        offset: Vec2::splat(-100.),
    };
    light.drag(Knob::Center, Vec2::new(30., 10.));
    assert_eq!(light.center, Vec2::new(30., 10.));
    assert_eq!(light.offset, Vec2::splat(-100.));
    light.drag(Knob::Focus, Vec2::new(10., -5.));
    assert_eq!(light.offset, Vec2::new(-90., -105.));
    assert_eq!(light.center, Vec2::new(30., 10.));
    light.drag(Knob::Focus, Vec2::splat(900.));
    assert!(light.offset.length() < 200.);
}
