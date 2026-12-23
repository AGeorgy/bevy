//! Check independent samples, not only the box computed by the renderer.
#[path = "../../src/variants/bounds.rs"]
mod spatial;
use bevy_math::{Affine2, Rect, Vec2};
use bevy_sdf::{modifiers::Modifier, Shape, Trace};
use bevy_sdf_ui::{SdfEffects, SdfStroke, Shadow, StrokeAlignment, StrokeWidth};
use spatial::{Query, Support};

#[test]
fn transformed_u4_contours_stay_inside() {
    let t = Affine2::from_scale_angle_translation(Vec2::new(-2., 0.6), 0.73, Vec2::new(13., -23.));
    let shapes = [
        Shape::triangle([[0., 0.], [8., 12.], [-3., 4.]]),
        Shape::oriented_box([-4., 12.], [20., -3.], 8.),
        Shape::segment([3., 8.], [20., -7.], 0.),
        Shape::pie(14., 0.2, 2.4),
        Shape::quadratic([0., 0.], [50., 100.], [100., 0.], 0.),
        Shape::cubic([[0., 0.], [1., 4.], [2., 4.], [3., 0.]], 0.001),
        Shape::parabola_segment(20., 32.),
        Shape::cut_disk(5., -3.),
        Shape::egg(60., 16., 30., 0.8),
        Shape::star(7, 12., 5.),
        Shape::oriented_vesica([0., -50.], [0., 50.], 60.),
    ];
    for shape in shapes.map(Result::unwrap) {
        let b = Support::new(&shape, t, &[])
            .unwrap()
            .extent(Query::Range(0.))
            .unwrap();
        for curve in shape.traces(Affine2::IDENTITY).unwrap() {
            for j in 0..=512 {
                let u = j as f32 / 512.;
                let p = match curve {
                    Trace::Line(a, b) => a.lerp(b, u),
                    Trace::Harmonic {
                        center,
                        u: x,
                        v: y,
                        start,
                        sweep,
                    } => {
                        let a = start + u * sweep;
                        center + x * bevy_math::ops::cos(a) + y * bevy_math::ops::sin(a)
                    }
                    Trace::Polynomial([a, b, c], Some([lo, hi])) => {
                        let v = lo + u * (hi - lo);
                        a + v * (b + v * c)
                    }
                    _ => panic!("expected a finite contour"),
                };
                assert!(
                    b.inflate(0.001).contains(t.transform_point2(p)),
                    "{shape:?} {p:?} {b:?}"
                );
            }
        }
    }
    let arch = Shape::quadratic([0., 0.], [50., 100.], [100., 0.], 0.).unwrap();
    let b = Support::new(&arch, Affine2::IDENTITY, &[])
        .unwrap()
        .extent(Query::Range(0.))
        .unwrap();
    assert!((b.max.y - 50.).abs() < 0.001);
    assert!(Support::new(&Shape::parabola(1.).unwrap(), t, &[]).is_none());
}
#[test]
fn exact_and_unbounded_queries_never_reject() {
    let disk = Shape::circle(10.).unwrap();
    let b = Support::new(&disk, Affine2::IDENTITY, &[]).unwrap();
    assert!(b.extent(Query::Exact).is_none());
    assert!(b.extent(Query::Range(f32::INFINITY)).is_none());
    assert!(b.extent(Query::Range(-1.)).is_none());
    let band = b.extent(Query::Range(5.)).unwrap();
    assert!(band.contains(Vec2::new(14., 0.)));
    assert!(!band.contains(Vec2::new(16., 0.)));
    assert!(Support::new(&disk, Affine2::ZERO, &[]).is_none());
    assert!(Support::new(
        &disk,
        Affine2::IDENTITY,
        &[Modifier::grid([30., 30.], [0., 0.]).unwrap()]
    )
    .is_none());
}
#[test]
fn paint_reach_precedes_clipping_and_preserves_a_derivative_guard() {
    let shape = Shape::circle(10.).unwrap();
    let t = Affine2::from_scale(Vec2::new(2., 0.5));
    let mut support = Support::new(&shape, t, &[]).unwrap();
    support.stroke = Some(SdfStroke {
        alignment: StrokeAlignment::Outer,
        width: StrokeWidth::Scaled(4_f32.try_into().unwrap()),
        ..Default::default()
    });
    support.effects = Some(SdfEffects {
        shadow: Some(
            Shadow::new([50., 0.], Default::default(), 3_f32.try_into().unwrap()).unwrap(),
        ),
        ..Default::default()
    });
    let paint = support.extent(Query::Coverage).unwrap();
    assert!(paint.contains(Vec2::new(28.5, 0.)));
    assert!(paint.contains(Vec2::new(125., 0.)));
    let clipped = spatial::clip(
        paint,
        Rect::new(-5., -10., 5., 10.),
        Affine2::from_translation(Vec2::new(-25., 0.)),
    );
    assert!(clipped.contains(Vec2::new(31., 0.)));
    assert!(!clipped.contains(Vec2::new(40., 0.)));
    support.effects = None;
    support.stroke = Some(SdfStroke {
        alignment: StrokeAlignment::Outer,
        width: StrokeWidth::Fixed(8_f32.try_into().unwrap()),
        ..Default::default()
    });
    assert!(support
        .extent(Query::Coverage)
        .unwrap()
        .contains(Vec2::new(0., 13.5)));
}
#[test]
fn deformation_and_finite_blend_extend_the_query() {
    let shape = Shape::circle(10.).unwrap();
    let moves = [Modifier::wave(18., 50., 0.).unwrap()];
    let b = Support::new(&shape, Affine2::IDENTITY, &moves).unwrap();
    let reach = b.extent(Query::Range(4.)).unwrap();
    assert!(reach.max.y >= 32.);
    assert!(reach.min.y <= -32.);
    for y in -38..=38 {
        for x in -18..=18 {
            let p = Vec2::new(x as f32, y as f32);
            if shape.modified_distance(p.into(), &moves).unwrap() <= 4. {
                assert!(reach.contains(p));
            }
        }
    }
}

