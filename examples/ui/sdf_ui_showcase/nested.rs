//! Editing a compound changes only the selected node. The hierarchy remains
//! the source of operand order, including after a child swap.
use super::*;

#[derive(Component)]
pub(crate) struct Level(pub usize);

#[derive(Clone, Copy)]
pub(super) struct Nested {
    pub groups: [Join; 2],
    pub selected: usize,
    paint: [bool; 2],
    hard: [bool; 2],
    reversed: [bool; 2],
    offset: [Vec2; 2],
    rotation: [f32; 2],
    scale: [f32; 2],
    pub radius: f32,
}

impl Default for Nested {
    fn default() -> Self {
        Self {
            groups: [
                Join {
                    operation: Boolean::Subtract,
                    ..default()
                },
                Join::default(),
            ],
            selected: 0,
            paint: [false, true],
            hard: [false; 2],
            reversed: [false; 2],
            offset: [Vec2::ZERO; 2],
            rotation: [0.; 2],
            scale: [1.; 2],
            radius: 39.,
        }
    }
}

impl Nested {
    pub fn change(&mut self, key: KeyCode) {
        use KeyCode::*;
        let i = self.selected;
        let group = &mut self.groups[i];
        let sign = if matches!(
            key,
            ArrowLeft | ArrowDown | KeyJ | KeyK | BracketLeft | Minus | Comma
        ) {
            -1.
        } else {
            1.
        };
        match key {
            Tab => self.selected = 1 - i,
            ArrowLeft | ArrowRight => {
                let ops = [
                    Boolean::Union,
                    Boolean::Intersection,
                    Boolean::Subtract,
                    Boolean::Xor,
                ];
                group.operation =
                    ops[(group.operation as i32 + sign as i32).rem_euclid(4) as usize];
            }
            ArrowUp | ArrowDown => {
                group.strength = (group.strength.get() + sign).max(0.).try_into().unwrap()
            }
            KeyP => group.profile = PROFILES[(group.profile as usize + 1) % PROFILES.len()],
            KeyC => self.paint[i] = !self.paint[i],
            KeyM => self.hard[i] = !self.hard[i],
            KeyO => self.reversed[i] = !self.reversed[i],
            KeyJ | KeyL => self.offset[i].x += sign * 5.,
            KeyK | KeyU => self.offset[i].y -= sign * 5.,
            BracketLeft | BracketRight => self.rotation[i] += sign * 0.1,
            Minus | Equal => self.scale[i] = (self.scale[i] + sign * 0.05).max(0.05),
            Comma | Period => self.radius = (self.radius + sign * 2.).max(0.),
            KeyR => {
                let reset = Self::default();
                *group = reset.groups[i];
                self.paint[i] = reset.paint[i];
                self.hard[i] = false;
                self.reversed[i] = false;
                self.offset[i] = Vec2::ZERO;
                self.rotation[i] = 0.;
                self.scale[i] = 1.;
                if i == 0 {
                    self.radius = reset.radius;
                }
            }
            _ => {}
        }
    }
}

pub(crate) fn apply(
    mut commands: Commands,
    page: Res<Page>,
    mut groups: Query<(
        Entity,
        &Level,
        &mut SdfComposition,
        &mut UiTransform,
        &mut Children,
    )>,
    mut cutter: Single<&mut SdfShape, With<Cutter>>,
    mut applied: Local<[bool; 2]>,
    indicators: Query<(Entity, &Action)>,
) {
    if !page.visible {
        return;
    }
    let scene = &page.nested;
    if **cutter != SdfShape(Shape::circle(scene.radius).unwrap()) {
        **cutter = SdfShape(Shape::circle(scene.radius).unwrap());
    }
    for (entity, level, mut composition, mut transform, mut children) in &mut groups {
        let i = level.0;
        composition.0 = scene.groups[i];
        transform.translation = Val2::px(scene.offset[i].x, scene.offset[i].y);
        transform.rotation = Rot2::radians(scene.rotation[i]);
        transform.scale = Vec2::splat(scene.scale[i]);
        if applied[i] != scene.reversed[i] {
            children.swap(0, 1);
            applied[i] = scene.reversed[i];
        }
        let mut item = commands.entity(entity);
        if scene.paint[i] {
            item.insert(paint([0xffce68, 0x46c9ae][i]));
        } else {
            item.remove::<SdfFill>();
        }
        if scene.hard[i] {
            item.insert(HardPaint);
        } else {
            item.remove::<HardPaint>();
        }
    }
    for (entity, action) in &indicators {
        if let Action::Select(i) = action {
            commands
                .entity(entity)
                .insert(paint(if page.focus && *i == scene.selected {
                    0x61ffdc
                } else {
                    0x637b98
                }));
        }
    }
}
