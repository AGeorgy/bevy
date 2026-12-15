//! Edit a checked mesh gradient while previewing it as a UI background and border.
//!
//! Drag a colored point in the left preview or select it and edit its RGBA channels.
//! Every change is submitted through [`MeshGradient`]'s checked API. If a candidate
//! surface is rejected, both previews retain the last valid mesh.
//!
//! **Debug UI** toggles the dashed control grid and draggable point circles.
//! **Vertex** is the mobile default. It evaluates colors at tessellation
//! vertices except in hue-based spaces, where each fragment evaluates the
//! bilinear color field to preserve hue interpolation. **Bicubic** evaluates
//! the smooth Catmull-Rom color surface per fragment.
//! Every patch starts at 2x2 subdivisions. Adaptive refinement bounds
//! both geometry error and, in vertex mode, the error from approximating the
//! patch's bilinear color field.

use bevy::{
    color::ColorToComponents,
    ecs::spawn::SpawnWith,
    math::ops,
    picking::hover::Hovered,
    prelude::*,
    ui::{
        InterpolationColorSpace, MeshGradient, MeshGradientColorInterpolation, MeshGradientError,
        MeshGradientGeometry, MeshGradientPoint, Pressed,
    },
    ui_widgets::{Activate, Button, Slider, SliderRange, SliderThumb, SliderValue, ValueChange},
    window::PrimaryWindow,
};

const PANEL: Color = Color::srgb(0.075, 0.09, 0.125);
const TEXT: Color = Color::srgb(0.88, 0.91, 0.96);
const MUTED: Color = Color::srgb(0.56, 0.63, 0.73);
const ACCENT: Color = Color::srgb(0.25, 0.72, 0.92);
const DEFAULT_WIDTH: usize = 5;
const DEFAULT_HEIGHT: usize = 4;
const EDGE_DASHES: usize = 10;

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
        let points = create_preset_points(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        let mesh = MeshGradient::new_with_geometry(
            DEFAULT_WIDTH,
            DEFAULT_HEIGHT,
            points.clone(),
            InterpolationColorSpace::LinearRgba,
            MeshGradientGeometry::AllowFolds,
        )
        .expect("preset must be valid");
        Self {
            mesh,
            rest: points,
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
        let points = create_preset_points(width, height);
        match self.mesh.try_replace_grid(width, height, points.clone()) {
            Ok(()) => {
                self.rest = points;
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
        self.rest = self.mesh.points().to_vec();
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
        match self.mesh.try_set_point(index, candidate) {
            Ok(()) => {
                self.status = format!("Accepted {action}; animation paused");
            }
            Err(error) => self.reject(action, error),
        }
    }

    fn reject(&mut self, action: &str, error: MeshGradientError) {
        self.animate = false;
        self.status = format!("Rejected {action}; retained last valid surface: {error}");
    }
}

#[derive(Component)]
struct EditorRoot;

#[derive(Component)]
struct EditorCanvas;

#[derive(Component)]
struct PreviewRow;

#[derive(Component)]
struct PreviewColumn;

#[derive(Component, Clone, Copy)]
enum PreviewKind {
    Background,
    Border,
}

#[derive(Component)]
struct ControlPoint(usize);

#[derive(Component)]
struct ControlEdge {
    from: usize,
    to: usize,
    dash: usize,
}

#[derive(Component)]
struct StateReadout;

#[derive(Component)]
struct SelectedSwatch;

#[derive(Component)]
struct ChannelSlider(usize);

#[derive(Component)]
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

fn create_preset_points(width: usize, height: usize) -> Vec<MeshGradientPoint> {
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

    let reference_preset = (width, height) == (DEFAULT_WIDTH, DEFAULT_HEIGHT);
    (0..width * height)
        .map(|index| {
            let column = index % width;
            let row = index / width;
            let x = column as f32 / (width - 1) as f32;
            let y = row as f32 / (height - 1) as f32;
            let mut position = Vec2::new(x, y);
            if !reference_preset && column > 0 && column + 1 < width && row > 0 && row + 1 < height
            {
                position += Vec2::new(0.045, -0.03);
            }
            let color = if reference_preset {
                REFERENCE_COLORS[row][column]
            } else {
                Color::oklaba(
                    0.68 + 0.12 * x - 0.08 * y,
                    0.15 - 0.27 * x + 0.04 * y,
                    0.13 + 0.04 * x - 0.25 * y,
                    1.0 - 0.22 * x * y,
                )
            };
            MeshGradientPoint::new(position, color)
        })
        .collect()
}

fn initialize_editor(mut commands: Commands, mut state: ResMut<EditorState>) {
    commands.spawn(Camera2d);
    spawn_editor(&mut commands, &state);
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
    spawn_editor(&mut commands, &state);
    state.rebuild = false;
}

fn spawn_editor(commands: &mut Commands, state: &EditorState) {
    commands
        .spawn((
            EditorRoot,
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(20)),
                row_gap: px(14),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_shrink: 0.0,
                    ..default()
                },
                children![
                    (
                        Text::new("MESH GRADIENT"),
                        TextFont::from_font_size(23.0),
                        TextColor(TEXT),
                    ),
                    (
                        Text::new(
                            "Drag colored points; checked edits keep both previews synchronized."
                        ),
                        TextFont::from_font_size(13.0),
                        TextColor(MUTED),
                    ),
                ],
            ));

            parent
                .spawn((
                    PreviewRow,
                    Node {
                        flex_grow: 1.0,
                        min_height: px(260),
                        width: percent(100),
                        flex_direction: FlexDirection::Row,
                        column_gap: px(18),
                        row_gap: px(12),
                        ..default()
                    },
                ))
                .with_children(|previews| {
                    spawn_preview_column(previews, state, PreviewKind::Background);
                    spawn_preview_column(previews, state, PreviewKind::Border);
                });

            parent
                .spawn((
                    Node {
                        flex_shrink: 0.0,
                        width: percent(100),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        padding: UiRect::axes(px(18), px(12)),
                        column_gap: px(24),
                        row_gap: px(12),
                        ..default()
                    },
                    BackgroundColor(PANEL),
                ))
                .with_children(|inspector| spawn_inspector(inspector, state));
        });
}

