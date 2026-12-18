//! Edit a mesh gradient while previewing it as a UI background and border.
//!
//! Drag a colored point in the left preview or select it and edit its RGBA channels.
//! Drag points past each other to fold the surface and create sharp transitions.
//!
//! **Debug UI** toggles the dashed control grid and draggable point circles.
//! **Vertex** is the mobile default. It evaluates colors at tessellation
//! vertices except in hue-based spaces, where each fragment evaluates the
//! bilinear color field to preserve hue interpolation. **Bicubic** evaluates
//! the smooth Catmull-Rom color surface per fragment.
//! Adaptive refinement bounds both geometry error and, in vertex mode, the
//! error from approximating the patch's bilinear color field.

use bevy::{
    color::ColorToComponents,
    input_focus::InputFocus,
    math::ops,
    picking::hover::Hovered,
    prelude::*,
    ui::{
        InterpolationColorSpace, MeshGradient, MeshGradientColorInterpolation, MeshGradientError,
        MeshGradientPoint, Pressed,
    },
    ui_widgets::{
        Activate, Button, ScrollArea, Slider, SliderRange, SliderThumb, SliderValue, ValueChange,
    },
    window::PrimaryWindow,
};

const PANEL: Color = Color::srgb(0.075, 0.09, 0.125);
const TEXT: Color = Color::srgb(0.88, 0.91, 0.96);
const MUTED: Color = Color::srgb(0.56, 0.63, 0.73);
const ACCENT: Color = Color::srgb(0.25, 0.72, 0.92);
const DEFAULT_WIDTH: usize = 5;
const DEFAULT_HEIGHT: usize = 4;
const EDGE_DASHES: usize = 10;
const CHANNEL_TRACK_WIDTH: f32 = 190.0;
const CHANNEL_THUMB_SIZE: f32 = 12.0;

#[derive(Resource)]
struct EditorState {
    mesh: MeshGradient,
    rest: Vec<MeshGradientPoint>,
    selected: usize,
    animate: bool,
    elapsed: f32,
    show_background: bool,
    show_border: bool,
    show_debug_ui: bool,
    rebuild: bool,
    status: String,
}

impl EditorState {
    fn new() -> Self {
        let mesh = MeshGradient::from_colors(REFERENCE_COLORS);
        Self {
            mesh,
            rest: Vec::new(),
            selected: 7,
            animate: false,
            elapsed: 0.0,
            show_background: true,
            show_border: true,
            show_debug_ui: true,
            rebuild: true,
            status: "Ready: drag a point or select it to edit RGBA".into(),
        }
    }

    fn replace_grid(&mut self, width: usize, height: usize) {
        let dimensions_changed = self.mesh.dimensions() != (width, height);
        match create_preset(width, height, self.mesh.color_space()) {
            Ok(mesh) => {
                self.mesh = mesh.with_color_interpolation(self.mesh.color_interpolation());
                self.selected = (width * height) / 2;
                self.animate = false;
                self.elapsed = 0.0;
                self.status = format!("Accepted atomic {width}x{height} grid replacement");
                self.rebuild |= dimensions_changed;
            }
            Err(error) => self.reject("grid replacement", error),
        }
    }

    fn reset(&mut self) {
        let (width, height) = self.mesh.dimensions();
        self.replace_grid(width, height);
        self.status = "Reset positions and colors".into();
    }

    fn can_animate(&self) -> bool {
        self.mesh.width() > 2 && self.mesh.height() > 2
    }

    fn toggle_animation(&mut self) {
        if !self.can_animate() {
            self.status = "Animation needs an interior point".into();
            return;
        }
        self.animate = !self.animate;
        if self.animate {
            self.mesh.points().clone_into(&mut self.rest);
        }
        self.elapsed = 0.0;
        self.status = if self.animate {
            "Animation enabled; direct editing will pause it".into()
        } else {
            "Animation paused at the current valid surface".into()
        };
    }

    fn accept_point(&mut self, index: usize, candidate: MeshGradientPoint, action: &str) {
        self.animate = false;
        self.elapsed = 0.0;
        self.mesh.points_mut()[index] = candidate;
        self.status = format!("Accepted {action}, animation paused");
    }

    fn reject(&mut self, action: &str, error: MeshGradientError) {
        self.animate = false;
        self.status = format!("Rejected {action}; retained last valid surface: {error}");
    }
}

#[derive(Component, Clone, Default)]
struct EditorRoot;

#[derive(Component, Clone, Default)]
struct EditorCanvas;

#[derive(Component, Clone, Default)]
struct PreviewRow;

#[derive(Component, Clone, Default)]
struct PreviewColumn;

#[derive(Component, Clone, Copy)]
enum PreviewKind {
    Background,
    Border,
}

#[derive(Component, Clone, Default)]
struct ControlPoint(usize);

#[derive(Component, Clone, Default)]
struct ControlEdge {
    from: usize,
    to: usize,
    dash: usize,
}

#[derive(Component, Clone, Default)]
struct StateReadout;

#[derive(Component, Clone, Default)]
struct SelectedSwatch;

#[derive(Component, Clone, Default)]
struct ChannelSlider(usize);

#[derive(Component, Clone, Default)]
struct ChannelValue(usize);

#[derive(Component, Clone, Copy)]
enum EditorAction {
    Grid(usize, usize),
    Reset,
    ToggleAnimation,
    ToggleBackground,
    ToggleBorder,
    ToggleDebugUi,
    SetColorInterpolation(MeshGradientColorInterpolation),
    SetColorSpace(InterpolationColorSpace),
}

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.025, 0.033, 0.05)))
        .insert_resource(EditorState::new())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Mesh Gradient".into(),
                resolution: (1280, 800).into(),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .add_observer(handle_action)
        .add_observer(select_point)
        .add_observer(drag_point)
        .add_observer(edit_channel)
        .add_systems(Startup, initialize_editor)
        .add_systems(
            Update,
            (
                handle_keyboard_input,
                animate_control_points,
                rebuild_editor,
                update_responsive_layout,
                sync_editor,
                style_buttons,
            )
                .chain(),
        )
        .run();
}

const REFERENCE_COLORS: [[Color; DEFAULT_WIDTH]; DEFAULT_HEIGHT] = [
    [
        Color::srgb(0.02, 0.78, 0.72),
        Color::srgb(0.04, 0.70, 0.80),
        Color::srgb(0.05, 0.62, 0.85),
        Color::srgb(0.06, 0.59, 0.86),
        Color::srgb(0.08, 0.62, 0.88),
    ],
    [
        Color::srgb(0.03, 0.57, 0.79),
        Color::srgb(0.21, 0.50, 0.84),
        Color::srgb(0.74, 0.25, 0.88),
        Color::srgb(0.43, 0.36, 0.70),
        Color::srgb(0.61, 0.43, 0.65),
    ],
    [
        Color::srgb(0.28, 0.29, 0.81),
        Color::srgb(0.45, 0.25, 0.77),
        Color::srgb(0.91, 0.13, 0.64),
        Color::srgb(0.94, 0.06, 0.48),
        Color::srgb(0.98, 0.01, 0.29),
    ],
    [
        Color::srgb(1.00, 0.43, 0.00),
        Color::srgb(1.00, 0.58, 0.00),
        Color::srgb(1.00, 0.78, 0.00),
        Color::srgb(0.45, 0.78, 0.00),
        Color::srgb(0.00, 0.72, 0.29),
    ],
];

