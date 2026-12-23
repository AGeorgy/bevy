//! Handle order, increments and paired edge examples.
use super::{catalogue, Draft};

// (reset, increment). The first page uses the shape-specific catalogue.
pub(super) const PAGES: &[&[(f32, f32)]] = &[
    &[],
    // translation, scale, rotation, edge spread
    &[
        (0., 1.),
        (0., 1.),
        (1., 0.05),
        (1., 0.05),
        (0., 0.05),
        (1., 0.1),
    ],
    // fill and stroke RGBA
    &[
        (1., 0.05),
        (1., 0.05),
        (1., 0.05),
        (1., 0.05),
        (0., 0.05),
        (0., 0.05),
        (0., 0.05),
        (1., 0.05),
    ],
    // stroke width, alignment, fixed
    &[(0., 1.), (1., 1.), (0., 1.)],
    // ramp, angle, center, extent, radii, interpolation, stroke, distance span
    &[
        (1., 1.),
        (0., 0.05),
        (0.5, 0.05),
        (0.5, 0.05),
        (0., 1.),
        (50., 1.),
        (30., 1.),
        (0., 1.),
        (0., 1.),
        (10., 1.),
    ],
    // Current stop RGBA, position, position units and midpoint.
    &[
        (0., 0.05),
        (0., 0.05),
        (0., 0.05),
        (1., 0.05),
        (0., 0.05),
        (1., 1.),
        (0.5, 0.05),
    ],
    // Distance ramp start
    &[(0., 1.)],
    // offset, shell, band spacing, half thickness, phase
    &[(0., 1.), (0., 1.), (12., 1.), (0., 1.), (0., 1.)],
    // wave, bend, twist, rotation
    &[
        (0., 1.),
        (40., 1.),
        (0., 0.05),
        (0., 0.001),
        (0., 0.001),
        (0., 0.05),
    ],
    // Repetition 10/11/12 add compact grid, mirrored grid and row.
    // repetition, pitch, offset, count, angle, alternating, grid radii
    &[
        (0., 1.),
        (100., 1.),
        (100., 1.),
        (0., 1.),
        (0., 1.),
        (8., 1.),
        (0., 0.05),
        (0., 1.),
        (1., 1.),
        (1., 1.),
    ],
    // ambient, disk intensity, position, radius, range, falloff, blend
    &[
        (0.25, 0.05),
        (1., 0.05),
        (0., 1.),
        (-30., 1.),
        (10., 1.),
        (100., 1.),
        (1., 1.),
        (0., 1.),
    ],
    // light RGB, blocker position and radius, softness, AO radius and strength
    &[
        (1., 0.05),
        (1., 0.05),
        (1., 0.05),
        (6., 1.),
        (3., 1.),
        (7., 1.),
        (8., 1.),
        (32., 1.),
        (0.4, 0.05),
    ],
    // glow, bloom, blur, shadow offset, softness and alpha
    &[
        (8., 1.),
        (0., 0.05),
        (8., 1.),
        (0., 0.05),
        (0., 1.),
        (4., 1.),
        (4., 1.),
        (8., 1.),
        (0., 0.05),
    ],
    // lens center, radius, feather, softness
    &[(0., 1.), (0., 1.), (40., 1.), (12., 1.), (6., 1.)],
    // grid spacing, phase, width, opacity, fog center, range and opacity
    &[
        (16., 1.),
        (16., 1.),
        (0., 1.),
        (0., 1.),
        (1., 0.1),
        (0.2, 0.05),
        (0., 1.),
        (0., 1.),
        (110., 1.),
        (0.2, 0.05),
    ],
    // texture displacement and tint
    &[
        (0., 1.),
        (0., 1.),
        (0., 1.),
        (0., 0.05),
        (0.5, 0.05),
        (0.5, 0.05),
        (0.5, 0.05),
        (1., 0.05),
    ],
    // Glow and bloom colors.
    &[(1., 0.05); 8],
    // Shadow, grid and fog RGB. The last field selects fog attenuation.
    &[
        (0., 0.05),
        (0., 0.05),
        (0., 0.05),
        (1., 0.05),
        (1., 0.05),
        (1., 0.05),
        (0., 0.05),
        (0., 0.05),
        (0., 0.05),
        (0., 1.),
    ],
    // Lighting evaluation, group count, ambient color and disk alpha.
    &[
        (0., 1.),
        (1., 1.),
        (1., 0.05),
        (1., 0.05),
        (1., 0.05),
        (1., 0.05),
        (1., 0.05),
    ],
    // Inclusive horizontal and vertical finite grid indices and Y reflection.
    &[(-2., 1.), (2., 1.), (-2., 1.), (2., 1.), (0., 1.)],
    // Cell index, translation, scale, rotation, reflection.
    &[
        (0., 1.),
        (0., 1.),
        (0., 1.),
        (0., 1.),
        (1., 0.1),
        (0., 0.05),
        (0., 1.),
    ],
    // Animated light, period, phase, amplitude and dash speed.
    &[
        (0., 1.),
        (10., 0.25),
        (0., 0.05),
        (10., 1.),
        (0., 1.),
        (0., 0.5),
    ],
    // Mask dimensions, selected pixel and its RGBA.
    &[
        (2., 1.),
        (2., 1.),
        (0., 1.),
        (0., 1.),
        (0.5, 0.05),
        (0.5, 0.05),
        (0.5, 0.05),
        (1., 0.05),
    ],
    // Seven surface effects, then lighting, occlusion and mask.
    &[(1., 1.); 10],
];