fn spawn_preview_column(parent: &mut ChildSpawnerCommands, state: &EditorState, kind: PreviewKind) {
    let title = match kind {
        PreviewKind::Background => "BACKGROUND / EDITABLE",
        PreviewKind::Border => "BORDER / SYNCHRONIZED",
    };
    parent
        .spawn((
            PreviewColumn,
            Node {
                width: percent(50),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                ..default()
            },
        ))
        .with_children(|column| {
            column.spawn((
                Text::new(title),
                TextFont::from_font_size(13.0),
                TextColor(MUTED),
            ));
            spawn_preview(column, state, kind);
        });
}

fn spawn_preview(parent: &mut ChildSpawnerCommands, state: &EditorState, kind: PreviewKind) {
    let inset = UiRect::all(px(24));
    let (show, margin, border, radius, min_height) = match kind {
        PreviewKind::Background => (state.show_background, inset, UiRect::ZERO, 10, 132),
        PreviewKind::Border => (state.show_border, UiRect::ZERO, inset, 34, 180),
    };
    let mut entity = parent.spawn((
        kind,
        Node {
            position_type: PositionType::Relative,
            flex_grow: 1.0,
            // Keep the handle gutter outside the editable mesh's coordinate space.
            min_height: px(min_height),
            margin,
            border,
            border_radius: BorderRadius::all(px(radius)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.055, 0.065, 0.09)),
        BackgroundGradient(match kind {
            PreviewKind::Background if show => vec![state.mesh.clone().into()],
            _ => vec![],
        }),
        BorderGradient(match kind {
            PreviewKind::Border if show => vec![state.mesh.clone().into()],
            _ => vec![],
        }),
    ));
    if matches!(kind, PreviewKind::Background) {
        entity.insert(EditorCanvas).with_children(|preview| {
            let (width, height) = state.mesh.dimensions();
            for row in 0..height {
                for column in 0..width {
                    let index = row * width + column;
                    if column + 1 < width {
                        spawn_control_edge(preview, index, index + 1);
                    }
                    if row + 1 < height {
                        spawn_control_edge(preview, index, index + width);
                    }
                }
            }
            for (index, point) in state.mesh.points().iter().enumerate() {
                preview.spawn(create_control_point_handle(
                    index,
                    point,
                    index == state.selected,
                ));
            }
        });
    }
}