fn create_preset(
    width: usize,
    height: usize,
    space: InterpolationColorSpace,
) -> Result<MeshGradient, MeshGradientError> {
    if (width, height) == (DEFAULT_WIDTH, DEFAULT_HEIGHT) {
        return Ok(MeshGradient::from_colors(REFERENCE_COLORS).in_color_space(space));
    }
    let points = (0..width * height)
        .map(|index| {
            let column = index % width;
            let row = index / width;
            let x = column as f32 / (width - 1) as f32;
            let y = row as f32 / (height - 1) as f32;
            let mut position = Vec2::new(x, y);
            if column > 0 && column + 1 < width && row > 0 && row + 1 < height {
                position += Vec2::new(0.045, -0.03);
            }
            let color = Color::oklaba(
                0.68 + 0.12 * x - 0.08 * y,
                0.15 - 0.27 * x + 0.04 * y,
                0.13 + 0.04 * x - 0.25 * y,
                1.0 - 0.22 * x * y,
            );
            MeshGradientPoint::new(position, color)
        })
        .collect();
    MeshGradient::try_from_vec(width, height, points).map(|mesh| mesh.in_color_space(space))
}

fn initialize_editor(mut commands: Commands, mut state: ResMut<EditorState>) {
    commands.spawn(Camera2d);
    commands.spawn_scene(editor_scene(&state));
    state.rebuild = false;
}

fn rebuild_editor(
    mut commands: Commands,
    mut state: ResMut<EditorState>,
    roots: Query<Entity, With<EditorRoot>>,
) {
    if !state.rebuild {
        return;
    }
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    commands.spawn_scene(editor_scene(&state));
    state.rebuild = false;
}

fn editor_scene(state: &EditorState) -> impl Scene {
    bsn! {
        EditorRoot
        ScrollArea
        Node {
            overflow: Overflow::scroll(),
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(20)),
            row_gap: px(14),
        }
        Children [
            Node { flex_direction: FlexDirection::Column, flex_shrink: 0.0 }
            Children [
                Text::new("MESH GRADIENT")
                TextFont { font_size: px(23) }
                TextColor(TEXT)
                --
                @label_scene("Drag colored points; edits keep both previews synchronized.", 13)
            ]
            --
            PreviewRow
            Node {
                flex_shrink: 0.0,
                flex_grow: 1.0,
                min_height: px(260),
                width: percent(100),
                column_gap: px(18),
                row_gap: px(12),
            }
            Children [
                @preview_column(state, PreviewKind::Background)
                --
                @preview_column(state, PreviewKind::Border)
            ]
            --
            @inspector_scene(state)
        ]
    }
}

fn preview_column(state: &EditorState, kind: PreviewKind) -> impl Scene {
    // Keep the handle gutter outside the editable mesh's coordinate space.
    let inset = UiRect::all(px(24));
    let (title, margin, border, radius, min_height) = match kind {
        PreviewKind::Background => ("BACKGROUND / EDITABLE", inset, UiRect::ZERO, 10, 132),
        PreviewKind::Border => ("BORDER / SYNCHRONIZED", UiRect::ZERO, inset, 34, 180),
    };
    let editable = matches!(kind, PreviewKind::Background);
    let background = if editable && state.show_background {
        BackgroundGradient::from(state.mesh.clone())
    } else {
        BackgroundGradient::default()
    };
    let outline = if !editable && state.show_border {
        BorderGradient::from(state.mesh.clone())
    } else {
        BorderGradient::default()
    };
    bsn! {
        PreviewColumn
        Node {
            width: percent(50),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
        }
        Children [
            @label_scene(title, 13)
            --
            kind
            Node {
                flex_grow: 1.0,
                min_height: px(min_height),
                margin: margin,
                border: border,
                border_radius: BorderRadius::all(px(radius)),
            }
            BackgroundColor(Color::srgb(0.055, 0.065, 0.09))
            background
            outline
            @{editable.then(|| control_grid(state))}
        ]
    }
}

fn control_grid(state: &EditorState) -> impl Scene {
    let (width, height) = state.mesh.dimensions();
    let mut edges = Vec::new();
    for row in 0..height {
        for column in 0..width {
            let from = row * width + column;
            if column + 1 < width {
                edges.extend(edge_dashes(from, from + 1));
            }
            if row + 1 < height {
                edges.extend(edge_dashes(from, from + width));
            }
        }
    }
    let handles = state
        .mesh
        .points()
        .iter()
        .enumerate()
        .map(|(index, point)| point_handle(index, *point, index == state.selected))
        .collect::<Vec<_>>();
    bsn! {
        EditorCanvas
        Children [
            {edges}
            --
            {handles}
        ]
    }
}

fn edge_dashes(from: usize, to: usize) -> impl Iterator<Item = impl Scene> {
    (0..EDGE_DASHES).map(move |dash| {
        let edge = ControlEdge { from, to, dash };
        bsn! {
            edge
            Pickable::IGNORE
            Node { position_type: PositionType::Absolute, width: px(0), height: px(1.5) }
            BackgroundColor(Color::srgba(0.92, 0.96, 1.0, 0.62))
            GlobalZIndex(3)
        }
    })
}

fn point_handle_style(selected: bool) -> (Val, UiRect) {
    if selected {
        (px(22), UiRect::all(px(4)))
    } else {
        (px(17), UiRect::all(px(2)))
    }
}

fn point_handle(index: usize, point: MeshGradientPoint, selected: bool) -> impl Scene {
    let (diameter, border) = point_handle_style(selected);
    bsn! {
        ControlPoint(index)
        Pickable { should_block_lower: true, is_hoverable: true }
        Node {
            position_type: PositionType::Absolute,
            left: percent(point.position.x * 100.0),
            top: percent(point.position.y * 100.0),
            width: diameter,
            height: diameter,
            border: border,
            border_radius: BorderRadius::MAX,
        }
        UiTransform::from_translation(Val2::percent(-50, -50))
        BackgroundColor({point.color})
        BorderColor::all(Color::WHITE)
        BoxShadow::new(Color::BLACK.with_alpha(0.72), px(0), px(2), px(1), px(7))
        GlobalZIndex(5)
    }
}