impl Draft {
    pub(crate) fn values(&self, page: usize) -> &[f32] {
        if page == 0 {
            &self.geometry
        } else {
            &self.pages[page]
        }
    }
    pub(super) fn step(&self, page: usize, field: usize) -> f32 {
        if page == 0 {
            catalogue::row(self.model)
                .unwrap()
                .fields
                .get(field)
                .map_or(1., |f| f.step)
        } else {
            PAGES[page][field].1
        }
    }
    // Every selector and continuous handle has two reproducible examples.
    // Coupled endpoints are computed from the current row, not reset values.
    pub(crate) fn limits(&self, page: usize, i: usize) -> [f32; 2] {
        let v = self.values(page);
        match (page, i) {
            (22, 0 | 1) => [v[i + 2] + 1., (v[i + 2] + 1.).max(8.)],
            (22, 2 | 3) => [0., v[i - 2] - 1.],
            (0, _) => catalogue::endpoints(self.model, i, v),
            (1, 0 | 1)
            | (7, 0 | 4)
            | (8, 0)
            | (9, 3 | 4)
            | (10, 2 | 3)
            | (11, 3 | 4)
            | (12, 5 | 6)
            | (13, 0 | 1)
            | (14, 2 | 3 | 6 | 7)
            | (15, 0..=2)
            | (20, 2 | 3)
            | (21, 3..=5) => [-40., 40.],
            (1, 2 | 3) => [-2., 2.],
            (1, 4) | (4, 1) | (8, 2 | 5) | (9, 6) | (20, 5) | (21, 2) => {
                [-core::f32::consts::PI, core::f32::consts::PI]
            }
            (4, 0 | 4) => [0., 5.],
            (3, 1) | (5, 5) | (10, 6) | (17, 9) | (18, 0) => [0., 2.],
            (4, 2 | 3) | (5, 4) => [-0.5, 1.5],
            (4, 5 | 6 | 9)
            | (8, 1)
            | (9, 1 | 2)
            | (10, 5)
            | (11, 5)
            | (13, 2)
            | (14, 8)
            | (21, 1) => [0.1, 120.],
            (4, 7) => [0., 10.],
            (6, 0) => [-32., 32.],
            (7, 2) => [(2. * v[3]).max(0.1), v[2].max(48.)],
            (7, 3) => [0., 0.5 * v[2]],
            (8, 3 | 4) => [-0.05, 0.05],
            (9, 0) => [0., 12.],
            (9, 5) | (18, 1) => [1., 16.],
            (9, 8 | 9) => [0., 3.],
            (10, 0 | 1) | (12, 1 | 3) => [0., 4.],
            (14, 0 | 1) => [v[4].max(0.1), v[4].max(60.)],
            (14, 4) => [0., v[0].min(v[1])],
            (19, 0 | 2) => [(-4_f32).min(v[i + 1]), v[i + 1]],
            (19, 1 | 3) => [v[i - 1], 4_f32.max(v[i - 1])],
            (20, 0 | 1) => [-2., 2.],
            (20, 4) => [0.1, 3.],
            (1, 5)
            | (3, 0)
            | (7, 1)
            | (10, 4)
            | (11, 6 | 7)
            | (12, 0 | 2 | 4 | 7)
            | (13, 3 | 4) => [0., 24.],
            _ => [0., 1.],
        }
    }
}