fn spawn_control_edge(parent: &mut ChildSpawnerCommands, from: usize, to: usize) {
    for dash in 0..EDGE_DASHES {
        parent.spawn((
            ControlEdge { from, to, dash },
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: px(0),
                height: px(1.5),
                ..default()
            },
            BackgroundColor(Color::srgba(0.92, 0.96, 1.0, 0.62)),
            UiTransform::IDENTITY,
            GlobalZIndex(3),
        ));
    }
}

fn create_control_point_handle(
    index: usize,
    point: &MeshGradientPoint,
    selected: bool,
) -> impl Bundle {
    let diameter = if selected { 22.0 } else { 17.0 };
    (
        ControlPoint(index),
        Pickable {
            should_block_lower: true,
            is_hoverable: true,
        },
        Node {
            position_type: PositionType::Absolute,
            left: percent(point.position.x * 100.0),
            top: percent(point.position.y * 100.0),
            width: px(diameter),
            height: px(diameter),
            border: UiRect::all(px(if selected { 4.0 } else { 2.0 })),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        UiTransform::from_translation(Val2::px(-diameter / 2.0, -diameter / 2.0)),
        BackgroundColor(point.color),
        BorderColor::all(Color::WHITE),
        BoxShadow::new(Color::BLACK.with_alpha(0.72), px(0), px(2), px(1), px(7)),
        GlobalZIndex(5),
    )
}

fn spawn_inspector(parent: &mut ChildSpawnerCommands, state: &EditorState) {
    let selected = state.mesh.points()[state.selected];
    let rgba = selected.color.to_srgba().to_f32_array();
    let can_animate = state.can_animate();

    parent.spawn((
        Node {
            min_width: px(265),
            flex_basis: px(265),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            row_gap: px(7),
            ..default()
        },
        children![
            create_section_label("GRID + PLAYBACK"),
            (
                create_button_row(),
                children![
                    create_action_button("5x4", EditorAction::Grid(5, 4)),
                    create_action_button("2x2", EditorAction::Grid(2, 2)),
                    create_action_button("3x3", EditorAction::Grid(3, 3)),
                    create_action_button("4x4", EditorAction::Grid(4, 4)),
                ]
            ),
            (
                create_button_row(),
                Children::spawn(SpawnWith(move |row: &mut ChildSpawner| {
                    row.spawn(create_action_button("Reset", EditorAction::Reset));
                    if can_animate {
                        row.spawn(create_action_button(
                            "Animate",
                            EditorAction::ToggleAnimation,
                        ));
                    } else {
                        row.spawn(create_section_label("No interior points"));
                    }
                }))
            ),
        ],
    ));

    parent.spawn((
        Node {
            min_width: px(370),
            flex_basis: px(370),
            flex_grow: 1.0,
            flex_direction: FlexDirection::Column,
            row_gap: px(7),
            ..default()
        },
        children![
            create_section_label("SELECTED POINT / RGBA"),
            (
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(10),
                    ..default()
                },
                children![
                    (
                        SelectedSwatch,
                        Node {
                            width: px(34),
                            height: px(34),
                            border: UiRect::all(px(2)),
                            border_radius: BorderRadius::all(px(7)),
                            ..default()
                        },
                        BorderColor::all(Color::WHITE),
                        BackgroundColor(selected.color),
                    ),
                    (
                        Node {
                            flex_grow: 1.0,
                            flex_direction: FlexDirection::Column,
                            row_gap: px(5),
                            ..default()
                        },
                        children![
                            create_channel_slider(0, rgba[0]),
                            create_channel_slider(1, rgba[1]),
                            create_channel_slider(2, rgba[2]),
                            create_channel_slider(3, rgba[3]),
                        ]
                    ),
                ]
            ),
        ],
    ));

    parent.spawn((
        Node {
            min_width: px(300),
            flex_basis: px(300),
            flex_grow: 1.0,
            flex_direction: FlexDirection::Column,
            row_gap: px(7),
            ..default()
        },
        children![
            create_section_label("COLOR + PREVIEWS + DEBUG"),
            (
                create_button_row(),
                children![
                    create_action_button(
                        "Vertex",
                        EditorAction::SetColorInterpolation(
                            MeshGradientColorInterpolation::Vertex,
                        ),
                    ),
                    create_action_button(
                        "Bicubic",
                        EditorAction::SetColorInterpolation(
                            MeshGradientColorInterpolation::Bicubic,
                        ),
                    ),
                ]
            ),
            (
                create_button_row(),
                children![
                    create_action_button(
                        "Linear",
                        EditorAction::SetColorSpace(InterpolationColorSpace::LinearRgba),
                    ),
                    create_action_button(
                        "sRGB",
                        EditorAction::SetColorSpace(InterpolationColorSpace::Srgba),
                    ),
                    create_action_button(
                        "OKLab",
                        EditorAction::SetColorSpace(InterpolationColorSpace::Oklaba),
                    ),
                    create_action_button("OKLCH", EditorAction::SetColorSpace(InterpolationColorSpace::Oklcha)),
                    create_action_button("OKLCH Long", EditorAction::SetColorSpace(InterpolationColorSpace::OklchaLong)),
                    create_action_button("HSL", EditorAction::SetColorSpace(InterpolationColorSpace::Hsla)),
                    create_action_button("HSL Long", EditorAction::SetColorSpace(InterpolationColorSpace::HslaLong)),
                    create_action_button("HSV", EditorAction::SetColorSpace(InterpolationColorSpace::Hsva)),
                    create_action_button("HSV Long", EditorAction::SetColorSpace(InterpolationColorSpace::HsvaLong)),
                    create_action_button("OKHSL", EditorAction::SetColorSpace(InterpolationColorSpace::Okhsla)),
                    create_action_button("OKHSL Long", EditorAction::SetColorSpace(InterpolationColorSpace::OkhslaLong)),
                ]
            ),
            (
                create_button_row(),
                children![
                    create_action_button("Background", EditorAction::ToggleBackground),
                    create_action_button("Border", EditorAction::ToggleBorder),
                ]
            ),
            (
                create_button_row(),
                children![create_action_button("Debug UI", EditorAction::ToggleDebugUi)]
            ),
            (
                StateReadout,
                Node {
                    height: px(60),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Text::new(""),
                TextFont::from_font_size(12.0),
                TextColor(TEXT),
            ),
        ],
    ));
}

fn create_section_label(label: &'static str) -> impl Bundle {
    (
        Text::new(label),
        TextFont::from_font_size(12.0),
        TextColor(MUTED),
    )
}

fn create_button_row() -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(7),
        column_gap: px(7),
        ..default()
    }
}

