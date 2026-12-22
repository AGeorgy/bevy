pub fn matches(actual: &[f32], expected: &[f32], tolerance: f32) -> bool {
    !actual.is_empty()
        && actual.len() == expected.len()
        && tolerance.is_finite()
        && actual
            .iter()
            .zip(expected)
            .all(|(a, b)| a.is_finite() && b.is_finite() && (a - b).abs() <= tolerance)
}

#[derive(Clone, Debug)]
pub struct Frame<'a> {
    pub case: &'a str,
    pub size: [u32; 2],
    pub index: u32,
    pub samples: Vec<Probe>,
}
#[derive(Clone, Copy, Debug)]
pub struct Probe {
    pub pixel: [u32; 2],
    pub distance: f32,
    pub coverage: f32,
    pub color: [f32; 4],
    pub gradient: Option<[f32; 2]>,
}
pub fn compare(actual: &[Frame], expected: &[Frame]) -> bool {
    !expected.is_empty()
        && actual.len() == expected.len()
        && actual.iter().zip(expected).all(|(a, b)| {
            !b.case.is_empty()
                && a.case == b.case
                && a.size == b.size
                && a.index == b.index
                && !b.samples.is_empty()
                && a.samples.len() == b.samples.len()
                && a.samples.iter().zip(&b.samples).all(|(x, y)| {
                    let band = if y.distance.abs() <= 1. { 0.05 } else { 0. };
                    x.pixel == y.pixel
                        && x.pixel[0] < b.size[0]
                        && x.pixel[1] < b.size[1]
                        && (x.distance - y.distance).abs() <= 0.01
                        && (0.0..=1.0).contains(&x.coverage)
                        && (0.0..=1.0).contains(&y.coverage)
                        && (x.coverage - y.coverage).abs() <= band
                        && matches(&x.color, &y.color, 1. / 255.)
                        && match (x.gradient, y.gradient) {
                            (None, None) => true,
                            (Some(u), Some(v)) => {
                                matches(&u, &v, 0.001)
                                    && (bevy_math::Vec2::from(u).length()
                                        - bevy_math::Vec2::from(v).length())
                                    .abs()
                                        <= 0.001
                            }
                            _ => false,
                        }
                })
        })
}