#[test]
fn sampled_pixel_footprint_survives_shear_wave_and_reflection() {
    let shape = Shape::circle(8.).unwrap();
    let moves = [Modifier::wave(6., 12., 0.3).unwrap()];
    for scale in [Vec2::new(-3., 0.5), Vec2::new(0.35, 1.8)] {
        let t = Affine2::from_scale_angle_translation(scale, 0.5, Vec2::new(0.3, 1.1))
            * Affine2::from_angle(-0.2);
        let mut b = Support::new(&shape, t, &moves).unwrap();
        b.aa = bevy_sdf_ui::SdfAntialias(2_f32.try_into().unwrap());
        let paint = b.extent(Query::Coverage).unwrap();
        let d = |p| {
            shape
                .modified_distance(t.inverse().transform_point2(p).into(), &moves)
                .unwrap()
        };
        let mut hits = 0;
        for y in -70..70 {
            for x in -70..70 {
                let p = Vec2::new(x as f32, y as f32) + 0.5;
                let slope = Vec2::new(d(p) - d(p + Vec2::X), d(p) - d(p + Vec2::Y)).length();
                if d(p) <= slope {
                    assert!(paint.contains(p), "{paint:?} excludes {p}");
                    hits += 1;
                }
            }
        }
        assert!(hits > 30);
    }
}

#[test]
fn clip_is_projected_from_all_four_corners() {
    let t = Affine2::from_scale_angle_translation(Vec2::new(3., 1.), 0.8, Vec2::new(-7., 8.));
    let local = Rect::new(-3., -9., 3., 9.);
    let all = Rect::new(-100., -100., 100., 100.);
    let out = spatial::clip(all, local, t.inverse());
    for x in [-3., 3.] {
        for y in [-9., 9.] {
            assert!(out.contains(t.transform_point2(Vec2::new(x, y))));
        }
    }
    assert!(out.width() < 40.);
    assert_eq!(spatial::clip(all, local, Affine2::ZERO), all);
}
