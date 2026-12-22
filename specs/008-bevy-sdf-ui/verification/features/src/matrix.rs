//! Replay every geometry handle at both endpoints through real Metal readback.
//! Each batch reuses the same entities, including transitions to empty geometry.
use bevy::sdf::modifiers::Modifier;
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    sdf::{CornerProfile, PolygonRadius, Shape},
    sdf_ui::{SdfAntialias, SdfFill, SdfModifiers, SdfShape, SdfStroke, StrokeWidth},
    sdf_ui_render::SdfUiCamera,
};
#[path = "../../../../../examples/shared/sdf_ui/catalogue.rs"]
mod catalogue;
#[path = "support/ready.rs"]
mod ready;
mod support;

const SIDE: u32 = 32;
const COLS: u32 = 8;
const BATCH: usize = 48;
struct Case {
    label: String,
    shape: Shape,
    edits: Vec<Modifier>,
}
fn cases() -> Vec<Case> {
    let mut list = Vec::new();
    for id in 1..=catalogue::COUNT + catalogue::EXTRA {
        let row = catalogue::row(id).unwrap();
        let initial = row.values();
        list.push(Case {
            label: format!("{id}/default"),
            shape: catalogue::example(id).unwrap(),
            edits: vec![],
        });
        for (i, field) in row.fields.iter().enumerate() {
            assert!(field.step > 0.);
            for value in catalogue::endpoints(id, i, &initial) {
                let shape = row.edit(&mut initial.clone(), i, value).unwrap();
                list.push(Case {
                    label: format!("{id}/{i}/{value}"),
                    shape,
                    edits: vec![],
                });
            }
        }
    }
    let edits = [
        Modifier::offset(4.).unwrap(),
        Modifier::shell(3.).unwrap(),
        Modifier::bands(12., 2., 0.).unwrap(),
    ];
    for a in 0..3 {
        for b in 0..3 {
            if a != b {
                let c = 3 - a - b;
                list.push(Case {
                    label: format!("order {a}{b}{c}"),
                    shape: Shape::circle(22.).unwrap(),
                    edits: vec![edits[a], edits[b], edits[c]],
                });
            }
        }
    }
    // Cross both permutation sets independently of the editor implementation.
    let domain = [
        Modifier::wave(4., 38., 0.4).unwrap(),
        Modifier::bend(0.012).unwrap(),
        Modifier::twist(-0.02).unwrap(),
        Modifier::rotate(0.8).unwrap(),
    ];
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                if a == b || b == c || c == a {
                    continue;
                }
                let d = 6 - a - b - c;
                for i in 0..3 {
                    for j in 0..3 {
                        if i == j {
                            continue;
                        }
                        let k = 3 - i - j;
                        list.push(Case {
                            label: format!("order {i}{j}{k}/{a}{b}{c}{d}"),
                            shape: Shape::rectangle(48., 27.).unwrap(),
                            edits: vec![
                                edits[i], edits[j], edits[k], domain[a], domain[b], domain[c],
                                domain[d],
                            ],
                        });
                    }
                }
            }
        }
    }
    list
}
#[derive(Resource)]
struct Scene {
    image: Handle<Image>,
    items: Vec<Entity>,
    cases: Vec<Case>,
    start: usize,
    pose: usize,
    frame: u32,
    checked: usize,
    edge: usize,
    wrong: usize,
}
const POSES: [(f32, [f32; 2]); 3] = [(0.25, [0., 0.]), (0.5, [1.25, -2.25]), (1., [-3.25, 1.25])];
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(
        COLS * SIDE,
        BATCH as u32 / COLS * SIDE,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((SdfUiCamera, RenderTarget::Image(image.clone().into())))
        .id();
    let mut items = Vec::new();
    for i in 0..BATCH as u32 {
        let tile = commands
            .spawn((
                UiTargetCamera(camera),
                Node {
                    position_type: PositionType::Absolute,
                    left: px((i % COLS) * SIDE),
                    top: px((i / COLS) * SIDE),
                    width: px(SIDE),
                    height: px(SIDE),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .id();
        items.push(
            commands
                .spawn((
                    ChildOf(tile),
                    Node {
                        width: px(SIDE),
                        height: px(SIDE),
                        ..default()
                    },
                    SdfAntialias(0_f32.try_into().unwrap()),
                ))
                .id(),
        );
    }
    commands.insert_resource(Scene {
        image,
        items,
        cases: cases(),
        start: 0,
        pose: 0,
        frame: 0,
        checked: 0,
        edge: 0,
        wrong: 0,
    });
}
fn update(mut commands: Commands, mut scene: ResMut<Scene>, ready: Res<ready::Ready>) {
    if scene.frame >= 2 && !ready.get() {
        return;
    }
    let (zoom, [x, y]) = POSES[scene.pose];
    scene.frame += 1;
    if scene.frame == 1 {
        for (i, &entity) in scene.items.iter().enumerate() {
            let mut item = commands.entity(entity);
            item.remove::<(SdfShape, SdfStroke, SdfModifiers)>();
            if let Some(case) = scene.cases.get(scene.start + i) {
                item.insert((
                    SdfShape(case.shape.clone()),
                    UiTransform {
                        scale: Vec2::splat(zoom),
                        translation: Val2::px(x, y),
                        ..default()
                    },
                ));
                if !case.edits.is_empty() {
                    item.insert(SdfModifiers(case.edits.clone()));
                }
                if case.shape.is_open() {
                    item.insert(SdfStroke {
                        paint: SdfFill::default(),
                        width: StrokeWidth::Scaled(6_f32.try_into().unwrap()),
                        ..default()
                    });
                }
            }
        }
    }
    if scene.frame == 4 {
        commands
            .spawn(Screenshot::image(scene.image.clone()))
            .observe(check);
    }
}
#[path = "support/archive.rs"]
mod archive;
fn check(event: On<ScreenshotCaptured>, mut scene: ResMut<Scene>, mut commands: Commands) {
    archive::save(
        &event.image,
        &format!("geometry-{}-{:03}", scene.pose, scene.start),
    );
    let (zoom, offset) = POSES[scene.pose];
    let (mut checked, mut edge, mut wrong) = (0, 0, 0);
    for (i, case) in scene.cases.iter().skip(scene.start).take(BATCH).enumerate() {
        if std::env::var_os("SDF_EVIDENCE").is_some() {
            println!("tile {} {} {i} {}", scene.pose, scene.start, case.label);
        }
        let mut failed = false;
        for y in 0..SIDE {
            for x in 0..SIDE {
                let p =
                    (Vec2::new(x as f32, y as f32) + 0.5 - SIDE as f32 * 0.5 - Vec2::from(offset))
                        / zoom;
                let d = case
                    .shape
                    .modified_distance(p.into(), &case.edits)
                    .unwrap_or(f32::INFINITY)
                    - if case.shape.is_open() { 3. } else { 0. };
                if d.abs() < 0.01 {
                    edge += 1;
                }
                let color = event
                    .image
                    .get_color_at((i as u32 % COLS) * SIDE + x, (i as u32 / COLS) * SIDE + y)
                    .unwrap()
                    .to_linear();
                checked += 1;
                let want = if d <= 0. { 1. } else { 0. };
                if [color.red, color.green, color.blue]
                    .iter()
                    .any(|c| (c - want).abs() > 0.02)
                {
                    if !failed {
                        println!("{} zoom {zoom} at {p:?} d={d} actual={color:?}", case.label);
                    }
                    failed = true;
                    wrong += 1;
                }
            }
        }
    }
    scene.checked += checked;
    scene.edge += edge;
    scene.wrong += wrong;
    scene.start += BATCH;
    scene.frame = 0;
    if scene.start >= scene.cases.len() {
        println!(
            "{} cases at {zoom}, cumulative {} checked, {} near edges, {} wrong",
            scene.cases.len(),
            scene.checked,
            scene.edge,
            scene.wrong
        );
        scene.start = 0;
        scene.pose += 1;
        if scene.pose == POSES.len() {
            assert_eq!(scene.wrong, 0);
            commands.write_message(AppExit::Success);
        }
    }
}
fn main() -> AppExit {
    let mut app = support::app();
    ready::install(&mut app);
    app.add_systems(Startup, setup).add_systems(Update, update);
    support::run(app)
}