fn create_action_button(label: &'static str, action: EditorAction) -> impl Bundle {
    (
        action,
        Button,
        Hovered::default(),
        Node {
            height: px(31),
            min_width: px(62),
            padding: UiRect::axes(px(11), px(4)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(7)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.13, 0.16, 0.21)),
        BorderColor::all(Color::srgb(0.22, 0.27, 0.34)),
        children![(
            Text::new(label),
            TextFont::from_font_size(12.0),
            TextColor(TEXT),
            Pickable::IGNORE,
        )],
    )
}

fn create_channel_slider(index: usize, value: f32) -> impl Bundle {
    let label = ["R", "G", "B", "A"][index];
    (
        Node {
            height: px(19),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(7),
            ..default()
        },
        children![
            (
                Text::new(label),
                TextFont::from_font_size(11.0),
                TextColor(MUTED),
                Node {
                    width: px(11),
                    ..default()
                },
            ),
            (
                ChannelSlider(index),
                Slider::default(),
                SliderValue(value),
                SliderRange::new(0.0, 1.0),
                Hovered::default(),
                Node {
                    width: px(190),
                    height: px(14),
                    align_items: AlignItems::Center,
                    ..default()
                },
                children![
                    (
                        Node {
                            position_type: PositionType::Absolute,
                            width: percent(100),
                            height: px(5),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.18, 0.21, 0.27)),
                    ),
                    (
                        SliderThumb,
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(value * 100.0),
                            width: px(12),
                            height: px(12),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(ACCENT),
                    ),
                ],
            ),
            (
                ChannelValue(index),
                Text::new(format!("{value:.2}")),
                TextFont::from_font_size(11.0),
                TextColor(TEXT),
                Node {
                    width: px(32),
                    ..default()
                },
            ),
        ],
    )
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
            state.status = match state.mesh.try_set_color_space(color_space) {
                Ok(()) => format!("Color space: {color_space:?}"),
                Err(error) => {
                    format!("Rejected color-space change; retained last valid surface: {error}")
                }
            };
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

