//! Stateless showcase replay. No interactive entities or camera state are reused.
use super::{fixtures::*, Shape, Vec2};
pub fn scene(id: &str, size: [u32; 2], frame: u32) -> Result<Vec<Item>> {
    if id == "lod-10000" {
        return complex_scene(size, zoom(f64::from(frame) / 60.));
    }
    scene_at(id, size, progress(frame))
}
pub fn scene_at(id: &str, size: [u32; 2], u: f32) -> Result<Vec<Item>> {
    if matches!(id, "cards-half" | "cards-full") {
        if size != [1920, 1080] {
            return Err("Fixed composition screen requires Full HD");
        }
        return Ok((0..100)
            .map(|i| {
                let mut item = Item::new(Shape::circle(1.).unwrap(), Vec2::splat(44.));
                item.center = Vec2::new(96. + (i % 10) as f32 * 192., 54. + (i / 10) as f32 * 108.);
                item.scale = if id == "cards-half" { 0.5 } else { 1. };
                item.group = Some(Group::Card);
                item
            })
            .collect());
    }
    if id == "lod" {
        return detail_scene(size, u);
    }
    if !matches!(id, "scroll" | "zoom" | "radius" | "smooth") {
        return Err("Unknown showcase script");
    }
    let view = viewport(size)?;
    let cell = view / Vec2::new(13., 12.);
    let d = 0.7 * cell.min_element();

    let mut items = Vec::with_capacity(146);
    for i in 0..146 {
        let mut item = if i < 130 {
            let mut item = template(i % 13, d)?;
            if id == "radius" && i % 13 == 2 {
                item.shape = Shape::rounded_box(1., 0.75, [0.05 + 0.25 * u, 0.1, 0.15, 0.2])?;
            }
            item
        } else {
            let mut item = Item::new(Shape::circle(0.3 * d)?, Vec2::splat(0.5 * d));
            let op = (i - 130) / 2;
            let nested = i % 2 == 1;
            let cutoff = if op < 4 {
                0.
            } else if nested && id == "smooth" {
                (0.08 + 0.12 * u) * d
            } else {
                0.08 * d
            };
            item.group = Some(Group::Pair {
                op: op % 4,
                nested,
                cutoff,
            });
            item
        };
        item.center = cell * (Vec2::new((i % 13) as f32, (i / 13) as f32) + 0.5);
        if id == "scroll" {
            item.center.y -= 0.25 * view.y * u;
        }
        if id == "zoom" {
            item.center = view * 0.5 + (item.center - view * 0.5) * (1. + 3. * u);
            item.scale *= 1. + 3. * u;
        }
        items.push(item);
    }
    Ok(items)
}

// Each row includes a translucent coincident pair, two tiny disks with
// opposite pixel alignment and a quarter-pixel line at a sample center.
fn detail_scene(size: [u32; 2], u: f32) -> Result<Vec<Item>> {
    let cell = viewport(size)? / Vec2::new(7., 12.);
    let mut list = Vec::new();
    for row in 0..12 {
        let scale = 0.6 + 1.4 * u;
        for (i, r) in [30., 11., 4., 1.5, 1.5, 0.08, 0.08, 1.]
            .into_iter()
            .enumerate()
        {
            let col = if i >= 4 { i - 1 } else { i };
            let mut item = Item::new(
                match i {
                    1 => Shape::rectangle(20., 12.)?,
                    7 => Shape::segment([-9., 0.], [9., 0.], 0.)?,
                    _ => Shape::circle(r)?,
                },
                Vec2::splat(r),
            );
            item.center = (cell * Vec2::new(col as f32 + 0.5, row as f32 + 0.5)).round();
            if i >= 6 {
                item.center += 0.5;
            }
            item.scale = scale;
            if matches!(i, 3 | 4) {
                item.alpha = if i == 3 { 0.65 } else { 0.45 };
            }
            if i == 7 {
                item.width = 0.25;
                item.scale = 1.;
            }
            list.push(item);
        }
    }
    Ok(list)
}

/// One zoom cycle per short measurement, independent of completed frame count.
pub fn zoom(t: f64) -> f32 {
    1.2 - 0.45 * Vec2::from_angle(core::f32::consts::TAU * (t.rem_euclid(3.) / 3.) as f32).x
}

fn complex_scene(size: [u32; 2], scale: f32) -> Result<Vec<Item>> {
    let cell = viewport(size)? / 100.;
    if cell.min_element() < 10. {
        return Err("LOD grid requires at least 1000 pixels per axis");
    }
    let mut list = Vec::with_capacity(10_000);
    // Concave star and beveled polygon with exact straight-edge subdivisions.
    let star = [
        [-4., 0.],
        [-1., -1.],
        [0., -4.],
        [1., -1.],
        [4., 0.],
        [1., 1.],
        [0., 4.],
        [-1., 1.],
    ];
    let oct = [
        [-4., -2.],
        [-2., -4.],
        [2., -4.],
        [4., -2.],
        [4., 2.],
        [2., 4.],
        [-2., 4.],
        [-4., 2.],
    ];
    let subdivide = |p: [[f32; 2]; 8]| {
        let mut v = Vec::new();
        for j in 0..8 {
            let a = Vec2::from(p[j]);
            let b = Vec2::from(p[(j + 1) % 8]);
            v.push(p[j]);
            v.push(((a + b) * 0.5).to_array());
        }
        Shape::polygon(&v)
    };
    let shapes = [
        Shape::circle(5.)?,
        subdivide(star)?,
        Shape::quadratic([-4., 1.], [0., -4.], [4., 1.], 0.)?,
        Shape::circle(4.)?,
        Shape::circle(2.)?,
        Shape::rectangle(8., 6.)?,
        subdivide(oct)?,
        Shape::polyline(
            &[
                [-4., 1.],
                [-3., 0.],
                [-2., -1.],
                [0., 0.],
                [2., 1.],
                [3., 0.],
                [4., -1.],
            ],
            0.,
        )?,
    ];
    for i in 0..10_000 {
        let k = i % 5;
        let mut item = Item::new(
            shapes[if k < 3 && (i / 5) % 2 == 1 { k + 5 } else { k }].clone(),
            Vec2::splat(5.),
        );
        item.center = cell * (Vec2::new((i % 100) as f32, (i / 100) as f32) + 0.5);
        item.scale = scale;
        match k {
            2 => item.width = 0.8,
            3 => item.group = Some(Group::NestedCut),
            4 => item.group = Some(Group::Painted),
            _ => {}
        }
        list.push(item);
    }
    Ok(list)
}
