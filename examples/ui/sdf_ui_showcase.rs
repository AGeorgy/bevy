//! Pass `--variant o10-membership` to try incremental tile membership in the
//! interactive gallery. With no arguments the gallery uses the untuned renderer.
//!
//! Drag a tile horizontally to edit its shape. Drag the gaps to pan and zoom
//! with a wheel or pinch. Select the bottom controls to edit geometry,
//! thickness, rotation, opacity or edge softness. The last two large tiles toggle fixed width and
//! reset the selection. Arrow keys edit, F toggles width, R resets, Home fits.

//! B or the two-circle icon opens the Boolean board. P cycles profiles,
//! C toggles shared paint, M toggles paint mixing, O reverses ordinary layers
//! and Space pauses motion. N focuses the nested scene. Tab selects a level.
//! Left and Right cycle operations, Up and Down change strength. O swaps
//! children. P, C, M and R act on the selected level. Escape exits focus.
//! J/L and U/K move the selected level. Brackets rotate and Minus/Equals
//! scale it. Comma and period resize the cutter.
//! G toggles grouping in the lower left. Up and
//! Down adjust the smooth strength, and R restores automatic variation.

//! V or the four-square icon opens the expanded catalogue. G changes gradient,
//! L toggles lights, E toggles effects and Space pauses the moving source.
//! D cycles bands, local distance, screen-axis maximum distance, direction,
//! magnitude, bounds and a pointer probe. Magenta indicates an undefined or unavailable field.
//! M cycles shells, repeated bands, waves, twists and a mirrored perimeter.
//! Select a tile or press Tab. Drag horizontally or use Up and Down to edit.
//! Left and Right select a field. Brackets change pages. Zero clears a value,
//! Page Up and Page Down select stops, sources and modifier orders.
//! X cycles eight additional shapes. Home and End select low and high examples.
//! R resets the tile and Escape closes the panel. A opens the audit viewer.
//! In the viewer, Left and Right change cases and Up and Down step the phase.

#[path = "sdf_ui_showcase/booleans.rs"]
pub(crate) mod booleans;
#[path = "../shared/sdf_ui/catalogue.rs"]
mod catalogue;
#[path = "sdf_ui_showcase/editor.rs"]
pub(crate) mod editor;
#[path = "sdf_ui_showcase/expanded.rs"]
pub(crate) mod expanded;
use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit},
    prelude::*,
    render::RenderApp,
    sdf::{CornerProfile, PolygonRadius, Shape},
    sdf_ui::{SdfAntialias, SdfFill, SdfShape, SdfStroke, StrokeWidth},
    sdf_ui_render::{diagnostics::Experiment, SdfUiCamera},
};
#[path = "../shared/sdf_ui/controls.rs"]
mod controls;
#[path = "sdf_ui_showcase/navigation.rs"]
mod navigation;

use controls::{Field, Gallery, COUNT, FIELDS};
use navigation::Navigation;

#[derive(Component)]
pub(crate) struct Canvas;
#[derive(Component)]
struct Tile(usize);
#[derive(Component)]
struct Sample(usize);

#[derive(Component)]
struct DragHandle(usize);

const WIDTH: f32 = 790.;
const HEIGHT: f32 = 532.;
const COLORS: [u32; 5] = [0x4bddc3, 0x68b4ff, 0xa696ff, 0xff937d, 0xffce68];

fn paint(hex: u32) -> SdfFill {
    let [_, r, g, b] = hex.to_be_bytes();
    SdfFill::solid(Color::srgb_u8(r, g, b).to_linear()).unwrap()
}

#[path = "../shared/sdf_ui/capture.rs"]
mod capture;
#[path = "../shared/sdf_ui/workload.rs"]
mod workload;

