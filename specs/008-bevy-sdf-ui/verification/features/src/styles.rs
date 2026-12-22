//! Exercise the real editor controls. Compare live edits with a clean rebuild
//! in the same viewport and check that removing effects restores the source.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    sdf::Shape,
    sdf_ui::*,
    sdf_ui_render::SdfUiCamera,
};
#[allow(dead_code, reason = "The probe uses only the gallery control model.")]
#[path = "../../../../../examples/ui/sdf_ui_showcase.rs"]
mod showcase;
use showcase::editor::Draft;
#[path = "support/ready.rs"]
mod ready;
mod support;

const SIDE: u32 = 24;
const COLS: u32 = 8;
const BATCH: usize = 64;
#[derive(Resource)]
struct Scene {
    image: Handle<Image>,
    items: Vec<(Entity, Entity)>,
    cases: Vec<Draft>,
    start: usize,
    phase: u32,
    frame: u32,
    baseline: Vec<u8>,
    edited: Vec<u8>,
    changed: usize,
}
fn cases() -> Vec<Draft> {
    let mut list = Vec::new();
    let reset = Draft::new(1);
    for page in 1..Draft::PAGE_COUNT {
        for (i, &initial) in reset.values(page).iter().enumerate() {
            let [low, high] = reset.limits(page, i);
            for v in [initial, low, high] {
                let mut draft = Draft::new(1);
                // Activate the parent feature when exercising a dependent knob.
                match (page, i) {
                    (2, 4..) | (3, 1..) => draft.set(3, 0, 6.).unwrap(),
                    (4, 2..=6) => draft.set(4, 0, 2.).unwrap(),
                    (4, 9) | (6, _) => draft.set(4, 0, 4.).unwrap(),
                    (7, 2 | 4) => draft.set(7, 3, 0.03).unwrap(),
                    (8, 1 | 2) => draft.set(8, 0, 6.).unwrap(),
                    (9, 1..) | (19 | 20, _) => {
                        draft.set(9, 0, 8.).unwrap();
                        draft.set(9, 1, 44.).unwrap();
                    }
                    (12, 0) | (16, 0..=3) => draft.set(12, 1, 0.8).unwrap(),
                    (12, 2) | (16, 4..) => draft.set(12, 3, 0.8).unwrap(),
                    (12, 5..=7) | (17, _) => draft.set(12, 8, 0.7).unwrap(),
                    (15, 4..) | (22, _) => draft.set(15, 3, 1.).unwrap(),
                    (21, 1..) => draft.set(21, 0, 1.).unwrap(),
                    _ => {}
                }
                draft
                    .set(page, i, v)
                    .unwrap_or_else(|e| panic!("Page {page}, field {i}, value {v}: {e}"));
                list.push(draft);
            }
        }
    }
    for space in 0..11 {
        for kind in 1..=5 {
            for extent in 0..if kind == 2 { 6 } else { 1 } {
                for coat in [0., 1.] {
                    let mut d = Draft::new(1);
                    for (i, v) in [
                        (0, kind as f32),
                        (4, extent as f32),
                        (7, space as f32),
                        (8, coat),
                    ] {
                        d.set(4, i, v).unwrap();
                    }
                    d.set(3, 0, 8.).unwrap();
                    d.set(5, 0, 1.).unwrap();
                    d.set(5, 3, 0.5).unwrap();
                    list.push(d);
                }
            }
        }
    }
    for bits in 0..128 {
        let mut d = Draft::new(1);
        for (page, index, value) in [
            (12, 1, 1.),
            (12, 3, 1.),
            (12, 4, 3.),
            (12, 8, 1.),
            (13, 2, 24.),
            (14, 4, 3.),
        ] {
            d.set(page, index, value).unwrap();
        }
        for i in 0..7 {
            d.set(23, i, ((bits >> i) & 1) as f32).unwrap();
        }
        list.push(d);
    }
    list
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(
        COLS * SIDE,
        BATCH as u32 / COLS * SIDE,
        TextureFormat::Rgba8Unorm,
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
        items.push((tile, commands.spawn(ChildOf(tile)).id()));
    }
    commands.insert_resource(Scene {
        image,
        items,
        cases: cases(),
        start: 0,
        phase: 0,
        frame: 0,
        baseline: vec![],
        edited: vec![],
        changed: 0,
    });
}
fn update(mut commands: Commands, mut scene: ResMut<Scene>, ready: Res<ready::Ready>) {
    if scene.frame >= 2 && !ready.get() {
        return;
    }
    scene.frame += 1;
    if scene.frame == 1 {
        for i in 0..BATCH {
            let (tile, mut id) = scene.items[i];
            if scene.phase == 2 {
                commands.entity(id).despawn();
                id = commands.spawn(ChildOf(tile)).id();
                scene.items[i].1 = id;
            }
            let mut item = commands.entity(id);
            item.remove::<(
                SdfEffects,
                SdfLighting,
                SdfModifiers,
                SdfOcclusion,
                SdfGradients,
                SdfMask,
                SdfCopies,
                SdfStroke,
                LightMode,
            )>();
            let reset = Draft::new(1);
            let d = if scene.phase == 0 {
                &reset
            } else {
                scene.cases.get(scene.start + i).unwrap_or(&reset)
            };
            let (t, aa) = d.placement(0.25);
            item.insert((
                Node {
                    width: px(SIDE),
                    height: px(SIDE),
                    ..default()
                },
                t,
                aa,
                SdfFill::default(),
                SdfShape(Shape::rounded_box(60., 48., [8.; 4]).unwrap()),
            ));
            d.apply(&mut item, 1.25);
        }
    }
    if scene.frame
        == if scene.start == 0 && scene.phase == 0 {
            12
        } else {
            4
        }
    {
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
        &format!("styles-{:03}-{}", scene.start, scene.phase),
    );
    let bytes = event.image.data.as_ref().unwrap();
    assert_eq!(bytes.len(), BATCH * SIDE as usize * SIDE as usize * 4);
    match scene.phase {
        0 => {
            if scene.start == 0 {
                assert!(bytes.as_chunks::<4>().0.iter().any(|p| p[0] == 255));
                assert!(bytes.as_chunks::<4>().0.iter().any(|p| p[0] == 0));
                println!("Reset source image verified, {} cases", scene.cases.len());
                scene.baseline.clone_from(bytes);
            } else {
                assert!(
                    scene.baseline == *bytes,
                    "source did not recover after batch {}",
                    scene.start / BATCH
                );
            }
            if scene.start >= scene.cases.len() {
                println!("{} style cases, {} visibly different from reset, all fresh comparisons and resets passed",scene.cases.len(),scene.changed);
                assert!(scene.changed > 0);
                commands.write_message(AppExit::Success);
                return;
            }
        }
        1 => {
            for i in 0..BATCH as u32 {
                let changed = (0..SIDE).any(|y| {
                    let start =
                        ((i / COLS * SIDE + y) * COLS * SIDE + i % COLS * SIDE) as usize * 4;
                    let range = start..start + SIDE as usize * 4;
                    bytes[range.clone()] != scene.baseline[range]
                });
                let case = scene.start + i as usize;
                if case == scene.cases.len() - 128 {
                    assert!(!changed, "all seven effects off must restore the source");
                }
                if case + 1 == scene.cases.len() {
                    assert!(changed, "the full effect stack must change pixels");
                }
                if changed {
                    scene.changed += 1;
                }
            }
            scene.edited.clone_from(bytes);
        }
        _ => {
            assert!(
                scene.edited == *bytes,
                "live and fresh pixels differ in batch {}",
                scene.start / BATCH
            );
            scene.start += BATCH;
        }
    }
    scene.phase = (scene.phase + 1) % 3;
    scene.frame = 0;
}
fn main() -> AppExit {
    let mut app = support::app();
    ready::install(&mut app);
    app.add_systems(Startup, setup).add_systems(Update, update);
    support::run(app)
}
