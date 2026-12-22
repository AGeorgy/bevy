//! Exercise hue paths and post-composition appearance on the same target.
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
    ui::InterpolationColorSpace as Space,
};
#[derive(Resource)]
struct Scene(Handle<Image>);
mod support;
fn main() -> AppExit {
    let mut app = support::app();
    app.add_systems(Startup, setup).add_systems(Update, capture);
    support::run(app)
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_target_texture(400, 400, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    let camera = commands
        .spawn((SdfUiCamera, RenderTarget::Image(image.clone().into())))
        .id();
    let red = SdfFill::solid(LinearRgba::new(1., 0., 0., 1.)).unwrap();
    let blue = SdfFill::solid(LinearRgba::new(0., 0., 1., 1.)).unwrap();
    for (i, space) in [
        Space::LinearRgba,
        Space::Srgba,
        Space::Oklaba,
        Space::Oklcha,
        Space::OklchaLong,
        Space::Hsla,
        Space::HslaLong,
        Space::Hsva,
        Space::HsvaLong,
        Space::Okhsla,
        Space::OkhslaLong,
    ]
    .into_iter()
    .enumerate()
    {
        let mut g = SdfGradient::new(
            Ramp::Linear(core::f32::consts::FRAC_PI_2),
            vec![Stop::auto(red), Stop::auto(blue)],
        )
        .unwrap();
        g.space = space;
        commands.spawn((
            UiTargetCamera(camera),
            node((i % 4) as i32 * 100, (i / 4) as i32 * 100, 100, 100),
            SdfShape(Shape::rectangle(100., 100.).unwrap()),
            SdfGradients {
                fill: Some(g),
                stroke: None,
            },
        ));
    }
    let group = commands
        .spawn((
            UiTargetCamera(camera),
            node(300, 200, 100, 100),
            SdfComposition::default(),
            SdfEffects {
                shadow: Some(Shadow::new([12., 0.], red, Default::default()).unwrap()),
                ..default()
            },
        ))
        .id();
    for x in [20, 40] {
        commands.spawn((
            ChildOf(group),
            node(x, 30, 40, 40),
            SdfShape(Shape::circle(20.).unwrap()),
            blue,
            SdfEffects {
                shadow: Some(Shadow::new([-15., 0.], red, Default::default()).unwrap()),
                ..default()
            },
        ));
    }
    // An odd height puts a row of pixel centers exactly on the horizontal axis.
    let mut conic = SdfGradient::new(
        Ramp::Conic {
            center: [0.5; 2],
            start: 0.,
        },
        vec![Stop::auto(red), Stop::auto(blue)],
    )
    .unwrap();
    conic.space = Space::LinearRgba;
    commands.spawn((
        UiTargetCamera(camera),
        node(0, 301, 100, 99),
        SdfShape(Shape::rectangle(100., 99.).unwrap()),
        SdfGradients {
            fill: Some(conic),
            stroke: None,
        },
    ));
    commands.insert_resource(Scene(image));
}
fn capture(mut commands: Commands, scene: Res<Scene>, mut frame: Local<u32>) {
    *frame += 1;
    if *frame == 45 {
        commands
            .spawn(Screenshot::image(scene.0.clone()))
            .observe(check);
    }
    assert!(*frame < 300);
}
fn check(event: On<ScreenshotCaptured>, mut commands: Commands) {
    let image = &event.image;
    if let Some(path) = std::env::var_os("SDF_CAPTURE") {
        image
            .clone()
            .try_into_dynamic()
            .unwrap()
            .to_rgb8()
            .save(path)
            .unwrap();
    }
    let at = |i: u32, x| {
        let c = image
            .get_color_at((i % 4) * 100 + x, (i / 4) * 100 + 50)
            .unwrap()
            .to_linear();
        Vec3::new(c.red, c.green, c.blue)
    };
    for i in 0..11 {
        let center = at(i, 50);
        assert!(
            center.is_finite() && center.max_element() > 0.03,
            "space {i}: {center}"
        );
        assert!(at(i, 1).x > at(i, 1).z && at(i, 98).z > at(i, 98).x);
    }
    assert!(at(0, 50).abs_diff_eq(Vec3::new(0.495, 0., 0.505), 0.01));
    assert!(at(1, 50).abs_diff_eq(Vec3::new(0.21, 0., 0.22), 0.015));
    for i in [3, 5, 7, 9] {
        assert!(at(i, 50).distance(at(i + 1, 50)) > 0.15, "hue pair {i}");
    }
    assert!(at(11, 86).x > 0.99, "missing group shadow");
    assert_eq!(at(11, 12), Vec3::ZERO, "leaked operand shadow");
    assert_eq!(at(11, 50), Vec3::Z);
    println!("11 gradient spaces, short/long hue paths and compound shadow passed");
    assert!(
        at(12, 75).abs_diff_eq(Vec3::new(0.75, 0., 0.25), 0.01),
        "right {:?}",
        at(12, 75)
    );
    assert!(
        at(12, 25).abs_diff_eq(Vec3::new(0.25, 0., 0.75), 0.01),
        "left {:?}",
        at(12, 25)
    );
    commands.write_message(AppExit::Success);
}
fn node(x: i32, y: i32, w: i32, h: i32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        width: px(w),
        height: px(h),
        ..default()
    }
}
