//! Analytic pixel coverage for the 520 by 480 comparison grid's first cell.
//! Coordinates, rotation and the signed contour are evaluated in f64.
pub fn reference(case: u32, x: u32, y: u32) -> f64 {
    let point = [f64::from(x) + 0.5, f64::from(y) + 0.5];
    let (u, v, half_y, r, scale) = match case {
        4 => (point[0] - 20., point[1] - 20., 14., 0., 1.),
        9 => (
            (point[1] - 23.5) / 1.1,
            (24. - point[0]) / 1.1,
            10.5,
            4.2,
            1.1,
        ),
        _ => panic!("Unknown case"),
    };
    let a = u.abs() - 14. + r;
    let b = v.abs() - half_y + r;
    let d = a.max(0.).hypot(b.max(0.)) + a.max(b).min(0.) - r;
    let outer = (0.5 - scale * d).clamp(0., 1.);
    if case == 4 {
        outer - (0.5 - (d + 2.)).clamp(0., 1.)
    } else {
        outer
    }
}
