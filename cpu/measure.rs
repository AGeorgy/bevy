#[cfg(test)]
mod vertex_cpu_probe {
    use super::*;
    fn original_clearance(radius: f64, scaled: bevy_math::DVec2) -> f64 {
        let components = scaled.abs();
        let major = components.max_element();
        let minor = components.min_element();
        let difference = radius - major;
        let sum = radius + major;
        let remaining = difference * sum;
        let minor_squared = minor * minor;
        if remaining == minor_squared {
            // Break rounded ties with the residuals. An epsilon would move interior foci.
            return difference.mul_add(sum, -remaining) - minor.mul_add(minor, -minor_squared);
        }
        remaining - minor_squared
    }

    fn original_payload(
        center: Vec2,
        size: Vec2,
        offset: Vec2,
        transform: Affine2,
    ) -> RadialPayload {
        let ratio = if size.y != 0. { size.x / size.y } else { 1. };
        let centered = RadialPayload {
            start: center,
            aspect_ratio: if ratio.is_finite() { ratio } else { 1. },
            focal_coefficient: 1.,
            focus: Vec2::ZERO,
        };
        if offset == Vec2::ZERO
            || !offset.is_finite()
            || !size.is_finite()
            || size.min_element() <= 0.
            || !ratio.is_finite()
        {
            return centered;
        }
        let delta = offset.as_dvec2();
        let radii = size.as_dvec2();
        // Dividing first can round (9, 40) inside a circle of radius 41.
        let scale = Vec2::new(size.y, size.x).as_dvec2();
        let radius = radii.x * radii.y;
        let radius_squared = radius * radius;
        let scaled = delta * scale;
        let mut start = if original_clearance(radius, scaled) <= 0. {
            let rim = delta * (radius / scaled.length());
            let length = transform.transform_vector2(rim.as_vec2()).length();
            if !length.is_finite() || length <= 0. {
                return centered;
            }
            // Inset half a physical pixel, capped at half the ray.
            let inset = (0.5 / f64::from(length)).min(0.5);
            (center.as_dvec2() + rim * (1. - inset)).as_vec2()
        } else {
            center + offset
        };
        if !start.is_finite() || start == center {
            return centered;
        }
        let coefficient = |p: Vec2| {
            let offset = p.as_dvec2() - center.as_dvec2();
            original_clearance(radius, offset * scale) / radius_squared
        };
        let mut a = coefficient(start);
        if a <= 0. {
            // Adding the center can round an interior focus onto the rim.
            for axis in 0..2 {
                if start[axis] > center[axis] {
                    start[axis] = start[axis].next_down();
                } else if start[axis] < center[axis] {
                    start[axis] = start[axis].next_up();
                }
            }
            a = coefficient(start);
            if a <= 0. || start == center {
                return centered;
            }
        }
        RadialPayload {
            start,
            aspect_ratio: ratio,
            focal_coefficient: a as f32,
            focus: ((start.as_dvec2() - center.as_dvec2()) / radii).as_vec2(),
        }
    }

    #[test]
    fn cpu_compare() {
        use std::{hint::black_box, time::Instant};
        let mut state = 451u32;
        let mut next = || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state % 3300000 + 1) as i128
        };
        let mut delta = [0, 0];
        let mut failures = [0, 0];
        let mut cases = Vec::new();
        for _ in 0..100_000 {
            let (u, v) = (next(), next());
            let rx = 5 * u;
            let ry = 5 * v;
            let size = Vec2::new(rx as f32, ry as f32) / 65536.;
            let rim = Vec2::new((3 * u) as f32, (4 * v) as f32) / 65536.;
            let inside = Vec2::new(rim.x, rim.y.next_down());
            let dy = (rim.y - inside.y) * 65536.;
            // Here normalized y changes from 4/5 to (4v-dy)/(5v).
            let exact = ((dy as f64 * (8. * v as f64 - dy as f64)) / ((25 * v * v) as f64)) as f32;
            for (i, payload) in [original_payload, radial_payload].into_iter().enumerate() {
                let get = |q| payload(Vec2::ZERO, size, q, Affine2::IDENTITY);
                let val = get(inside);
                delta[i] += usize::from(val.focal_coefficient != exact);
                failures[i] += usize::from(
                    val.start != inside
                        || get(rim).start == rim
                        || get(Vec2::new(rim.x, rim.y.next_up())).start
                            == Vec2::new(rim.x, rim.y.next_up()),
                );
            }
            if cases.len() < 4096 {
                cases.push((size, inside, rim));
            }
        }
        println!(
            "coefficient deviations {:?} classification failures {:?}",
            delta, failures
        );
        for mode in 0..4 {
            for round in 0..24 {
                for k in 0..2 {
                    let i = (round + k) % 2;
                    let payload = [original_payload, radial_payload][i];
                    let t = Instant::now();
                    for _ in 0..16 {
                        for &(size, inside, rim) in &cases {
                            let offset = match mode {
                                0 => Vec2::ZERO,
                                1 => size * 0.25,
                                2 => inside,
                                _ => rim,
                            };
                            black_box(payload(
                                Vec2::ZERO,
                                black_box(size),
                                black_box(offset),
                                Affine2::IDENTITY,
                            ));
                        }
                    }
                    println!(
                        "CPU {} {} {} {}",
                        mode,
                        round,
                        i,
                        t.elapsed().as_nanos() as f64 / 65536.
                    );
                }
            }
        }
    }
}
