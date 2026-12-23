//! Independent double-precision audit drawings. No production field, color,
//! modifier or geometry evaluator is used here.
use core::f64::consts::{FRAC_1_SQRT_2, PI, SQRT_2};
fn radial(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}
fn mask(d: f64) -> f64 {
    if d <= 0. {
        1.
    } else {
        0.
    }
}

// Minimize the distance to the nearer half of a symmetric quadratic by
// interval contraction. The production implementation solves a cubic.
fn arch(x: f64, y: f64, half: f64, peak: f64) -> f64 {
    let eval = |t: f64| radial(x.abs() - t * half, y - peak * (1. - t * t));
    let (mut a, mut b) = (0., 1.);
    for _ in 0..64 {
        let l = (2. * a + b) / 3.;
        let r = (a + 2. * b) / 3.;
        if eval(l) < eval(r) {
            b = r;
        } else {
            a = l;
        }
    }
    eval((a + b) * 0.5)
}
fn segment(x: f64, y: f64, a: [f64; 2], b: [f64; 2]) -> f64 {
    let [u, v] = [b[0] - a[0], b[1] - a[1]];
    let t = (((x - a[0]) * u + (y - a[1]) * v) / (u * u + v * v)).clamp(0., 1.);
    radial(x - a[0] - t * u, y - a[1] - t * v)
}
/// Individual edge coverages, ordered from the interior to the exterior.
pub fn lens_ramps(distance: f64, width: f64, spread: f64) -> [f64; 2] {
    [-width / 2., width / 2.].map(|edge| {
        if spread == 0. {
            mask(distance - edge)
        } else {
            (0.5 + (edge - distance) / spread).clamp(0., 1.)
        }
    })
}
pub fn reference(case: &str, x: f64, y: f64, scale: f64, time: f64) -> [f64; 4] {
    let value = match case {
        "audit-01" => {
            let a = radial(x + 1., y) - 1.;
            let b = radial(x, y + 1.) - 1.;
            let h = (0.5 + 0.5 * (b - a)).clamp(0., 1.);
            mask(a * h + b * (1. - h) - h * (1. - h))
        }
        "audit-02" => {
            let (x, y) = (x.abs() * scale, y.abs() * scale);
            let d = (x.max(y) - 10. * SQRT_2).max(0.5 * (x + y - 10. * SQRT_2));
            (0.5 + d / 32.).clamp(0., 1.)
        }
        "audit-03" => mask(arch(x * 5., y * 5. + 25., 50., 50.) - 2.),
        "audit-04a" => {
            let shift = 4. * time.sin();
            mask(
                radial(x - shift, y)
                    .min(radial(x - 10. - shift, y))
                    .min(radial(x - 20. - shift, y) - 13.)
                    - 1.,
            )
        }
        "audit-04b" => {
            let v = y - 4. * (x * PI / 6. + time).sin();
            let fold = |a: f64| a - 12. * (a / 12.).round();
            mask((radial(fold(x), fold(v)) - 4.).abs() - 0.75)
        }
        "audit-05" => {
            let u = x.abs() - 3.;
            let length = radial(u, y);
            let nearest = if 5. * u < -3. * length {
                radial(x, y.abs() - 4.)
            } else {
                (length - 5.).abs()
            };
            if length <= 5. && nearest < 3. {
                1.
            } else {
                0.
            }
        }
        "audit-06-ellipse-xor" | "audit-06-ellipse-subtract" => {
            let inside = |cx: f64| ((x - cx) / 10.).powi(2) + (y / 5.).powi(2) <= 1.;
            let a = inside(-time / 2.);
            let b = inside(time / 2.);
            let visible = if case.ends_with("xor") {
                a != b
            } else {
                a && !b
            };
            if visible {
                1.
            } else {
                0.
            }
        }
        "audit-06" => {
            if (x < 0.) != (y < 0.) {
                1.
            } else {
                0.
            }
        }
        "audit-07" => {
            let a = radial(x - 5., y) - 6.;
            let b = radial(x + 5., y) - 6.;
            let h = (1. - (a - b).abs() / 12.).max(0.);
            mask(a.min(b) - 2. * h * h * h)
        }
        "audit-08" => (0.5 - x * scale * 0.5).clamp(0., 1.),
        "audit-09" => return [1. / 255., 0., 0., 1.],
        "audit-10" => {
            let u = x.abs() - 8.;
            let v = y.abs() - 5.;
            let d = radial(u.max(0.), v.max(0.)) + u.max(v).min(0.) - 2.;
            let softness = 4. * (0.5 - (radial(x - 10. * time.sin(), y) - 8.) / 3.).clamp(0., 1.);
            lens_ramps(d, 0., 2. * softness)[0]
        }
        "audit-11" => {
            let points = [[-10., -10.], [10., 10.], [-10., 10.], [10., -10.]];
            let d = points
                .windows(2)
                .map(|w| segment(x, y, w[0], w[1]))
                .fold(f64::INFINITY, f64::min);
            0.5 * mask(d - 1.5)
        }
        "audit-12" => {
            let u = x - 3. * time.sin();
            let v = u * 3_f64.sqrt() * 0.5 + y * 0.5;
            mask(u.min(v).min((u + v - 4.) * FRAC_1_SQRT_2))
        }
        "audit-13" => {
            let along =
                ((12. - x) * (-x) - y * (5. * time.sin() - y)) / ((12. - x) * (12. - x) + y * y);
            let gap = radial(
                x + (12. - x) * along.clamp(0., 1.),
                y * (1. - along.clamp(0., 1.)) - 5. * time.sin(),
            );
            if gap < 2. {
                0.
            } else {
                32. / (32. + radial(12. - x, y))
            }
        }
        "audit-14" => {
            let phase = (time * 10.).rem_euclid(10.);
            let mut d = f64::INFINITY;
            for start in [phase - 10., phase] {
                let end = (start + 7.).min(6.);
                if end >= start.max(0.) {
                    d = d.min(radial(x - x.clamp(start.max(0.), end), y));
                }
            }
            mask(d - 1.)
        }
        "audit-15" => mask(arch(x, y, 1., 1.) - 0.125),
        _ => unreachable!("case validated before rendering"),
    };
    [value, value, value, 1.]
}