fn inspector_scene(state: &EditorState) -> impl Scene {
    let color = state.mesh.points()[state.selected].color;
    let can_animate = state.can_animate();
    let sliders = color
        .to_srgba()
        .to_f32_array()
        .into_iter()
        .enumerate()
        .map(|(index, value)| channel_slider(index, value))
        .collect::<Vec<_>>();
    bsn! {
        Node {
            flex_shrink: 0.0,
            width: percent(100),
            flex_wrap: FlexWrap::Wrap,
            padding: UiRect::axes(px(18), px(12)),
            column_gap: px(24),
            row_gap: px(12),
        }
        BackgroundColor(PANEL)
        Children [
            Node {
                min_width: px(265),
                flex_basis: px(265),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                row_gap: px(7),
            }
            Children [
                @label_scene("GRID + PLAYBACK", 12)
                --
                @button_row()
                Children [
                    @action_button("5x4", EditorAction::Grid(5, 4))
                    --
                    @action_button("2x2", EditorAction::Grid(2, 2))
                    --
                    @action_button("3x3", EditorAction::Grid(3, 3))
                    --
                    @action_button("4x4", EditorAction::Grid(4, 4))
                ]
                --
                @button_row()
                Children [
                    @action_button("Reset", EditorAction::Reset)
                    --
                    @{can_animate.then(|| action_button("Animate", EditorAction::ToggleAnimation))}
                    @{(!can_animate).then(|| label_scene("No interior points", 12))}
                ]
            ]
            --
            Node {
                min_width: px(370),
                flex_basis: px(370),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                row_gap: px(7),
            }
            Children [
                @label_scene("SELECTED POINT / RGBA", 12)
                --
                Node { align_items: AlignItems::Center, column_gap: px(10) }
                Children [
                    SelectedSwatch
                    Node {
                        width: px(34),
                        height: px(34),
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(7)),
                    }
                    BorderColor::all(Color::WHITE)
                    BackgroundColor(color)
                    --
                    Node { flex_grow: 1.0, flex_direction: FlexDirection::Column, row_gap: px(5) }
                    Children [{sliders}]
                ]
            ]
            --
            @preview_controls()
        ]
    }
}

fn preview_controls() -> impl Scene {
    use InterpolationColorSpace::*;
    let spaces = [
        ("Linear", LinearRgba),
        ("sRGB", Srgba),
        ("OKLab", Oklaba),
        ("OKLCH", Oklcha),
        ("OKLCH Long", OklchaLong),
        ("HSL", Hsla),
        ("HSL Long", HslaLong),
        ("HSV", Hsva),
        ("HSV Long", HsvaLong),
        ("OKHSL", Okhsla),
        ("OKHSL Long", OkhslaLong),
    ]
    .into_iter()
    .map(|(label, space)| action_button(label, EditorAction::SetColorSpace(space)))
    .collect::<Vec<_>>();
    bsn! {
        Node {
            min_width: px(300),
            flex_basis: px(300),
            flex_grow: 1.0,
            flex_direction: FlexDirection::Column,
            row_gap: px(7),
        }
        Children [
            @label_scene("COLOR + PREVIEWS + DEBUG", 12)
            --
            @button_row()
            Children [
                @action_button("Vertex", EditorAction::SetColorInterpolation(MeshGradientColorInterpolation::Vertex))
                --
                @action_button("Bicubic", EditorAction::SetColorInterpolation(MeshGradientColorInterpolation::Bicubic))
            ]
            --
            @button_row()
            Children [{spaces}]
            --
            @button_row()
            Children [
                @action_button("Background", EditorAction::ToggleBackground)
                --
                @action_button("Border", EditorAction::ToggleBorder)
            ]
            --
            @button_row()
            Children [ @action_button("Debug UI", EditorAction::ToggleDebugUi) ]
            --
            StateReadout
            Node { height: px(60), overflow: Overflow::clip() }
            Text::new("")
            TextFont { font_size: px(12) }
            TextColor(TEXT)
        ]
    }
}

fn label_scene(label: &'static str, size: i32) -> impl Scene {
    bsn! {
        Text::new(label)
        TextFont { font_size: px(size) }
        TextColor(MUTED)
    }
}

fn button_row() -> impl Scene {
    bsn! { Node { flex_wrap: FlexWrap::Wrap, row_gap: px(7), column_gap: px(7) } }
}

fn action_button(label: &'static str, action: EditorAction) -> impl Scene {
    bsn! {
        action
        Button
        Hovered::default()
        Node {
            height: px(31),
            min_width: px(62),
            padding: UiRect::axes(px(11), px(4)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(7)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
        }
        BackgroundColor(Color::srgb(0.13, 0.16, 0.21))
        BorderColor::all(Color::srgb(0.22, 0.27, 0.34))
        Children [
            Text::new(label)
            TextFont { font_size: px(12) }
            TextColor(TEXT)
            Pickable::IGNORE
        ]
    }
}

fn channel_thumb_left(value: f32) -> Val {
    px((CHANNEL_TRACK_WIDTH - CHANNEL_THUMB_SIZE) * value)
}

fn channel_slider(index: usize, value: f32) -> impl Scene {
    let value = value.clamp(0., 1.);
    let label = ["R", "G", "B", "A"][index];
    bsn! {
        Node { height: px(19), align_items: AlignItems::Center, column_gap: px(7) }
        Children [
            @label_scene(label, 11)
            Node { width: px(11) }
            --
            ChannelSlider(index)
            Slider::default()
            SliderValue(value)
            SliderRange::new(0.0, 1.0)
            Hovered::default()
            Node { width: px(CHANNEL_TRACK_WIDTH), height: px(14), align_items: AlignItems::Center }
            Children [
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: px(5),
                    border_radius: BorderRadius::MAX,
                }
                BackgroundColor(Color::srgb(0.18, 0.21, 0.27))
                --
                SliderThumb
                Node {
                    position_type: PositionType::Absolute,
                    left: channel_thumb_left(value),
                    width: px(CHANNEL_THUMB_SIZE),
                    height: px(CHANNEL_THUMB_SIZE),
                    border_radius: BorderRadius::MAX,
                }
                BackgroundColor(ACCENT)
            ]
            --
            ChannelValue(index)
            Text::new(format!("{value:.2}"))
            TextFont { font_size: px(11) }
            TextColor(TEXT)
            Node { width: px(32) }
        ]
    }
}

fn handle_action(
    event: On<Activate>,
    actions: Query<&EditorAction>,
    mut state: ResMut<EditorState>,
) {
    let Ok(action) = actions.get(event.entity) else {
        return;
    };
    match *action {
        EditorAction::Grid(width, height) => state.replace_grid(width, height),
        EditorAction::Reset => state.reset(),
        EditorAction::ToggleAnimation => state.toggle_animation(),
        EditorAction::ToggleBackground => {
            state.show_background = !state.show_background;
            state.status = format!("Background preview visible: {}", state.show_background);
        }
        EditorAction::ToggleBorder => {
            state.show_border = !state.show_border;
            state.status = format!("Border preview visible: {}", state.show_border);
        }
        EditorAction::ToggleDebugUi => {
            state.show_debug_ui = !state.show_debug_ui;
            state.status = format!("Control grid visible: {}", state.show_debug_ui);
        }
        EditorAction::SetColorInterpolation(interpolation) => {
            state.mesh.set_color_interpolation(interpolation);
            state.status = format!("Color interpolation: {interpolation:?}");
        }
        EditorAction::SetColorSpace(color_space) => {
            state.mesh.set_color_space(color_space);
            state.status = format!("Color space: {color_space:?}");
        }
    }
}

