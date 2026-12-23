//! Keep entities live through both sides of each projected threshold.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
        Render, RenderApp, RenderSystems,
    },
    sdf::{
        composition::{Boolean, Join},
        Shape,
    },
    sdf_ui::{SdfComposition, SdfFill, SdfShape, SdfStroke, StrokeWidth},
    sdf_ui_render::{
        diagnostics::{DisplayPolicy, Experiment},
        SdfUiCamera,
    },
};
#[path = "support/archive.rs"]
mod archive;
#[path = "support/ready.rs"]
mod ready;
mod support;

const ZOOM: [f32; 10] = [1.31, 1., 1.02, 0.99, 1.14, 1.26, 1.02, 0.97, 1.03, 1.31];

#[derive(Resource)]
struct Scene {
    image: Handle<Image>,
    step: usize,
    wait: u8,
}
#[derive(Component)]
struct Mark {
    factor: f32,
    tiny: bool,
}

fn main() -> AppExit {
    let mut app = support::app();
    let mode = std::env::args().nth(1).unwrap();
    let mut experiment = Experiment::select(&mode).unwrap();
    // Explicit simulations. Never interpret the window backing scale as DPI.
    let policy = match std::env::args().nth(2).as_deref() {
        Some("logical2") => DisplayPolicy::Logical {
            pixels_per_unit: 2.,
        },
        Some("angular2") => DisplayPolicy::Angular {
            ppi: 144.,
            distance_mm: 800.,
        },
        Some("unknown") => DisplayPolicy::Angular {
            ppi: 0.,
            distance_mm: 0.,
        },
        Some("pixels2") | None => DisplayPolicy::Pixels,
        _ => panic!("Unknown simulated display profile"),
    };
    experiment.set_display(policy);
    app.sub_app_mut(RenderApp)
        .insert_resource(experiment)
        .add_systems(Render, observe.after(RenderSystems::Render));
    ready::install(&mut app);
    app.add_systems(Startup, setup).add_systems(Update, capture);
    support::run(app)
}
fn observe(e: Res<Experiment>, mut last: Local<Option<[usize; 5]>>) {
    if let Some(t) = e.tiles() {
        assert_eq!(e.requested(), e.actual());
        if *last != t.detail {
            println!("levels {:?} reductions {:?}", t.detail, t.reductions);
            *last = t.detail;
        }
    }
}
fn transform(step: usize, tiny: bool) -> UiTransform {
    let mut t = UiTransform::from_scale(Vec2::splat(ZOOM[step]));
    if tiny && step == 8 {
        t.translation = Val2::px(0.5, 0.5);
    }
    t
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(193, 97, TextureFormat::Rgba8Unorm, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((
            SdfUiCamera,
            RenderTarget::Image(image.clone().into()),
            Msaa::Off,
        ))
        .id();
    for (x, r, color) in [
        (32, 16., [1., 0., 0., 1.]),
        (80, 6., [1., 1., 0., 1.]),
        (128, 2., [1., 0., 0., 0.6]),
        (128, 2., [0., 0., 1., 0.45]),
        (160, 0.125, [1.; 4]),
    ] {
        let [red, green, blue, alpha] = color;
        let tiny = x == 160;
        commands.spawn((
            UiTargetCamera(camera),
            Node {
                left: px(x - 1),
                top: px(47),
                width: px(2),
                height: px(2),
                position_type: PositionType::Absolute,
                ..default()
            },
            transform(0, tiny),
            Mark { tiny, factor: 1. },
            SdfShape(Shape::circle(r).unwrap()),
            SdfFill::solid(LinearRgba::new(red, green, blue, alpha)).unwrap(),
        ));
    }
    let factor = if matches!(
        std::env::args().nth(2).as_deref(),
        Some("logical2" | "angular2" | "pixels2")
    ) {
        2.
    } else {
        1.
    };
    let node = |x, y| Node {
        left: px(x),
        top: px(y),
        width: px(2),
        height: px(2),
        position_type: PositionType::Absolute,
        ..default()
    };
    let mark = || Mark {
        tiny: false,
        factor,
    };
    let initial = UiTransform::from_scale(Vec2::splat(factor * ZOOM[0]));
    let white = SdfFill::solid(LinearRgba::WHITE).unwrap();
    let stroke = SdfStroke {
        width: StrokeWidth::Scaled(0.7_f32.try_into().unwrap()),
        paint: white,
        ..default()
    };
    for (x, shape) in [
        (
            24,
            Shape::polygon(&[[-4., -4.], [0., -4.], [4., -4.], [0., 4.]]).unwrap(),
        ),
        (
            64,
            Shape::quadratic([-4., 1.], [0., -4.], [4., 1.], 0.).unwrap(),
        ),
        (
            104,
            Shape::polyline(&[[-4., 0.], [-2., 1.], [0., 2.], [4., -2.]], 0.).unwrap(),
        ),
    ] {
        let open = shape.is_open();
        let mut entity = commands.spawn((
            UiTargetCamera(camera),
            node(x - 1, 79),
            mark(),
            initial,
            white,
            SdfShape(shape),
        ));
        if open {
            entity.insert((SdfFill::NONE, stroke));
        }
    }
    let cut = commands
        .spawn((
            UiTargetCamera(camera),
            node(143, 79),
            mark(),
            initial,
            white,
            SdfComposition(Join {
                operation: Boolean::Subtract,
                ..default()
            }),
        ))
        .id();
    commands.spawn((
        ChildOf(cut),
        node(0, 0),
        SdfShape(Shape::circle(1.6).unwrap()),
    ));
    let remote = commands
        .spawn((ChildOf(cut), node(0, 0), SdfComposition::default()))
        .id();
    for x in [20, 21] {
        commands.spawn((
            ChildOf(remote),
            node(x, 0),
            SdfShape(Shape::circle(1.).unwrap()),
        ));
    }
    commands.spawn((
        ChildOf(cut),
        node(0, 0),
        SdfShape(Shape::circle(4.).unwrap()),
    ));
    commands.insert_resource(Scene {
        image,
        step: 0,
        wait: 2,
    });
}
fn capture(mut commands: Commands, ready: Res<ready::Ready>, mut scene: ResMut<Scene>) {
    if !ready.get() || scene.wait == 0 {
        return;
    }
    scene.wait -= 1;
    if scene.wait == 0 {
        commands
            .spawn(Screenshot::image(scene.image.clone()))
            .observe(check);
    }
}
fn check(
    event: On<ScreenshotCaptured>,
    mut commands: Commands,
    mut scene: ResMut<Scene>,
    mut marks: Query<(&Mark, &mut UiTransform)>,
) {
    archive::save(&event.image, &format!("lod-{:02}", scene.step));
    let bytes = event.image.data.as_ref().unwrap();
    assert_eq!(bytes[(48 * 193 + 160) * 4] > 0, scene.step == 8);
    assert_eq!(bytes[(80 * 193 + 144) * 4], 0, "nested hole filled");
    assert!(
        bytes[(80 * 193 + 146) * 4] > 0 || bytes[(80 * 193 + 149) * 4] > 0,
        "missing annulus"
    );
    scene.step += 1;
    if scene.step == ZOOM.len() {
        commands.write_message(AppExit::Success);
        return;
    }
    for (mark, mut t) in &mut marks {
        *t = transform(scene.step, mark.tiny);
        t.scale *= mark.factor;
    }
    scene.wait = 3;
}