fn handle_keyboard_input(keys: Res<ButtonInput<KeyCode>>, mut state: ResMut<EditorState>) {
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
    if keys.just_pressed(KeyCode::Space) {
        state.toggle_animation();
    }
}

fn animate_control_points(time: Res<Time>, mut state: ResMut<EditorState>) {
    if !state.animate {
        return;
    }
    state.elapsed += time.delta_secs();
    let mut candidate = state.rest.clone();
    let (width, height) = state.mesh.dimensions();
    let displacement = Vec2::new(
        0.035 * ops::sin(state.elapsed),
        0.025 * ops::cos(state.elapsed * 0.7),
    );
    for row in 1..height - 1 {
        for column in 1..width - 1 {
            let point = &mut candidate[row * width + column];
            point.position += displacement;
        }
    }
    if let Err(error) = state.mesh.try_replace_points(candidate) {
        state.reject("animation frame", error);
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

type ControlPointVisuals<'w, 's> = Query<
    'w,
    's,
    (
        &'static ControlPoint,
        &'static mut Node,
        &'static mut UiTransform,
        &'static mut BackgroundColor,
    ),
>;

fn sync_preview(mut gradients: Mut<Vec<Gradient>>, mesh: &MeshGradient, visible: bool) {
    if visible {
        if !matches!(gradients.as_slice(), [Gradient::Mesh(current)] if current == mesh) {
            *gradients = vec![mesh.clone().into()];
        }
    } else if !gradients.is_empty() {
        gradients.clear();
    }
}

fn sync_editor(
    mut commands: Commands,
    state: Res<EditorState>,
    mut previews: Query<(&PreviewKind, &mut BackgroundGradient, &mut BorderGradient)>,
    mut points: ControlPointVisuals,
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

    for (marker, mut node, transform, mut color) in &mut points {
        let point = &state.mesh.points()[marker.0];
        let selected = marker.0 == state.selected;
        let diameter = if selected { 22.0 } else { 17.0 };
        node.reborrow()
            .map_unchanged(|node| &mut node.left)
            .set_if_neq(percent(point.position.x * 100.0));
        node.reborrow()
            .map_unchanged(|node| &mut node.top)
            .set_if_neq(percent(point.position.y * 100.0));
        node.reborrow()
            .map_unchanged(|node| &mut node.width)
            .set_if_neq(px(diameter));
        node.reborrow()
            .map_unchanged(|node| &mut node.height)
            .set_if_neq(px(diameter));
        node.reborrow()
            .map_unchanged(|node| &mut node.border)
            .set_if_neq(UiRect::all(px(if selected { 4.0 } else { 2.0 })));
        node.map_unchanged(|node| &mut node.display)
            .set_if_neq(if state.show_debug_ui {
                Display::Flex
            } else {
                Display::None
            });
        transform
            .map_unchanged(|transform| &mut transform.translation)
            .set_if_neq(Val2::px(-diameter / 2.0, -diameter / 2.0));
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
        let desired = rgba[channel.0];
        if value.0 != desired {
            commands.entity(entity).insert(SliderValue(desired));
        }
        for descendant in children.iter() {
            if let Ok(thumb) = slider_visuals.get_mut(descendant) {
                thumb
                    .map_unchanged(|node| &mut node.left)
                    .set_if_neq(percent(desired * 100.0));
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

    fn create_editor_sync_app() -> App {
        let mut app = App::new();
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
    fn previews_follow_checked_edits_and_independent_visibility() {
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
            state
                .mesh
                .try_set_color_space(InterpolationColorSpace::Srgba)
                .unwrap();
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
            .try_set_color(7, Color::WHITE)
            .unwrap();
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
    fn point_edits_only_update_affected_debug_visuals() {
        let mut app = App::new();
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
            .spawn(create_control_point_handle(7, &points[7], true))
            .id();
        app.world_mut()
            .spawn(create_control_point_handle(0, &points[0], false));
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
        let mut app = App::new();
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
