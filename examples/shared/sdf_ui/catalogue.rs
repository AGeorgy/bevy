//! Reset examples indexed by their one-based catalogue identifiers.
use super::{PolygonRadius, Shape};
use core::f32::consts::{PI, TAU};
pub const COUNT: usize = 44;
pub fn example(id: usize) -> Result<Shape, &'static str> {
    let a = [-40., 0.];
    let b = [40., 0.];
    match id {
        1 => Shape::circle(50.),
        2 => Shape::rounded_box(120., 80., [8., 16., 24., 32.]),
        3 => Shape::chamfer_box(120., 80., 12.),
        4 => Shape::rectangle(120., 80.),
        5 => Shape::oriented_box(a, b, 20.),
        6 => Shape::segment(a, b, 0.),
        7 => Shape::rhombus(100., 60.),
        8 => Shape::trapezoid(60., 100., 70.),
        9 => Shape::parallelogram(90., 60., 20.),
        10 => Shape::equilateral(90.),
        11 => Shape::isosceles(80., 100.),
        12 => Shape::triangle([[-40., 30.], [10., -45.], [50., 20.]]),
        13 => Shape::uneven_capsule(a, b, 20., 10.),
        14..=16 => Shape::regular_polygon(
            [5, 6, 8][id - 14],
            PolygonRadius::Circumradius(50_f32.try_into()?),
        ),
        17 => Shape::star(6, 50., 28.867514),
        18 => Shape::star(5, 50., 19.0983),
        19 => Shape::star(5, 50., 25.),
        20 => Shape::pie(50., 0., PI * 0.5),
        21 => Shape::cut_disk(50., 10.),
        22 => Shape::arc(45., 10., 0., PI),
        23 => Shape::ring(50., 10., 0., TAU),
        24 => Shape::horseshoe(36., PI, 25., 10.),
        25 => Shape::vesica(100., 60.),
        26 => Shape::oriented_vesica(a, b, 40.),
        27 => Shape::moon(50., 45., [24., 0.]),
        28 => Shape::circle_cross(50., 0.6),
        29 => Shape::egg(60., 16., 30., 0.8),
        30 => Shape::heart(80.),
        31 => Shape::cross(100., 28., 0.),
        32 => Shape::rounded_x(60., 10.),
        33 => Shape::polygon(&[
            [-40., -30.],
            [40., -30.],
            [10., 0.],
            [40., 30.],
            [-40., 30.],
        ]),
        34 => Shape::ellipse(50., 30.),
        35 => Shape::parabola(0.02),
        36 => Shape::parabola_segment(100., 40.),
        37 => Shape::quadratic(a, [0., -60.], b, 0.),
        38 => Shape::blobby_cross(50., 0.5),
        39 => Shape::tunnel(80., 40.),
        40 => Shape::stairs(5, 16., 12.),
        41 => Shape::quadratic_circle(50.),
        42 => Shape::hyperbola(50., 0.25, 1.),
        43 => Shape::cool_s(100.),
        44 => Shape::circle_wave(22., PI / 3.),
        _ => Err("Unknown shape"),
    }
}
