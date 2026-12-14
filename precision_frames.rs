#[test]
#[ignore = "GPU"]
fn precision_frames() {
    let mut scene = Fixture::new(256);
    let node = scene
        .app
        .world_mut()
        .spawn(Node {
            width: px(255),
            height: px(255),
            ..default()
        })
        .id();
    scene.warm_up();
    let mut bytes = Vec::new();
    for (rx, ry, x, y) in [
        (60., 60., 0., 0.),
        (60., 60., -20., -10.),
        (80., 40., 0., 0.),
        (80., 40., 30., -10.),
        (5., 5., 4., 3.),
        (5., 5., 4., 3_f32.next_down()),
        (5., 5., 4., 3_f32.next_up()),
        (41., 41., 9., 40.),
        (41., 41., 9., 40_f32.next_down()),
        (82., 41., 18., 40.),
        (82., 41., 18., 40_f32.next_down()),
        (1024., 4., 0., 3.999),
        (4., 1024., 3.999, 0.),
        (88.25, 36.75, 24.125, 7.625),
        (111., 37., 88., 31.),
        (37., 111., 31., 88.),
    ] {
        scene
            .app
            .world_mut()
            .entity_mut(node)
            .insert(BackgroundGradient::from(RadialGradient {
                shape: RadialGradientShape::Ellipse(px(rx), px(ry)),
                focal_offset: UiPosition::CENTER.at_px(x, y),
                stops: vec![Color::WHITE.into(), Color::BLACK.into()],
                color_space: InterpolationColorSpace::LinearRgba,
                ..default()
            }));
        let shot = scene.capture();
        for j in 0..256 {
            for i in 0..256 {
                bytes.extend_from_slice(&shot(i, j));
            }
        }
    }
    std::fs::write(std::env::var("PRECISION").unwrap(), bytes).unwrap();
}
