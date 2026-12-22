//! Interactive comparison of independent layers, Boolean groups and nested holes.
use super::{centered, outline, paint, Tile};
use bevy::{
    prelude::*,
    sdf::{
        composition::{Boolean, Decoration, Join, Profile, Treatment},
        Shape,
    },
    sdf_ui::{
        ApproximateInterior, HardPaint, SdfComposition, SdfDecoration, SdfFill, SdfInspection,
        SdfShape,
    },
};

#[path = "nested.rs"]
mod nested;
pub(super) use nested::apply as apply_nested;
use nested::{Level, Nested};

#[derive(Resource, Default)]
pub(crate) struct Page {
    pub visible: bool,
    pub expanded: bool,
    profile: usize,
    nested: Nested,
    focus: bool,
    shared: bool,
    hard_paint: bool,
    grouped: bool,
    manual: Option<f32>,
    paused: bool,
    clock: f32,
    treatment: usize,
    detail: [i32; 3],
    inspect: usize,
    approximate: bool,
}
#[derive(Component)]
pub(super) struct Board;
#[derive(Component)]
pub(super) struct Pair(usize);
#[derive(Component)]
pub(super) struct Cutter;
#[derive(Component)]
pub(super) struct Layer;
#[derive(Component)]
pub(super) struct Front;
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum Action {
    Page,
    Expanded,
    Select(usize),
    Adjust(KeyCode),
    Profile,
    Paint,
    Mix,
    Reverse,
    Pause,
    Group,
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        ..centered(w, h)
    }
}
const PROFILES: [Profile; 9] = [
    Profile::Quadratic,
    Profile::Cubic,
    Profile::Quartic,
    Profile::Exponential,
    Profile::Root,
    Profile::Sigmoid,
    Profile::Circular,
    Profile::CircularApproximation,
    Profile::Geometric,
];
fn join(i: usize, page: &Page) -> Join {
    let profile = PROFILES[page.profile];
    let strength = if i < 4 { 0. } else { page.strength() };
    Join {
        operation: [
            Boolean::Union,
            Boolean::Intersection,
            Boolean::Subtract,
            Boolean::Xor,
        ][i % 4],
        profile,
        strength: strength.try_into().unwrap(),
    }
}
impl Page {
    fn strength(&self) -> f32 {
        self.manual
            .unwrap_or_else(|| 3.5 * (1. - bevy::math::ops::cos(self.clock + 2.)))
    }
}
fn pair(commands: &mut Commands, parent: Entity, layer: bool) {
    for (i, color) in [0xf87573, 0x4caeff].into_iter().enumerate() {
        let mut disk = commands.spawn((
            ChildOf(parent),
            rect(22. + 44. * i as f32, 22., 80., 80.),
            SdfShape(Shape::circle(40.).unwrap()),
            paint(color),
        ));
        if layer && i == 1 {
            disk.insert(Front);
        }
    }
}
pub(super) fn spawn(commands: &mut Commands, root: Entity, canvas: Entity) {
    let button = commands
        .spawn((
            ChildOf(root),
            Action::Page,
            Node {
                position_type: PositionType::Absolute,
                right: px(6),
                top: px(6),
                ..centered(44., 40.)
            },
            ZIndex(10),
            SdfShape(Shape::rounded_box(44., 40., [10.; 4]).unwrap()),
            paint(0x304866),
        ))
        .id();
    for x in [6., 18.] {
        commands.spawn((
            ChildOf(button),
            rect(x, 10., 20., 20.),
            SdfShape(Shape::circle(9.).unwrap()),
            SdfFill::NONE,
            outline(0, false, 2.),
        ));
    }
    let board = commands
        .spawn((
            Board,
            ChildOf(canvas),
            rect(0., 0., 790., 532.),
            Visibility::Hidden,
        ))
        .id();
    let page = Page::default();
    for i in 0..8 {
        let x = (i % 4) as f32 * 200.;
        let y = (i / 4) as f32 * 146.;
        let tile = commands
            .spawn((
                ChildOf(board),
                rect(x, y, 190., 136.),
                SdfShape(Shape::rounded_box(190., 136., [16.; 4]).unwrap()),
                paint(0x152338),
            ))
            .id();
        let group = commands
            .spawn((
                Pair(i),
                ChildOf(tile),
                rect(11., 6., 168., 124.),
                SdfComposition(join(i, &page)),
                outline(0, false, 1.5),
            ))
            .id();
        pair(commands, group, false);
    }
    let comparison = commands
        .spawn((
            Action::Group,
            ChildOf(board),
            rect(0., 292., 190., 156.),
            SdfShape(Shape::rounded_box(190., 156., [16.; 4]).unwrap()),
            paint(0x152338),
        ))
        .id();
    let layer = commands
        .spawn((Layer, ChildOf(comparison), rect(11., 16., 168., 124.)))
        .id();
    pair(commands, layer, true);
    let panel = commands
        .spawn((
            ChildOf(board),
            Node {
                overflow: Overflow::clip(),
                ..rect(200., 292., 590., 156.)
            },
            SdfShape(Shape::rounded_box(590., 156., [16.; 4]).unwrap()),
            paint(0x152338),
        ))
        .id();
    let cut = commands
        .spawn((
            Level(0),
            ChildOf(panel),
            rect(0., 0., 590., 156.),
            SdfComposition(Join {
                operation: Boolean::Subtract,
                ..default()
            }),
            outline(0, false, 2.),
        ))
        .id();
    commands.spawn((
        ChildOf(cut),
        Cutter,
        rect(255., 38., 80., 80.),
        SdfShape(Shape::circle(39.).unwrap()),
    ));
    let base = commands
        .spawn((
            ChildOf(cut),
            rect(0., 0., 590., 156.),
            Level(1),
            SdfComposition::default(),
            paint(0x46c9ae),
        ))
        .id();
    for (i, (x, y)) in [(0., 14.), (270., 38.)].into_iter().enumerate() {
        commands.spawn((
            ChildOf(base),
            rect(x, y, 320., 104.),
            SdfShape(Shape::rectangle(320., 104.).unwrap()),
            paint([0xff756b, 0x68b4ff][i]),
        ));
    }
    for (i, action) in [
        Action::Select(0),
        Action::Select(1),
        Action::Adjust(KeyCode::ArrowLeft),
        Action::Adjust(KeyCode::ArrowRight),
        Action::Adjust(KeyCode::ArrowDown),
        Action::Adjust(KeyCode::ArrowUp),
    ]
    .into_iter()
    .enumerate()
    {
        let glyph = match i {
            0 => Shape::ring(10., 3., 0., core::f32::consts::TAU),
            1 => Shape::rounded_box(21., 15., [3.; 4]),
            2 => Shape::triangle([[6., -8.], [-6., 0.], [6., 8.]]),
            3 => Shape::triangle([[-6., -8.], [6., 0.], [-6., 8.]]),
            4 => Shape::rectangle(18., 4.),
            _ => Shape::cross(18., 4., 0.),
        };
        commands.spawn((
            ChildOf(panel),
            action,
            rect(170. + 42. * i as f32, 116., 40., 38.),
            SdfShape(glyph.unwrap()),
            paint(0xcfe3fa),
        ));
    }
    for (i, action) in [
        Action::Profile,
        Action::Paint,
        Action::Mix,
        Action::Reverse,
        Action::Pause,
    ]
    .into_iter()
    .enumerate()
    {
        let button = commands
            .spawn((
                ChildOf(board),
                action,
                rect(i as f32 * 160., 460., 150., 72.),
                SdfShape(Shape::rounded_box(150., 72., [14.; 4]).unwrap()),
                paint(0x253850),
            ))
            .id();
        let icons = match action {
            Action::Profile => [
                Shape::quadratic([-24., 10.], [0., -27.], [24., 10.], 2.),
                Shape::circle(4.),
            ],
            Action::Paint => [Shape::circle(16.), Shape::circle(8.)],
            Action::Mix => [Shape::circle(13.), Shape::circle(13.)],
            Action::Reverse => [
                Shape::triangle([[-18., 0.], [0., -11.], [0., 11.]]),
                Shape::triangle([[18., 0.], [0., -11.], [0., 11.]]),
            ],
            _ => [Shape::rectangle(6., 26.), Shape::rectangle(6., 26.)],
        };
        for (j, icon) in icons.into_iter().enumerate() {
            let dx = if matches!(action, Action::Profile | Action::Paint) {
                0.
            } else {
                j as f32 * 16. - 8.
            };
            commands.spawn((
                ChildOf(button),
                rect(45. + dx, 6., 60., 60.),
                SdfShape(icon.unwrap()),
                paint(if j == 1 && action == Action::Mix {
                    0xf87573
                } else if j == 1 && action == Action::Paint {
                    0x46c9ae
                } else {
                    0xddefff
                }),
            ));
        }
    }
}