fn select_point(
    event: On<PointerPress>,
    points: Query<&ControlPoint>,
    mut state: ResMut<EditorState>,
) {
    if state.rebuild {
        return;
    }
    let Ok(point) = points.get(event.entity) else {
        return;
    };
    state.selected = point.0;
    state.status = format!("Selected point {}", point.0);
}

fn logical_canvas_size(canvas: &ComputedNode) -> Vec2 {
    canvas.size() * canvas.inverse_scale_factor()
}

fn drag_point(
    mut event: On<PointerDrag>,
    points: Query<&ControlPoint>,
    canvas: Query<&ComputedNode, With<EditorCanvas>>,
    mut state: ResMut<EditorState>,
) {
    if state.rebuild {
        return;
    }
    let Ok(point) = points.get(event.entity) else {
        return;
    };
    let Ok(canvas) = canvas.single() else {
        return;
    };
    event.propagate(false);
    let size = logical_canvas_size(canvas);
    if size.min_element() <= 0.0 {
        return;
    }
    state.selected = point.0;
    let mut candidate = state.mesh.points()[point.0];
    candidate.position += event.delta / size;
    candidate.position = candidate.position.clamp(Vec2::ZERO, Vec2::ONE);
    state.accept_point(point.0, candidate, "point drag");
}

fn edit_channel(
    event: On<ValueChange<f32>>,
    channels: Query<&ChannelSlider>,
    mut state: ResMut<EditorState>,
) {
    let Ok(channel) = channels.get(event.source) else {
        return;
    };
    let mut point = state.mesh.points()[state.selected];
    let selected = state.selected;
    let mut rgba = point.color.to_srgba().to_f32_array();
    rgba[channel.0] = event.value.clamp(0.0, 1.0);
    point.color = Srgba::from_f32_array(rgba).into();
    state.accept_point(
        selected,
        point,
        ["red", "green", "blue", "alpha"][channel.0],
    );
}

fn handle_keyboard_input(
    keys: Res<ButtonInput<KeyCode>>,
    focus: Res<InputFocus>,
    buttons: Query<(), With<Button>>,
    mut state: ResMut<EditorState>,
) {
    for (key, size) in [
        (KeyCode::Digit2, 2),
        (KeyCode::Digit3, 3),
        (KeyCode::Digit4, 4),
    ] {
        if keys.just_pressed(key) {
            state.replace_grid(size, size);
        }
    }
    if keys.just_pressed(KeyCode::KeyR) {
        state.reset();
    }
    if keys.just_pressed(KeyCode::KeyB) {
        let interpolation = match state.mesh.color_interpolation() {
            MeshGradientColorInterpolation::Vertex => MeshGradientColorInterpolation::Bicubic,
            MeshGradientColorInterpolation::Bicubic => MeshGradientColorInterpolation::Vertex,
        };
        state.mesh.set_color_interpolation(interpolation);
        state.status = format!("Color interpolation: {interpolation:?}");
    }
    if keys.just_pressed(KeyCode::Space)
        && !focus.get().is_some_and(|entity| buttons.contains(entity))
    {
        state.toggle_animation();
    }
}

fn animate_control_points(time: Res<Time>, mut state: ResMut<EditorState>) {
    if !state.animate {
        return;
    }
    state.elapsed += time.delta_secs();
    let state = &mut *state;
    let (width, height) = state.mesh.dimensions();
    let displacement = Vec2::new(
        0.035 * ops::sin(state.elapsed),
        0.025 * ops::cos(state.elapsed * 0.7),
    );
    let points = state.mesh.points_mut();
    for row in 1..height - 1 {
        for column in 1..width - 1 {
            let index = row * width + column;
            points[index].position = state.rest[index].position + displacement;
        }
    }
}

fn update_responsive_layout(
    windows: Query<Ref<Window>, With<PrimaryWindow>>,
    mut roots: Query<
        &mut Node,
        (
            With<EditorRoot>,
            Without<PreviewRow>,
            Without<PreviewColumn>,
        ),
    >,
    mut rows: Query<
        &mut Node,
        (
            With<PreviewRow>,
            Without<EditorRoot>,
            Without<PreviewColumn>,
        ),
    >,
    mut columns: Query<
        &mut Node,
        (
            With<PreviewColumn>,
            Without<EditorRoot>,
            Without<PreviewRow>,
        ),
    >,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    // Rebuilt previews need the current layout even without a window resize.
    let root_added = roots.iter_mut().any(|root| root.is_added());
    if !window.is_changed() && !root_added {
        return;
    }
    let narrow = window.width() < 900.0;
    for mut root in &mut roots {
        root.padding = UiRect::all(px(if narrow { 10 } else { 20 }));
        root.row_gap = px(if narrow { 8 } else { 14 });
    }
    for mut row in &mut rows {
        row.min_height = px(if narrow { 440 } else { 260 });
        row.flex_direction = if narrow {
            FlexDirection::Column
        } else {
            FlexDirection::Row
        };
    }
    for mut column in &mut columns {
        column.width = percent(if narrow { 100 } else { 50 });
        column.height = percent(if narrow { 50 } else { 100 });
    }
}

fn sync_preview(mut gradients: Mut<Vec<Gradient>>, mesh: &MeshGradient, visible: bool) {
    if !visible {
        if !gradients.is_empty() {
            gradients.clear();
        }
        return;
    }
    if matches!(gradients.as_slice(), [Gradient::Mesh(current)] if current == mesh) {
        return;
    }
    if let [Gradient::Mesh(current)] = gradients.as_mut_slice() {
        current.clone_from(mesh);
    } else {
        gradients.clear();
        gradients.push(mesh.clone().into());
    }
}

