//! Compare unpainted geometric coverage with independent physical distances.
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
#[path = "../../../../../crates/bevy_sdf_ui_render/tests/support/edge.rs"]
mod edge;
#[path = "support/ready.rs"]
mod ready;
mod support;
#[derive(Resource)]
struct Target(Handle<Image>, Option<Vec<u8>>);
fn main() -> AppExit {
    let mut app = support::app();
    ready::install(&mut app);
    app.add_systems(Startup, setup).add_systems(Update, capture);
    support::run(app)
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(80, 40, TextureFormat::Rgba8Unorm, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((
            SdfUiCamera,
            RenderTarget::Image(image.clone().into()),
            Msaa::Off,
        ))
        .id();
    for i in [4, 9] {
        let border = i == 4;
        let h = if border { 28. } else { 21. };
        let mut item = commands.spawn((
            UiTargetCamera(camera),
            Node {
                position_type: PositionType::Absolute,
                width: px(28),
                height: px(h),
                ..default()
            },
            if border {
                UiTransform::from_xy(px(6), px(6))
            } else {
                UiTransform {
                    translation: Val2::px(50., 13.),
                    rotation: Rot2::degrees(90.),
                    scale: Vec2::splat(1.1),
                }
            },
            SdfShape(Shape::rounded_box(28., h, [if border { 0. } else { 4.2 }; 4]).unwrap()),
        ));
        if border {
            item.insert((
                SdfFill::NONE,
                SdfStroke {
                    width: StrokeWidth::Scaled(2_f32.try_into().unwrap()),
                    alignment: StrokeAlignment::Inner,
                    paint: SdfFill::default(),
                },
            ));
        }
    }
    commands.insert_resource(Target(image, None));
}
fn capture(
    mut commands: Commands,
    ready: Res<ready::Ready>,
    target: Res<Target>,
    mut sent: Local<u32>,
) {
    if !ready.get() {
        return;
    }
    *sent += 1;
    if *sent == 2 || (*sent >= 6 && target.1.is_some() && *sent < 100) {
        if target.1.is_some() {
            *sent = 100;
        }
        commands
            .spawn(Screenshot::image(target.0.clone()))
            .observe(check);
    }
}
#[path = "support/archive.rs"]
mod archive;
fn check(
    event: On<ScreenshotCaptured>,
    mut commands: Commands,
    mut target: ResMut<Target>,
    items: Query<Entity, With<SdfShape>>,
) {
    let bytes = event.image.data.as_ref().unwrap();
    if let Some(first) = &target.1 {
        archive::save(&event.image, "edges-neutral");
        assert!(bytes == first, "neutral controls changed the same pixels");
        commands.write_message(AppExit::Success);
        return;
    }
    archive::save(&event.image, "edges");
    let mut errors = 0;
    for (offset, case) in [(0, 4), (40, 9)] {
        let mut peak = 0_f64;
        for y in 0..40 {
            for x in 0..40 {
                let got = event
                    .image
                    .get_color_at(offset + x, y)
                    .unwrap()
                    .to_linear()
                    .red;
                let error = (f64::from(got) - edge::reference(case, x, y)).abs();
                peak = peak.max(error);
                errors += usize::from(error > 1. / 255.);
            }
        }
        println!("match-{case:02} peak coverage error {peak}");
    }
    assert_eq!(errors, 0);
    target.1 = Some(bytes.clone());
    for id in &items {
        let mut item = commands.entity(id);
        use bevy::sdf::modifiers::Modifier;
        item.insert((
            SdfModifiers(vec![
                Modifier::offset(0.).unwrap(),
                Modifier::wave(0., 40., 1.).unwrap(),
                Modifier::twist(0.).unwrap(),
            ]),
            SdfMask::new([1, 1], vec![SdfFill::default()]).unwrap(),
        ));
    }
}