pub(super) fn update(
    mut commands: Commands,
    mut page: ResMut<Page>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    window: Single<&Window>,
    actions: Query<(&Action, &ComputedNode, &UiGlobalTransform)>,
    mut visibility: Query<(&mut Visibility, Has<Board>), Or<(With<Tile>, With<Board>)>>,
    mut pairs: Query<(Entity, &Pair, &mut SdfComposition)>,
    mut motion: Query<(&mut UiTransform, Has<Cutter>), Or<(With<Cutter>, With<Front>)>>,
    mut layer: Single<(Entity, &mut Children), With<Layer>>,
) {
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
    let clicked = press.and_then(|pos| {
        actions
            .iter()
            .find(|(action, node, transform)| {
                (matches!(**action, Action::Page | Action::Expanded) || page.visible)
                    && node.contains_point(**transform, pos * window.scale_factor())
            })
            .map(|(action, ..)| *action)
    });
    let activated = |action, key| clicked == Some(action) || keys.just_pressed(key);
    if activated(Action::Page, KeyCode::KeyB) {
        page.visible = !page.visible;
        page.expanded = false;
    }
    if activated(Action::Expanded, KeyCode::KeyV) {
        page.visible = false;
        page.expanded = !page.expanded;
    }
    for (mut v, is_board) in &mut visibility {
        *v = if !page.expanded && is_board == page.visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if !page.visible {
        return;
    }
    if let Some(Action::Select(i)) = clicked {
        page.focus = !page.focus || page.nested.selected != i;
        page.nested.selected = i;
    }
    if keys.just_pressed(KeyCode::KeyN) {
        page.focus = !page.focus;
    }
    if keys.just_pressed(KeyCode::Escape) {
        page.focus = false;
    }
    if let Some(Action::Adjust(key)) = clicked {
        page.focus = true;
        page.nested.change(key);
    }
    if page.focus {
        for key in keys.get_just_pressed() {
            page.nested.change(*key);
        }
        for (action, key) in [
            (Action::Profile, KeyCode::KeyP),
            (Action::Paint, KeyCode::KeyC),
            (Action::Mix, KeyCode::KeyM),
            (Action::Reverse, KeyCode::KeyO),
        ] {
            if clicked == Some(action) {
                page.nested.change(key);
            }
        }
    } else {
        if activated(Action::Profile, KeyCode::KeyP) {
            page.profile = (page.profile + 1) % 9;
        }
        if keys.just_pressed(KeyCode::KeyT) {
            page.treatment = (page.treatment + 1) % 10;
        }
        if keys.just_pressed(KeyCode::KeyI) {
            page.approximate = !page.approximate;
        }
        if keys.just_pressed(KeyCode::KeyD) {
            page.inspect = (page.inspect + 1) % 6;
        }
        for (i, (more, less)) in [
            (KeyCode::Equal, KeyCode::Minus),
            (KeyCode::BracketRight, KeyCode::BracketLeft),
            (KeyCode::Period, KeyCode::Comma),
        ]
        .into_iter()
        .enumerate()
        {
            let change = i32::from(keys.just_pressed(more)) - i32::from(keys.just_pressed(less));
            let min = [-7, -2, -2][i];
            page.detail[i] = page.detail[i].saturating_add(change).max(min);
        }
        if activated(Action::Paint, KeyCode::KeyC) {
            page.shared = !page.shared;
        }
        if activated(Action::Mix, KeyCode::KeyM) {
            page.hard_paint = !page.hard_paint;
        }
        if activated(Action::Reverse, KeyCode::KeyO) {
            layer.1.swap(0, 1);
        }
        if activated(Action::Group, KeyCode::KeyG) {
            page.grouped = !page.grouped;
            let mut entity = commands.entity(layer.0);
            if page.grouped {
                entity.insert((SdfComposition::default(), outline(0, false, 1.5)));
            } else {
                entity.remove::<(SdfComposition, bevy::sdf_ui::SdfStroke)>();
            }
        }
        let step = i32::from(keys.just_pressed(KeyCode::ArrowUp))
            - i32::from(keys.just_pressed(KeyCode::ArrowDown));
        if step != 0 {
            page.manual = Some((page.strength() + step as f32).max(0.));
        }
        if keys.just_pressed(KeyCode::KeyR) {
            page.manual = None;
            page.detail = [0; 3];
            page.treatment = 0;
            page.approximate = false;
            page.inspect = 0;
        }
    }
    if activated(Action::Pause, KeyCode::Space) {
        page.paused = !page.paused;
    }
    if !page.paused {
        page.clock += time.delta_secs();
    }
    for (mut transform, cutter) in &mut motion {
        let x = if cutter {
            310. * bevy::math::ops::sin(page.clock * 0.7)
        } else {
            23. * bevy::math::ops::sin(page.clock)
        };
        transform.translation = Val2::px(x, 0.);
    }
    for (id, pair, mut composition) in &mut pairs {
        composition.0 = join(pair.0, &page);
        let mut group = commands.entity(id);
        use SdfInspection::*;
        group.insert([Paint, Distance, Direction, Magnitude, Maximum, Bands][page.inspect]);
        if page.approximate {
            group.insert(ApproximateInterior);
        } else {
            group.remove::<ApproximateInterior>();
        }
        if page.treatment != 0 && pair.0 < 3 {
            use Treatment::*;
            let kind = [
                Round, Chamfer, Columns, Stairs, Soft, Pipe, Engrave, Groove, Tongue,
            ][page.treatment - 1];
            let [radius, depth, count] = page.detail;
            group.insert(SdfDecoration(
                Decoration::new(
                    kind,
                    8. + radius as f32,
                    3. + depth as f32,
                    (4_i32.saturating_add(count)) as u32,
                )
                .unwrap(),
            ));
        } else {
            group.remove::<SdfDecoration>();
        }
        if page.shared {
            group.insert(paint(0x46c9ae));
        } else {
            group.remove::<SdfFill>();
        }
        if page.hard_paint {
            group.insert(HardPaint);
        } else {
            group.remove::<HardPaint>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_levels_edit_independently_and_reset() {
        let mut scene = Nested::default();
        assert_eq!(scene.groups[0].operation, Boolean::Subtract);
        assert_eq!(scene.groups[1].operation, Boolean::Union);
        scene.change(KeyCode::ArrowUp);
        scene.change(KeyCode::Tab);
        scene.change(KeyCode::ArrowRight);
        scene.change(KeyCode::ArrowUp);
        scene.change(KeyCode::ArrowUp);
        assert_eq!(scene.groups[0].strength.get(), 1.);
        assert_eq!(scene.groups[1].strength.get(), 2.);
        assert_eq!(scene.groups[1].operation, Boolean::Intersection);
        scene.change(KeyCode::KeyR);
        assert_eq!(scene.groups[1].strength.get(), 0.);
        assert_eq!(scene.groups[0].strength.get(), 1.);
    }
}
