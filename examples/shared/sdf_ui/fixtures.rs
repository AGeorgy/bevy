//! Version-one physical-pixel inputs, independent of the window and renderer.
use super::{Affine2, Shape, Vec2};
use core::f32::consts::{PI, TAU};
pub type Result<T> = std::result::Result<T, &'static str>;
pub const PALETTE: [[f32; 3]; 3] = [[0.85, 0.15, 0.1], [0.1, 0.55, 0.95], [0.2, 0.8, 0.4]];

#[derive(Clone, Debug, PartialEq)]
pub enum Group {
    NestedCut,
    Card,
    Painted,
    Pair {
        op: usize,
        nested: bool,
        cutoff: f32,
    },
    Panel {
        hole: f32,
    },
}
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub shape: Shape,
    pub center: Vec2,
    pub offset: Vec2,
    pub half: Vec2,
    pub angle: f32,
    pub scale: f32,
    pub width: f32,
    pub alpha: f32,
    pub group: Option<Group>,
}
impl Item {
    pub fn new(shape: Shape, half: Vec2) -> Self {
        Self {
            shape,
            half,
            center: Vec2::ZERO,
            offset: Vec2::ZERO,
            angle: 0.,
            scale: 1.,
            width: 0.,
            alpha: 1.,
            group: None,
        }
    }
    pub fn extent(&self) -> Vec2 {
        let r = Vec2::from_angle(self.angle).abs();
        self.scale * Vec2::new(r.dot(self.half), r.y * self.half.x + r.x * self.half.y)
    }
    pub fn place(&mut self, i: usize, view: Vec2, dense: bool, angle: f32) {
        let [a, b, c] = sequence(i).map(|v| (f64::from(v) / 4294967296.) as f32);
        let unit = Vec2::new(a, b);
        let center = if dense {
            view * 0.25 + 16. + unit * (view * 0.5 - 32.)
        } else {
            80. + unit * (view - 160.)
        };
        let phase = c * TAU;
        self.angle = angle;
        self.scale = 1. + 0.25 * Vec2::from_angle(self.angle).y;
        self.center =
            center + 6. * (Vec2::from_angle(self.angle + phase) - Vec2::from_angle(phase));
    }
}
pub fn theta(frame: u32) -> f32 {
    TAU * ((frame % 600) as f32 / 600.)
}
pub fn progress(frame: u32) -> f32 {
    (1. - Vec2::from_angle(theta(frame)).x) * 0.5
}
pub fn viewport([w, h]: [u32; 2]) -> Result<Vec2> {
    if w <= 160 || h <= 160 {
        return Err("Each physical dimension must exceed 160 pixels");
    }
    Ok(Vec2::new(w as f32, h as f32))
}
pub fn sequence(i: usize) -> [u32; 3] {
    let mut x = 42u32.wrapping_add(i as u32);
    let mut next = || {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        x
    };
    for _ in 0..3 {
        next();
    }
    let a = next();
    next();
    let b = next();
    next();
    [a, b, next()]
}
pub fn allocation(m: usize) -> [usize; 3] {
    let mut sizes = [6, 3, 1].map(|n| m / 10 * n + m % 10 * n / 10);
    let mut order = [0, 1, 2];
    order.sort_by_key(|&i| core::cmp::Reverse(m % 10 * [6, 3, 1][i] % 10));
    for &i in &order[..m - sizes.iter().sum::<usize>()] {
        sizes[i] += 1;
    }
    sizes
}
pub fn diameter(count: usize, i: usize) -> u32 {
    let m = count / 13 + usize::from(i % 13 < count % 13);
    let [small, medium, _] = allocation(m);
    let rank = i / 13;
    if rank < small {
        8
    } else if rank < small + medium {
        24
    } else {
        64
    }
}
pub fn template(kind: usize, d: f32) -> Result<Item> {
    let a = [-0.45, 0.];
    let b = [0.45, 0.];
    let regular = |n: usize, angle: f32, star: bool| {
        let points: Vec<_> = (0..n)
            .map(|i| {
                let r = if star && i % 2 == 1 { 0.25 } else { 0.5 };
                (Vec2::from_angle(angle + TAU * i as f32 / n as f32) * r).to_array()
            })
            .collect();
        Shape::polygon(&points)
    };
    let shape = match kind {
        0 => Shape::circle(0.5),
        1 => Shape::ellipse(0.5, 0.3),
        2 => Shape::rounded_box(1., 0.75, [0.05, 0.1, 0.15, 0.2]),
        3 => Shape::capsule([-0.3, 0.], [0.3, 0.], 0.2),
        4 => Shape::segment(a, b, 0.),
        5 => Shape::dashed(a, b, 0.15, 0.1, 0., 0.),
        6 => Shape::triangle([[0., -0.5], [0.5, 0.5], [-0.5, 0.5]]),
        7 => regular(6, 0., false),
        8 => regular(10, -0.5 * PI, true),
        9 => Shape::ring(0.5, 0.2, 0., TAU),
        10 => Shape::arc(0.45, 0.1, 0., 1.5 * PI),
        11 => Shape::pie(0.5, 0., TAU / 3.),
        12 => Shape::quadratic([-0.45, 0.25], [0., -0.5], [0.45, 0.25], 0.),
        _ => return Err("Unknown template"),
    }?;
    // The first and last painted dash intervals reach the path endpoints.
    let trace = if kind == 5 {
        Shape::segment(a, b, 0.)?
    } else {
        shape.clone()
    };
    let bounds = trace
        .geometric_bounds(Affine2::IDENTITY)
        .ok_or("Missing geometric bounds")?;
    let width = if shape.is_open() { 0.1 } else { 0. };
    let mut item = Item::new(shape, (bounds.size() + width) * 0.5);
    item.offset = -bounds.center();
    item.width = width;
    item.scale = d / (2. * item.half.max_element());
    Ok(item)
}
pub fn check(items: &[Item], count: usize, size: [u32; 2]) -> Result<()> {
    let view = viewport(size)?;
    if count == 0 || items.len() != count {
        return Err("Requested and actual counts differ");
    }
    for item in items {
        let radius = item.extent() + 1.;
        if !radius.is_finite()
            || item.scale <= 0.
            || item.half.min_element() <= 0.
            || item.alpha <= 0.
            || !item.center.cmpge(radius).all()
            || !(item.center + radius).cmple(view).all()
        {
            return Err("Invalid or clipped geometry");
        }
    }
    Ok(())
}
pub fn stress(
    count: usize,
    distribution: usize,
    animated: bool,
    size: [u32; 2],
    frame: u32,
) -> Result<Vec<Item>> {
    stress_pose(
        count,
        distribution,
        size,
        if animated { theta(frame) } else { 0. },
    )
}
pub fn stress_pose(
    count: usize,
    distribution: usize,
    size: [u32; 2],
    angle: f32,
) -> Result<Vec<Item>> {
    let view = viewport(size)?;
    if u32::try_from(count).is_err() {
        return Err("Count exceeds the UI stack index range");
    }
    if distribution > 2 || count == 0 {
        return Err("Expected a positive count and valid distribution");
    }
    let mut items = Vec::new();
    items
        .try_reserve_exact(count)
        .map_err(|_| "Count exceeds available storage")?;
    for i in 0..count {
        let mut item = template(i % 13, diameter(count, i) as f32)?;
        let normalization = item.scale;
        item.place(i, view, distribution != 0, angle);
        item.scale *= normalization;
        if distribution == 2 {
            item.alpha = 0.5;
        }
        items.push(item);
    }
    check(&items, count, size)?;
    Ok(items)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coverage {
    pub incidences: u64,
    pub occupied: u64,
}
impl Coverage {
    pub fn ratio(self) -> f64 {
        self.incidences as f64 / self.occupied as f64
    }
}

// Test the open unit pixel against the painted geometry before occlusion.
// A signed-distance ball settles the interior and exterior. Only the corner
// band needs a contour/box test. Tangencies alone have zero covered area.
pub fn overlap(items: &[Item], size: [u32; 2]) -> Result<Coverage> {
    check(items, items.len(), size)?;
    let pixels = (size[0] as usize)
        .checked_mul(size[1] as usize)
        .ok_or("Unsupported dimensions")?;
    let mut occupied = Vec::new();
    occupied
        .try_reserve_exact(pixels)
        .map_err(|_| "Coverage map exceeds available memory")?;
    occupied.resize(pixels, false);
    let mut total = Coverage {
        incidences: 0,
        occupied: 0,
    };
    for (i, item) in items.iter().enumerate() {
        let turn = Vec2::from_angle(item.angle);
        let origin = item.center + turn.rotate(item.offset * item.scale);
        let transform =
            Affine2::from_scale_angle_translation(Vec2::splat(item.scale), item.angle, origin);
        let inverse = transform.inverse();
        let stroke = item.width * 0.5;
        let distance = |p| {
            item.shape
                .distance(inverse.transform_point2(p).into())
                .map_or(f32::INFINITY, |d| (d - stroke) * item.scale)
        };
        let mut traces = Vec::new();
        let mut extrema = Vec::new();
        if i % 13 == 5 {
            for j in 0..4 {
                let x = -0.45 + 0.25 * j as f32;
                traces.extend(
                    Shape::segment([x, 0.], [x + 0.15, 0.], stroke)?
                        .traces(transform)
                        .ok_or("Missing dash contour")?,
                );
            }
        } else if i % 13 == 4 {
            traces = Shape::segment([-0.45, 0.], [0.45, 0.], stroke)?
                .traces(transform)
                .ok_or("Missing line contour")?;
        } else {
            traces = item.shape.traces(transform).ok_or("Missing contour")?;
            if i % 13 == 12 {
                // The closest point on a quadratic to a pixel side lies
                // at an endpoint, a stationary coordinate or a corner.
                let [a, b, c] = [[-0.45, 0.25], [0., -0.5], [0.45, 0.25]]
                    .map(|v| transform.transform_point2(v.into()));
                extrema.extend([a, c]);
                for axis in 0..2 {
                    let t = (a[axis] - b[axis]) / (a[axis] - 2. * b[axis] + c[axis]);
                    if t > 0. && t < 1. {
                        extrema.push(a.lerp(b, t).lerp(b.lerp(c, t), t));
                    }
                }
            }
        }
        let lo = (item.center - item.extent()).floor().as_uvec2();
        let hi = (item.center + item.extent()).ceil().as_uvec2();
        let before = total.incidences;
        for y in lo.y..hi.y {
            for x in lo.x..hi.x {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let d = distance(p);
                if d >= core::f32::consts::FRAC_1_SQRT_2 {
                    continue;
                }
                let hit = d < 0.5
                    || traces.iter().any(|t| t.maximum_distance(p) < 0.5)
                    || (!extrema.is_empty()
                        && (extrema.iter().any(|q| {
                            ((*q - p).abs() - 0.5).max(Vec2::ZERO).length() < stroke * item.scale
                        }) || [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]]
                            .iter()
                            .any(|&v| distance(p + Vec2::from(v)) < 0.)));
                if hit {
                    let slot = &mut occupied[y as usize * size[0] as usize + x as usize];
                    total.occupied += u64::from(!*slot);
                    *slot = true;
                    total.incidences += 1;
                }
            }
        }
        if before == total.incidences {
            return Err("Primitive has no covered pixels");
        }
    }
    Ok(total)
}