fn sync_editor(
    mut commands: Commands,
    state: Res<EditorState>,
    mut previews: Query<(&PreviewKind, &mut BackgroundGradient, &mut BorderGradient)>,
    mut points: Query<(&ControlPoint, &mut Node, &mut BackgroundColor)>,
    canvas: Query<Ref<ComputedNode>, With<EditorCanvas>>,
    mut edges: Query<
        (&ControlEdge, &mut Node, &mut UiTransform),
        (Without<ControlPoint>, Without<SliderThumb>),
    >,
    mut readouts: Query<&mut Text, With<StateReadout>>,
    mut swatches: Query<&mut BackgroundColor, (With<SelectedSwatch>, Without<ControlPoint>)>,
    sliders: Query<(Entity, &ChannelSlider, &SliderValue, &Children)>,
    mut slider_visuals: Query<
        &mut Node,
        (
            With<SliderThumb>,
            Without<ControlPoint>,
            Without<ControlEdge>,
        ),
    >,
    mut channel_values: Query<(&ChannelValue, &mut Text), Without<StateReadout>>,
) {
    let canvas = canvas.single().ok();
    if !state.is_changed() && canvas.as_ref().is_none_or(|canvas| !canvas.is_changed()) {
        return;
    }

    for (kind, background, border) in &mut previews {
        sync_preview(
            background.map_unchanged(|background| &mut background.0),
            &state.mesh,
            matches!(kind, PreviewKind::Background) && state.show_background,
        );
        sync_preview(
            border.map_unchanged(|border| &mut border.0),
            &state.mesh,
            matches!(kind, PreviewKind::Border) && state.show_border,
        );
    }

    for (marker, mut node, mut color) in &mut points {
        let point = &state.mesh.points()[marker.0];
        let selected = marker.0 == state.selected;
        let (diameter, border) = point_handle_style(selected);
        node.reborrow()
            .map_unchanged(|node| &mut node.left)
            .set_if_neq(percent(point.position.x * 100.0));
        node.reborrow()
            .map_unchanged(|node| &mut node.top)
            .set_if_neq(percent(point.position.y * 100.0));
        node.reborrow()
            .map_unchanged(|node| &mut node.width)
            .set_if_neq(diameter);
        node.reborrow()
            .map_unchanged(|node| &mut node.height)
            .set_if_neq(diameter);
        node.reborrow()
            .map_unchanged(|node| &mut node.border)
            .set_if_neq(border);
        node.map_unchanged(|node| &mut node.display)
            .set_if_neq(if state.show_debug_ui {
                Display::Flex
            } else {
                Display::None
            });
        color.set_if_neq(BackgroundColor(point.color));
    }

    let edge_display = if state.show_debug_ui {
        Display::Flex
    } else {
        Display::None
    };
    let edge_size = canvas
        .filter(|_| state.show_debug_ui)
        .as_deref()
        .map(logical_canvas_size);
    for (edge, mut node, transform) in &mut edges {
        node.reborrow()
            .map_unchanged(|node| &mut node.display)
            .set_if_neq(edge_display);
        let Some(size) = edge_size else {
            continue;
        };
        let from = state.mesh.points()[edge.from].position * size;
        let to = state.mesh.points()[edge.to].position * size;
        let fraction = edge.dash as f32 / EDGE_DASHES as f32;
        let next_fraction = (edge.dash as f32 + 0.58) / EDGE_DASHES as f32;
        let start = from.lerp(to, fraction);
        let end = from.lerp(to, next_fraction);
        let delta = end - start;
        let length = delta.length();
        let midpoint = (start + end) * 0.5;
        node.reborrow()
            .map_unchanged(|node| &mut node.left)
            .set_if_neq(px(midpoint.x - length * 0.5));
        node.reborrow()
            .map_unchanged(|node| &mut node.top)
            .set_if_neq(px(midpoint.y - 0.75));
        node.map_unchanged(|node| &mut node.width)
            .set_if_neq(px(length));
        transform
            .map_unchanged(|transform| &mut transform.rotation)
            .set_if_neq(Rot2::radians(ops::atan2(delta.y, delta.x)));
    }

    let selected = state.mesh.points()[state.selected];
    let rgba = selected.color.to_srgba().to_f32_array();
    for mut text in &mut readouts {
        text.set_if_neq(Text(format!(
            "Point {} | pos [{:.3}, {:.3}] | RGBA [{:.2}, {:.2}, {:.2}, {:.2}]\nColor: {:?} / {:?} | Animation: {} | {}",
            state.selected,
            selected.position.x,
            selected.position.y,
            rgba[0],
            rgba[1],
            rgba[2],
            rgba[3],
            state.mesh.color_interpolation(),
            state.mesh.color_space(),
            if state.animate { "playing" } else { "paused" },
            state.status,
        )));
    }
    for mut color in &mut swatches {
        color.set_if_neq(BackgroundColor(selected.color));
    }
    for (entity, channel, value, children) in &sliders {
        let desired = rgba[channel.0].clamp(0., 1.);
        if value.0 != desired {
            commands.entity(entity).insert(SliderValue(desired));
        }
        for descendant in children.iter() {
            if let Ok(thumb) = slider_visuals.get_mut(descendant) {
                thumb
                    .map_unchanged(|node| &mut node.left)
                    .set_if_neq(channel_thumb_left(desired));
            }
        }
    }
    for (channel, mut text) in &mut channel_values {
        text.set_if_neq(Text(format!("{:.2}", rgba[channel.0])));
    }
}

