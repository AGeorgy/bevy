//! Primary edit for each base example. Each value is in logical pixels.
use super::Shape;
use core::f32::consts::{PI, TAU};

pub const COUNT: usize = 13;

pub struct Gallery {
    pub values: [f32; COUNT],
    pub field: Field,
    // Width in local or physical pixels, rotation in degrees, opacity, AA in pixels.
    style: [[f32; 4]; COUNT],
    pub fixed: [bool; COUNT],
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            values: [
                36., 46., 32., 18., 30., 17., 39., 16., 20., 12., 16., 40., 55.,
            ],
            field: Field::Geometry,
            style: core::array::from_fn(|i| {
                [if matches!(i, 4 | 5 | 12) { 8. } else { 2. }, 0., 1., 1.]
            }),
            fixed: [false; COUNT],
        }
    }
}
impl Gallery {
    pub fn shape(&self, i: usize, phase: f32) -> Result<Shape, &'static str> {
        let v = self.values[i];
        match i {
            0 => Shape::circle(v),
            1 => Shape::ellipse(v, 25.),
            2 => Shape::rounded_box(88., 70., [v, 6., 26., 10.]),
            3 => Shape::capsule([-25., 12.], [25., -12.], v),
            4 => Shape::segment([-42., v], [42., -v], 0.),
            5 => Shape::dashed([-50., 14.], [50., -14.], v, 14., phase, 0.),
            6 => Shape::triangle([[-43., 31.], [6., -v], [41., 31.]]),
            7 => Shape::polygon(&[
                [-40., -32.],
                [40., -32.],
                [v, 0.],
                [40., 32.],
                [-40., 32.],
                [-24., 0.],
            ]),
            8 => Shape::star(5, 44., v),
            9 => Shape::ring(40., v, 0., TAU),
            10 => Shape::arc(33., v, 0.15 * PI, 1.45 * PI),
            11 => Shape::pie(v, -0.25 * PI, 1.5 * PI),
            12 => Shape::quadratic([-42., 24.], [-3., -v], [42., 12.], 0.),
            _ => Err("Unknown gallery entry"),
        }
    }
    pub fn try_set(&mut self, i: usize, value: f32) {
        let previous = self.values[i];
        self.values[i] = value;
        if self.shape(i, 0.).is_err() {
            self.values[i] = previous;
        }
    }
    pub fn reset(&mut self, i: usize) {
        self.values[i] = Self::default().values[i];
        self.fixed[i] = false;
        self.style[i] = Self::default().style[i];
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Field {
    Geometry,
    Width,
    Rotation,
    Opacity,
    Spread,
}
pub const FIELDS: [Field; 5] = [
    Field::Geometry,
    Field::Width,
    Field::Rotation,
    Field::Opacity,
    Field::Spread,
];

impl Gallery {
    pub fn edit(&mut self, i: usize, field: Field, delta: f32) {
        let v = self.value(i, field) + delta;
        if !v.is_finite() {
            return;
        }
        match field {
            Field::Geometry => self.try_set(i, v.max(0.)),
            Field::Width => self.style[i][0] = v.max(0.),
            Field::Rotation => self.style[i][1] = v % 360.,
            Field::Opacity => self.style[i][2] = v.clamp(0., 1.),
            Field::Spread => self.style[i][3] = v.max(0.),
        }
    }
    pub fn value(&self, i: usize, field: Field) -> f32 {
        match field {
            Field::Geometry => self.values[i],
            Field::Width => self.style[i][0],
            Field::Rotation => self.style[i][1],
            Field::Opacity => self.style[i][2],
            Field::Spread => self.style[i][3],
        }
    }
}