fn gallery_variant(args: &[String]) -> Option<&str> {
    match args {
        [] => Some("untuned"),
        [flag, name] if flag == "--variant" && name == "o10-membership" => Some(name),
        _ => None,
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let Some(variant) = gallery_variant(&args) else {
        if let Err(e) = if args.get(1).is_some_and(|id| id.starts_with("audit-")) {
            workload::args::selection(&args)
                .map_err(Into::into)
                .and_then(|(request, variant)| capture::run(request, variant))
        } else {
            workload::run(&args, true)
        } {
            eprintln!("SDF capture failed: {e}");
            std::process::exit(1);
        }
        return;
    };
    let mut app = App::new();
    app.add_plugins(DefaultPlugins).add_plugins(gallery);
    if variant != "untuned" {
        app.sub_app_mut(RenderApp)
            .insert_resource(Experiment::select(variant).expect("known gallery variant"));
    }
    app.run();
}

pub(crate) fn gallery(app: &mut App) {
    app.insert_resource(ClearColor(Color::srgb(0.035, 0.055, 0.10)))
        .add_systems(Startup, setup)
        .init_resource::<booleans::Page>()
        .init_resource::<editor::Editor>()
        .init_resource::<Audit>()
        .add_systems(Update, preview.before(booleans::update))
        .add_systems(
            Update,
            (
                booleans::update,
                booleans::apply_nested,
                editor::edit,
                expanded::update,
                navigate,
            )
                .chain()
                .run_if(|audit: Res<Audit>| audit.root.is_none()),
        );
}

fn centered(w: f32, h: f32) -> Node {
    Node {
        width: px(w),
        height: px(h),
        flex_shrink: 0.,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn outline(i: usize, fixed: bool, w: f32) -> SdfStroke {
    let line = matches!(i, 4 | 5 | 12);

    let width = if fixed {
        StrokeWidth::Fixed(w.try_into().unwrap())
    } else {
        StrokeWidth::Scaled(w.try_into().unwrap())
    };
    SdfStroke {
        paint: if line {
            paint(COLORS[i % 5])
        } else {
            paint(0xe4f6ff)
        },
        width,
        ..default()
    }
}

fn setup(mut commands: Commands) {
    let camera = commands.spawn(SdfUiCamera).id();
    let root = commands
        .spawn((
            GalleryRoot,
            UiTargetCamera(camera),
            Node {
                width: percent(100),
                height: percent(100),
                overflow: Overflow::clip(),
                ..centered(WIDTH, HEIGHT)
            },
        ))
        .id();
    let canvas = commands
        .spawn((
            Canvas,
            ChildOf(root),
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(10),
                row_gap: px(12),
                ..centered(WIDTH, HEIGHT)
            },
        ))
        .id();
    expanded::spawn(&mut commands, root, canvas);
    editor::spawn(&mut commands, root);
    booleans::spawn(&mut commands, root, canvas);
    for i in 0..COUNT + 2 {
        let tile = commands
            .spawn((
                Tile(i),
                ChildOf(canvas),
                Node {
                    overflow: Overflow::clip(),
                    ..centered(150., 144.)
                },
                SdfShape(Shape::rounded_box(150., 144., [18.; 4]).unwrap()),
                paint(0x152338),
            ))
            .id();
        if i < COUNT {
            commands.spawn((
                ChildOf(tile),
                DragHandle(i),
                Visibility::Hidden,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(4),
                    ..centered(28., 10.)
                },
                SdfShape(Shape::capsule([-9., 0.], [9., 0.], 2.).unwrap()),
                paint(0xcfe3fa),
                ZIndex(1),
            ));
            commands.spawn((
                ChildOf(tile),
                Sample(i),
                centered(130., 128.),
                SdfShape(Gallery::default().shape(i, 0.).unwrap()),
                paint(COLORS[i % 5]),
                outline(i, false, Gallery::default().value(i, Field::Width)),
                SdfAntialias::default(),
            ));
        } else {
            let icons = if i == COUNT {
                [
                    Shape::capsule([-22., -10.], [22., -10.], 2.),
                    Shape::capsule([-22., 10.], [22., 10.], 5.),
                ]
            } else {
                [
                    Shape::arc(19., 5., -1.6, 5.3),
                    Shape::triangle([[-24., -19.], [-24., -3.], [-8., -6.]]),
                ]
            };
            for icon in icons {
                commands.spawn((
                    ChildOf(tile),
                    Node {
                        position_type: PositionType::Absolute,
                        ..centered(60., 60.)
                    },
                    SdfShape(icon.unwrap()),
                    paint(0xa6c5e0),
                ));
            }
        }
    }
    for (i, field) in FIELDS.into_iter().enumerate() {
        let tile = commands
            .spawn((
                Tile(COUNT + 2 + i),
                ChildOf(canvas),
                centered(150., 64.),
                SdfShape(Shape::rounded_box(150., 64., [14.; 4]).unwrap()),
                paint(0x152338),
            ))
            .id();
        let icon = match field {
            Field::Geometry => Shape::star(5, 17., 9.),
            Field::Width => Shape::ring(15., 6., 0., core::f32::consts::TAU),
            Field::Rotation => Shape::arc(13., 4., -1.6, 4.9),
            Field::Opacity => Shape::pie(15., -1.57, core::f32::consts::PI),
            Field::Spread => Shape::circle(13.),
        };
        commands.spawn((
            ChildOf(tile),
            centered(40., 40.),
            SdfShape(icon.unwrap()),
            paint(0xcfe3fa),
            SdfAntialias(
                if field == Field::Spread { 26_f32 } else { 1. }
                    .try_into()
                    .unwrap(),
            ),
        ));
    }
}

fn navigate(
    page: Res<booleans::Page>,
    editor: Res<editor::Editor>,
    mut view: Local<Navigation>,
    mut gallery: Local<Gallery>,
    mut canvas: Single<&mut UiTransform, With<Canvas>>,
    mut tiles: Query<(&Tile, &UiGlobalTransform, &ComputedNode, &mut SdfFill), Without<Sample>>,
    mut shapes: Query<
        (
            &Sample,
            &mut SdfShape,
            &mut SdfStroke,
            &mut SdfFill,
            &mut UiTransform,
            &mut SdfAntialias,
        ),
        Without<Canvas>,
    >,
    mut handles: Query<(&DragHandle, &mut Visibility)>,
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    touches: Res<Touches>,
    time: Res<Time>,
) {
    let center = window.size() * 0.5;
    let fit = (window.width() / (WIDTH + 40.))
        .min(window.height() / (HEIGHT + 40.))
        .clamp(0.01, 1.);
    let mut press = None;
    let mut delta = Vec2::ZERO;
    let mut fingers = touches.iter();
    if let Some(first) = fingers.next() {
        if let Some(second) = fingers.next() {
            view.pinch(
                [
                    first.previous_position() - center,
                    second.previous_position() - center,
                ],
                [first.position() - center, second.position() - center],
            );
        } else {
            if touches.just_pressed(first.id()) {
                press = Some(first.position());
            }
            delta = first.delta();
        }
    } else if let Some(cursor) = window.cursor_position() {
        if buttons.just_pressed(MouseButton::Left) {
            press = Some(cursor);
        }
        if buttons.pressed(MouseButton::Left) {
            delta = motion.delta;
        }
        let rate = match scroll.unit {
            MouseScrollUnit::Line => 0.12,
            MouseScrollUnit::Pixel => 0.002,
        };
        view.zoom_at(cursor - center, bevy::math::ops::exp(scroll.delta.y * rate));
    }
    if page.visible || page.expanded {
        if !editor.captured {
            view.pan(delta);
        }
        canvas.translation = Val2::px(view.offset.x, view.offset.y);
        canvas.scale = Vec2::splat(view.zoom * fit);
        return;
    }
    let mut toggle = keys.just_pressed(KeyCode::KeyF);
    let mut reset = keys.just_pressed(KeyCode::KeyR);
    if let Some(pos) = press {
        let hit = tiles
            .iter()
            .find(|(_, transform, node, _)| {
                node.contains_point(**transform, pos * window.scale_factor())
            })
            .map(|(tile, ..)| tile.0);
        toggle |= hit == Some(COUNT);
        reset |= hit == Some(COUNT + 1);
        if let Some(i) = hit
            && i >= COUNT + 2
        {
            gallery.field = FIELDS[i - COUNT - 2];
            let selected = view.selected.or(Some(0));
            view.begin_drag(selected);
        } else {
            view.begin_drag(hit.filter(|&i| i < COUNT));
        }
    }
    let selected = view.selected.unwrap_or(0);
    if view.dragging {
        delta /= fit;
    }
    let mut value = 0.;
    view.drag(delta, &mut value);
    let step = i32::from(keys.just_pressed(KeyCode::ArrowUp))
        - i32::from(keys.just_pressed(KeyCode::ArrowDown));
    let field = gallery.field;
    let rate = match field {
        Field::Opacity => 0.01,
        Field::Width | Field::Spread => 0.1,
        _ => 1.,
    };
    gallery.edit(selected, field, (value + step as f32) * rate);
    if toggle {
        gallery.fixed[selected] = !gallery.fixed[selected];
    }
    if reset {
        gallery.reset(selected);
    }
    if keys.just_pressed(KeyCode::Home) {
        view.reset_view();
    }
    canvas.translation = Val2::px(view.offset.x, view.offset.y);
    canvas.scale = Vec2::splat(view.zoom * fit);
    for (handle, mut visibility) in &mut handles {
        *visibility = if handle.0 == selected {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (tile, _, _, mut fill) in &mut tiles {
        *fill = paint(
            if tile.0 == selected || (tile.0 >= COUNT + 2 && FIELDS[tile.0 - COUNT - 2] == field) {
                0x334966
            } else if tile.0 == COUNT && gallery.fixed[selected] {
                0x236658
            } else {
                0x152338
            },
        );
    }
    for (sample, mut shape, mut stroke, mut fill, mut transform, mut aa) in &mut shapes {
        let i = sample.0;
        if let Ok(next) = gallery.shape(i, time.elapsed_secs() * 16.) {
            shape.0 = next;
        }
        *stroke = outline(i, gallery.fixed[i], gallery.value(i, Field::Width));
        let opacity = gallery.value(i, Field::Opacity);
        let mut color = paint(COLORS[i % 5]).color();
        color.alpha = opacity;
        *fill = SdfFill::solid(color).unwrap();
        let mut color = stroke.paint.color();
        color.alpha = opacity;
        stroke.paint = SdfFill::solid(color).unwrap();
        transform.rotation = Rot2::degrees(gallery.value(i, Field::Rotation));
        aa.0 = gallery.value(i, Field::Spread).try_into().unwrap();
    }
}

#[derive(Component)]
struct GalleryRoot;

#[derive(Default, Resource)]
struct Audit {
    root: Option<Entity>,
    case: usize,
    frame: u32,
    size: [u32; 2],
}

const CASES: [&str; 16] = [
    "01", "02", "03", "04a", "04b", "05", "06", "07", "08", "09", "10", "11", "12", "13", "14",
    "15",
];

// Reuse the production scene builders used for capture. Switching examples
// never reparents or resets an edited gallery entity.
fn preview(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    window: Single<&Window>,
    camera: Single<Entity, With<SdfUiCamera>>,
    mut gallery: Single<&mut Visibility, With<GalleryRoot>>,
    mut audit: ResMut<Audit>,
) {
    let toggle = keys.just_pressed(KeyCode::KeyA);
    if audit.root.is_some() && (toggle || keys.just_pressed(KeyCode::Escape)) {
        commands.entity(audit.root.take().unwrap()).despawn();
        **gallery = Visibility::Inherited;
        return;
    }
    if audit.root.is_none() && !toggle {
        return;
    }
    let size = [
        window.width().max(1.) as u32,
        window.height().max(1.) as u32,
    ];
    let delta = |a, b| i32::from(keys.just_pressed(a)) - i32::from(keys.just_pressed(b));
    let case = delta(KeyCode::ArrowRight, KeyCode::ArrowLeft);
    let frame = delta(KeyCode::ArrowUp, KeyCode::ArrowDown);
    if !toggle && frame == 0 && case == 0 && size == audit.size {
        return;
    }
    audit.case = (audit.case as i32 + case).rem_euclid(CASES.len() as i32) as usize;
    audit.frame = audit.frame.saturating_add_signed(frame * 15);
    audit.size = size;
    let request = bevy::sdf_ui_render::capture::Capture {
        case: format!("audit-{}", CASES[audit.case]),
        size,
        frame: audit.frame,
    };
    let camera = *camera;
    let old = audit.root;
    commands.queue(move |world: &mut World| {
        let root = capture::setup(world, camera, &request).expect("known gallery audit");
        if let Some(old) = old {
            world.despawn(old);
        }
        world.resource_mut::<Audit>().root = Some(root);
    });
    **gallery = Visibility::Hidden;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gallery_accepts_only_the_standalone_o10_selector_or_no_arguments() {
        assert_eq!(gallery_variant(&[]), Some("untuned"));
        let selector = ["--variant", "o10-membership"].map(String::from);
        assert_eq!(gallery_variant(&selector), Some("o10-membership"));
        assert_eq!(gallery_variant(&selector[..1]), None);
        assert_eq!(
            gallery_variant(&["--variant".into(), "o06-tiled".into()]),
            None
        );
        let capture = ["--capture-v1", "scroll", "--variant", "o10-membership"].map(String::from);
        assert_eq!(gallery_variant(&capture), None);
    }

    #[test]
    fn all_viewer_cases_build_and_remove_their_operands() {
        let mut world = World::new();
        let camera = world.spawn_empty().id();
        for case in CASES {
            let frame = bevy::sdf_ui_render::capture::Capture {
                case: format!("audit-{case}"),
                size: [900, 636],
                frame: 15,
            };
            let root = capture::setup(&mut world, camera, &frame).unwrap();
            assert!(world.entity(root).contains::<UiTargetCamera>());
            world.despawn(root);
            assert_eq!(world.query::<&Node>().iter(&world).count(), 0);
            assert_eq!(world.query::<&SdfShape>().iter(&world).count(), 0);
        }
    }
}