fn style_buttons(
    state: Res<EditorState>,
    mut buttons: Query<(
        &EditorAction,
        &Hovered,
        Has<Pressed>,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
) {
    for (action, hovered, pressed, mut background, mut border) in &mut buttons {
        let active = match *action {
            EditorAction::Grid(width, height) => state.mesh.dimensions() == (width, height),
            EditorAction::ToggleAnimation => state.animate,
            EditorAction::ToggleBackground => state.show_background,
            EditorAction::ToggleBorder => state.show_border,
            EditorAction::ToggleDebugUi => state.show_debug_ui,
            EditorAction::SetColorInterpolation(interpolation) => {
                state.mesh.color_interpolation() == interpolation
            }
            EditorAction::SetColorSpace(color_space) => state.mesh.color_space() == color_space,
            EditorAction::Reset => false,
        };
        let background_color = match (pressed, hovered.0, active) {
            (true, _, _) => Color::srgb(0.16, 0.45, 0.60),
            (_, _, true) => Color::srgb(0.12, 0.36, 0.49),
            (_, true, _) => Color::srgb(0.18, 0.23, 0.30),
            _ => Color::srgb(0.13, 0.16, 0.21),
        };
        background.set_if_neq(BackgroundColor(background_color));
        let border_color = if hovered.0 || active {
            ACCENT
        } else {
            Color::srgb(0.22, 0.27, 0.34)
        };
        border.set_if_neq(BorderColor::all(border_color));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_presets_preserves_interpolation_and_restores_the_default_grid() {
        let mut state = EditorState::new();
        state.mesh.set_color_space(InterpolationColorSpace::Srgba);
        state
            .mesh
            .set_color_interpolation(MeshGradientColorInterpolation::Bicubic);
        let original = state.mesh.clone();
        state.replace_grid(3, 3);
        assert_eq!(state.mesh.dimensions(), (3, 3));
        assert_eq!(state.mesh.color_space(), original.color_space());
        assert_eq!(
            state.mesh.color_interpolation(),
            original.color_interpolation()
        );
        state.replace_grid(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        assert_eq!(state.mesh, original);
    }

    #[test]
    fn animation_requires_an_interior_point() {
        let mut state = EditorState::new();
        state.replace_grid(2, 2);
        state.toggle_animation();
        assert!(!state.animate);
        state.replace_grid(3, 3);
        state.toggle_animation();
        assert!(state.animate);
    }

    #[test]
    fn animation_reuses_storage_and_does_not_accumulate_displacement() {
        let mut state = EditorState::new();
        state.toggle_animation();
        let storage = state.mesh.points().as_ptr();
        let mut app = App::new();
        app.insert_resource(state)
            .init_resource::<Time>()
            .add_systems(Update, animate_control_points);
        // At time zero each frame should have the same vertical offset.
        for _ in 0..2 {
            app.update();
            let state = app.world().resource::<EditorState>();
            assert_eq!(state.mesh.points().as_ptr(), storage);
            assert_eq!(state.mesh.points()[0], state.rest[0]);
            assert_eq!(
                state.mesh.points()[7].position,
                state.rest[7].position + Vec2::new(0.0, 0.025)
            );
        }
    }

    #[test]
    fn point_input_matches_rendered_canvas_and_ignores_replaced_grid() {
        use bevy::{
            camera::NormalizedRenderTarget,
            picking::{
                backend::HitData,
                pointer::{Location, PointerId},
            },
        };

        let mut app = create_editor_sync_app();
        app.add_observer(select_point).add_observer(drag_point);
        app.update();
        let world = app.world_mut();
        let canvas_node = world
            .query_filtered::<&Node, With<EditorCanvas>>()
            .single(world)
            .unwrap();
        assert_eq!(canvas_node.border, UiRect::ZERO);
        let mut canvas = world.query_filtered::<&mut ComputedNode, With<EditorCanvas>>();
        let mut node = canvas.single_mut(world).unwrap();
        node.size = Vec2::new(480.0, 280.0);

        node.inverse_scale_factor = 0.5;
        let (entity, _) = world
            .query::<(Entity, &ControlPoint)>()
            .iter(world)
            .find(|(_, point)| point.0 == 11)
            .unwrap();
        let delta = Vec2::new(50.0, 25.0);
        let drag = PointerDrag {
            entity,
            pointer: Pointer::new(
                PointerId::Mouse,
                Location {
                    target: NormalizedRenderTarget::None {
                        width: 480,
                        height: 280,
                    },
                    position: delta,
                },
            ),
            button: PointerButton::Primary,
            distance: delta,
            delta,
        };
        let start = world.resource::<EditorState>().mesh.points()[11].position;
        world.trigger(drag.clone());
        assert_eq!(
            world.resource::<EditorState>().mesh.points()[11].position,
            start + delta / Vec2::new(240., 140.)
        );

        world.resource_mut::<EditorState>().replace_grid(3, 3);
        world.trigger(PointerPress {
            entity,
            pointer: drag.pointer.clone(),
            button: drag.button,
            hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
            count: 1,
        });
        assert_eq!(world.resource::<EditorState>().selected, 4);
        world.trigger(drag);
        assert_eq!(world.resource::<EditorState>().selected, 4);
    }

    #[derive(Resource, Default)]
    struct EditorSyncChanges {
        backgrounds: usize,
        borders: usize,
        readouts: usize,
        channels: usize,
        swatches: usize,
        thumbs: usize,
        debug_nodes: usize,
        debug_transforms: usize,
        debug_colors: usize,
    }

    fn record_editor_sync_changes(
        backgrounds: Query<Entity, (With<PreviewKind>, Changed<BackgroundGradient>)>,
        borders: Query<Entity, (With<PreviewKind>, Changed<BorderGradient>)>,
        readouts: Query<Entity, (With<StateReadout>, Changed<Text>)>,
        channels: Query<Entity, (With<ChannelValue>, Changed<Text>)>,
        swatches: Query<Entity, (With<SelectedSwatch>, Changed<BackgroundColor>)>,
        thumbs: Query<Entity, (With<SliderThumb>, Changed<Node>)>,
        debug_nodes: Query<Entity, (Or<(With<ControlPoint>, With<ControlEdge>)>, Changed<Node>)>,
        debug_transforms: Query<
            Entity,
            (
                Or<(With<ControlPoint>, With<ControlEdge>)>,
                Changed<UiTransform>,
            ),
        >,
        debug_colors: Query<
            Entity,
            (
                Or<(With<ControlPoint>, With<ControlEdge>)>,
                Changed<BackgroundColor>,
            ),
        >,
        mut changes: ResMut<EditorSyncChanges>,
    ) {
        changes.backgrounds = backgrounds.iter().count();
        changes.borders = borders.iter().count();
        changes.readouts = readouts.iter().count();
        changes.channels = channels.iter().count();
        changes.swatches = swatches.iter().count();
        changes.thumbs = thumbs.iter().count();
        changes.debug_nodes = debug_nodes.iter().count();
        changes.debug_transforms = debug_transforms.iter().count();
        changes.debug_colors = debug_colors.iter().count();
    }

    fn scene_app() -> App {
        let mut app = App::new();
        app.add_plugins((
            TaskPoolPlugin::default(),
            AssetPlugin::default(),
            bevy::scene::ScenePlugin,
        ));
        app
    }

    #[test]
    fn space_shortcut_yields_to_focused_buttons() {
        use bevy::{
            input::{
                keyboard::{Key, KeyboardInput},
                ButtonState,
            },
            input_focus::{FocusCause, FocusedInput},
            ui_widgets::ButtonPlugin,
        };
        let mut app = App::new();
        app.add_plugins(ButtonPlugin)
            .insert_resource(EditorState::new())
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<InputFocus>()
            .add_observer(handle_action)
            .add_systems(Update, handle_keyboard_input);
        let button = app
            .world_mut()
            .spawn((Button, EditorAction::ToggleAnimation))
            .id();
        let window = app.world_mut().spawn_empty().id();
        app.world_mut()
            .resource_mut::<InputFocus>()
            .set(button, FocusCause::Navigated);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Space);
        app.world_mut().trigger(FocusedInput::new(
            button,
            KeyboardInput {
                key_code: KeyCode::Space,
                logical_key: Key::Space,
                state: ButtonState::Pressed,
                text: None,
                repeat: false,
                window,
            },
            window,
        ));
        app.update();
        assert!(app.world().resource::<EditorState>().animate);
        app.world_mut().resource_mut::<InputFocus>().clear();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset(KeyCode::Space);
        keys.press(KeyCode::Space);
        app.update();
        assert!(!app.world().resource::<EditorState>().animate);
    }

    #[test]
    fn channel_thumb_stays_inside_the_track_on_spawn_and_update() {
        let mut app = scene_app();
        app.insert_resource(EditorState::new())
            .add_systems(Update, sync_editor);
        app.world_mut().spawn_scene(channel_slider(3, 1.1)).unwrap();
        let mut thumbs = app.world_mut().query_filtered::<&Node, With<SliderThumb>>();
        assert_eq!(thumbs.single(app.world()).unwrap().left, px(178));

        for (alpha, left) in [(-0.02, 0), (0.0, 0), (0.5, 89), (1.0, 178), (1.2, 178)] {
            let mut state = app.world_mut().resource_mut::<EditorState>();
            let index = state.selected;
            state.mesh.points_mut()[index].color = Color::WHITE.with_alpha(alpha);
            app.update();
            assert_eq!(thumbs.single(app.world()).unwrap().left, px(left));
        }
    }

    fn create_editor_sync_app() -> App {
        let mut app = scene_app();
        app.insert_resource(EditorState::new())
            .init_resource::<EditorSyncChanges>()
            .add_systems(
                Update,
                (rebuild_editor, sync_editor, record_editor_sync_changes).chain(),
            );
        app
    }

    fn snapshot_debug_visuals(
        world: &mut World,
    ) -> Vec<(Entity, Node, UiTransform, BackgroundColor)> {
        let mut visuals = world.query_filtered::<
            (Entity, &Node, &UiTransform, &BackgroundColor),
            Or<(With<ControlPoint>, With<ControlEdge>)>,
        >();
        visuals
            .iter(world)
            .map(|(entity, node, transform, color)| (entity, node.clone(), *transform, *color))
            .collect()
    }

    fn assert_previews_synced(world: &mut World) {
        let mut previews = world.query::<(&PreviewKind, &BackgroundGradient, &BorderGradient)>();
        let state = world.resource::<EditorState>();
        assert_eq!(previews.iter(world).count(), 2);
        let assert_layer = |gradients: &[Gradient], visible| {
            if visible {
                assert!(matches!(gradients, [Gradient::Mesh(mesh)] if mesh == &state.mesh));
            } else {
                assert!(gradients.is_empty());
            }
        };
        for (kind, background, border) in previews.iter(world) {
            assert_layer(
                &background.0,
                matches!(kind, PreviewKind::Background) && state.show_background,
            );
            assert_layer(
                &border.0,
                matches!(kind, PreviewKind::Border) && state.show_border,
            );
        }
    }

    #[test]
    fn previews_follow_edits_and_independent_visibility() {
        let mut app = create_editor_sync_app();
        app.update();
        assert_previews_synced(app.world_mut());

        {
            let mut state = app.world_mut().resource_mut::<EditorState>();
            let index = state.selected;
            let mut point = state.mesh.points()[index];
            point.position += Vec2::new(0.07, 0.04);
            point.color = Color::srgba(0.7, 0.4, 0.3, 0.5);
            state.accept_point(index, point, "point edit");
            state
                .mesh
                .set_color_interpolation(MeshGradientColorInterpolation::Bicubic);
            state.mesh.set_color_space(InterpolationColorSpace::Srgba);
        }
        app.update();
        assert_previews_synced(app.world_mut());
        let changes = app.world().resource::<EditorSyncChanges>();
        assert_eq!(changes.backgrounds, 1);
        assert_eq!(changes.borders, 1);
        assert_eq!(changes.readouts, 1);
        assert_eq!(changes.channels, 4);
        assert_eq!(changes.swatches, 1);
        assert_eq!(changes.thumbs, 4);

        {
            let mut state = app.world_mut().resource_mut::<EditorState>();
            state.show_background = false;
            state.show_border = false;
        }
        app.update();
        assert_previews_synced(app.world_mut());
        let changes = app.world().resource::<EditorSyncChanges>();
        assert_eq!(changes.backgrounds, 1);
        assert_eq!(changes.borders, 1);

        app.world_mut()
            .resource_mut::<EditorState>()
            .mesh
            .points_mut()[7]
            .color = Color::WHITE;
        app.update();
        assert_previews_synced(app.world_mut());
        let changes = app.world().resource::<EditorSyncChanges>();
        assert_eq!(changes.backgrounds, 0);
        assert_eq!(changes.borders, 0);

        app.world_mut()
            .resource_mut::<EditorState>()
            .show_background = true;
        app.update();
        assert_previews_synced(app.world_mut());
        let changes = app.world().resource::<EditorSyncChanges>();
        assert_eq!(changes.backgrounds, 1);
        assert_eq!(changes.borders, 0);

        app.world_mut().resource_mut::<EditorState>().show_border = true;
        app.update();
        assert_previews_synced(app.world_mut());
        let changes = app.world().resource::<EditorSyncChanges>();
        assert_eq!(changes.backgrounds, 0);
        assert_eq!(changes.borders, 1);
    }

    #[test]
    fn status_only_change_updates_readout_without_invalidating_visuals() {
        let mut app = create_editor_sync_app();
        app.update();
        let changes = app.world().resource::<EditorSyncChanges>();
        assert_eq!(changes.channels, 4);
        assert_eq!(changes.swatches, 1);
        assert_eq!(changes.thumbs, 4);

        let canvas = app
            .world_mut()
            .query_filtered::<Entity, With<EditorCanvas>>()
            .single(app.world())
            .unwrap();
        app.world_mut()
            .get_mut::<ComputedNode>(canvas)
            .unwrap()
            .size = Vec2::new(400.0, 300.0);
        app.update();
        let visuals = snapshot_debug_visuals(app.world_mut());
        assert!(!visuals.is_empty());

        app.world_mut().resource_mut::<EditorState>().status = "Only the status changed".into();
        app.update();
        let changes = app.world().resource::<EditorSyncChanges>();
        assert_eq!(changes.readouts, 1);
        assert_eq!(changes.channels, 0);
        assert_eq!(changes.swatches, 0);
        assert_eq!(changes.thumbs, 0);
        assert_eq!(changes.backgrounds, 0);
        assert_eq!(changes.borders, 0);
        assert_eq!(changes.debug_nodes, 0);
        assert_eq!(changes.debug_transforms, 0);
        assert_eq!(changes.debug_colors, 0);
        assert_eq!(snapshot_debug_visuals(app.world_mut()), visuals);
    }

    #[test]
    fn switching_selection_matches_fresh_handles_without_transform_writes() {
        let mut app = scene_app();
        app.insert_resource(EditorState::new())
            .init_resource::<EditorSyncChanges>()
            .add_systems(Update, (sync_editor, record_editor_sync_changes).chain());
        let points = app.world().resource::<EditorState>().mesh.points().to_vec();
        let spawn = |app: &mut App, index: usize, selected| {
            app.world_mut()
                .spawn_scene(point_handle(index, points[index], selected))
                .unwrap()
                .id()
        };
        let handles = [spawn(&mut app, 7, true), spawn(&mut app, 0, false)];
        app.update();
        app.world_mut().resource_mut::<EditorState>().selected = 0;
        app.update();
        let changes = app.world().resource::<EditorSyncChanges>();
        assert_eq!(changes.debug_nodes, 2);
        assert_eq!(changes.debug_transforms, 0);
        let fresh = [spawn(&mut app, 7, false), spawn(&mut app, 0, true)];
        for (updated, new) in handles.into_iter().zip(fresh) {
            assert_eq!(
                app.world().get::<Node>(updated).unwrap(),
                app.world().get::<Node>(new).unwrap()
            );
            assert_eq!(
                app.world().get::<UiTransform>(updated).unwrap().translation,
                Val2::percent(-50, -50)
            );
        }
    }

    #[test]
    fn point_edits_only_update_affected_debug_visuals() {
        let mut app = scene_app();
        app.insert_resource(EditorState::new())
            .init_resource::<EditorSyncChanges>()
            .add_systems(Update, (sync_editor, record_editor_sync_changes).chain());
        app.world_mut().spawn((
            EditorCanvas,
            ComputedNode {
                size: Vec2::new(400.0, 300.0),
                ..default()
            },
        ));
        let points = app.world().resource::<EditorState>().mesh.points().to_vec();
        let selected = app
            .world_mut()
            .spawn_scene(point_handle(7, points[7], true))
            .unwrap()
            .id();
        app.world_mut()
            .spawn_scene(point_handle(0, points[0], false))
            .unwrap();
        let mut edges = Vec::new();
        for (from, to) in [(7, 8), (0, 1)] {
            edges.push(
                app.world_mut()
                    .spawn((
                        ControlEdge { from, to, dash: 0 },
                        Node {
                            position_type: PositionType::Absolute,
                            height: px(1.5),
                            ..default()
                        },
                        UiTransform::IDENTITY,
                        BackgroundColor(Color::WHITE),
                    ))
                    .id(),
            );
        }
        app.update();
        let before = snapshot_debug_visuals(app.world_mut());
        let mut point = points[7];
        point.position += Vec2::new(0.07, 0.04);
        point.color = Color::srgba(0.7, 0.4, 0.3, 0.5);
        app.world_mut()
            .resource_mut::<EditorState>()
            .accept_point(7, point, "point edit");
        app.update();

        let changes = app.world().resource::<EditorSyncChanges>();
        assert_eq!(changes.debug_nodes, 2);
        assert_eq!(changes.debug_transforms, 1);
        assert_eq!(changes.debug_colors, 1);
        let node = app.world().get::<Node>(selected).unwrap();
        assert_eq!(node.left, percent(point.position.x * 100.0));
        assert_eq!(node.top, percent(point.position.y * 100.0));
        assert_eq!(
            app.world().get::<BackgroundColor>(selected).unwrap().0,
            point.color
        );
        let after = snapshot_debug_visuals(app.world_mut());
        for (before, after) in before.iter().zip(&after) {
            if before.0 == selected {
                assert_eq!(before.2, after.2);
            } else if before.0 == edges[0] {
                assert_ne!(before.1, after.1);
                assert_ne!(before.2, after.2);
            } else {
                assert_eq!(before, after);
            }
        }

        for visible in [false, true] {
            app.world_mut().resource_mut::<EditorState>().show_debug_ui = visible;
            app.update();
            let changes = app.world().resource::<EditorSyncChanges>();
            assert_eq!(changes.debug_nodes, after.len());
            assert_eq!(changes.debug_transforms, 0);
            assert_eq!(changes.debug_colors, 0);
            for (_, node, _, _) in snapshot_debug_visuals(app.world_mut()) {
                assert_eq!(
                    node.display,
                    if visible {
                        Display::Flex
                    } else {
                        Display::None
                    }
                );
            }
        }
        assert_eq!(snapshot_debug_visuals(app.world_mut()), after);
    }

    #[derive(Resource, Default)]
    struct LayoutChanges(usize);

    fn record_layout_changes(
        nodes: Query<
            Entity,
            (
                Changed<Node>,
                Or<(With<EditorRoot>, With<PreviewRow>, With<PreviewColumn>)>,
            ),
        >,
        mut changes: ResMut<LayoutChanges>,
    ) {
        changes.0 = nodes.iter().count();
    }

    fn assert_narrow_layout(world: &mut World) {
        let mut rows = world.query_filtered::<&Node, With<PreviewRow>>();
        assert_eq!(rows.iter(world).count(), 1);
        for row in rows.iter(world) {
            assert_eq!(row.flex_direction, FlexDirection::Column);
        }
        let mut columns = world.query_filtered::<&Node, With<PreviewColumn>>();
        assert_eq!(columns.iter(world).count(), 2);
        for column in columns.iter(world) {
            assert_eq!(column.width, percent(100));
            assert_eq!(column.height, percent(50));
        }
    }

    #[test]
    fn grid_rebuild_preserves_narrow_layout_without_window_changes() {
        let mut app = scene_app();
        app.insert_resource(EditorState::new())
            .init_resource::<LayoutChanges>()
            .add_systems(
                Update,
                (
                    rebuild_editor,
                    update_responsive_layout,
                    record_layout_changes,
                )
                    .chain(),
            );
        app.world_mut().spawn((
            PrimaryWindow,
            Window {
                resolution: (800, 600).into(),
                ..default()
            },
        ));

        app.update();
        assert_narrow_layout(app.world_mut());
        app.update();
        assert_eq!(app.world().resource::<LayoutChanges>().0, 0);

        app.world_mut()
            .resource_mut::<EditorState>()
            .replace_grid(3, 3);
        app.update();
        assert_narrow_layout(app.world_mut());
        assert_eq!(app.world().resource::<LayoutChanges>().0, 4);
        app.update();
        assert_eq!(app.world().resource::<LayoutChanges>().0, 0);
    }

    #[derive(Resource, Default)]
    struct EdgeChanges {
        node: bool,
        transform: bool,
    }

    fn record_edge_changes(
        edges: Query<(Ref<Node>, Ref<UiTransform>), With<ControlEdge>>,
        mut changes: ResMut<EdgeChanges>,
    ) {
        let (node, transform) = edges.single().unwrap();
        changes.node = node.is_changed();
        changes.transform = transform.is_changed();
    }

    #[test]
    fn hidden_edges_keep_geometry_until_debug_ui_is_shown() {
        let mut app = App::new();
        app.insert_resource(EditorState::new())
            .init_resource::<EdgeChanges>()
            .add_systems(Update, (sync_editor, record_edge_changes).chain());
        let canvas = app
            .world_mut()
            .spawn((
                EditorCanvas,
                ComputedNode {
                    size: Vec2::new(400.0, 300.0),
                    ..default()
                },
            ))
            .id();
        let edge = app
            .world_mut()
            .spawn((
                ControlEdge {
                    from: 0,
                    to: 1,
                    dash: 0,
                },
                Node::default(),
                UiTransform::IDENTITY,
            ))
            .id();
        app.update();
        let visible_node = app.world().get::<Node>(edge).unwrap().clone();
        let visible_transform = *app.world().get::<UiTransform>(edge).unwrap();

        app.world_mut().resource_mut::<EditorState>().show_debug_ui = false;
        app.update();
        let hidden_node = app.world().get::<Node>(edge).unwrap().clone();
        assert_eq!(hidden_node.display, Display::None);
        assert_eq!(hidden_node.width, visible_node.width);
        assert!(app.world().resource::<EdgeChanges>().node);
        assert!(!app.world().resource::<EdgeChanges>().transform);

        {
            let mut state = app.world_mut().resource_mut::<EditorState>();
            let mut point = state.mesh.points()[1];
            point.position = Vec2::new(0.5, 0.25);
            state.accept_point(1, point, "hidden point edit");
        }
        app.world_mut()
            .get_mut::<ComputedNode>(canvas)
            .unwrap()
            .size = Vec2::new(800.0, 600.0);
        app.update();
        assert_eq!(app.world().get::<Node>(edge).unwrap(), &hidden_node);
        assert_eq!(
            app.world().get::<UiTransform>(edge).unwrap(),
            &visible_transform
        );
        assert!(!app.world().resource::<EdgeChanges>().node);
        assert!(!app.world().resource::<EdgeChanges>().transform);

        app.world_mut().resource_mut::<EditorState>().show_debug_ui = true;
        app.update();
        let node = app.world().get::<Node>(edge).unwrap();
        assert_eq!(node.display, Display::Flex);
        assert_ne!(node.width, visible_node.width);
        assert_ne!(
            app.world().get::<UiTransform>(edge).unwrap().rotation,
            visible_transform.rotation
        );
    }
}
