//! Single-view experiments are opt-in. The normal renderer has no selector.
use bevy_ecs::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Mode {
    #[default]
    Untuned,
    Grid,
    Tree,
}
impl Mode {
    fn label(self) -> &'static str {
        match self {
            Self::Untuned => "untuned",
            Self::Grid => "o02-grid",
            Self::Tree => "o02-tree",
        }
    }
}

/// A diagnostic selector for a single isolated render world.
#[derive(Resource, Default, Debug)]
pub struct Experiment {
    requested: Mode,
    actual: Mode,
    rejected: usize,
}
impl Experiment {
    /// Start with the control until the requested implementation runs.
    pub fn select(name: &str) -> Result<Self, &'static str> {
        let requested = match name {
            "untuned" => Mode::Untuned,
            "o02-grid" => Mode::Grid,
            "o02-tree" => Mode::Tree,
            _ => return Err("Expected untuned, o02-grid or o02-tree"),
        };
        Ok(Self {
            requested,
            ..Self::default()
        })
    }
    /// Clear the selection and counters before the next extraction.
    pub fn restore(&mut self) {
        *self = Self::default();
    }
    /// Name supplied by the experiment runner.
    pub fn requested(&self) -> &'static str {
        self.requested.label()
    }
    /// Executed implementation for this scene.
    pub fn actual(&self) -> &'static str {
        self.actual.label()
    }
    /// Missing support never counts as engagement.
    pub fn fallback(&self) -> Option<&'static str> {
        (self.requested != self.actual).then_some("No compatible single view")
    }
    /// Top-level entries proven outside the viewport.
    pub fn rejected(&self) -> usize {
        self.rejected
    }
    /// Require actual saved work for an activation claim.
    pub fn engaged(&self) -> bool {
        self.fallback().is_none() && self.rejected > 0
    }
}

mod viewport;
use crate::extract::{Item, Leaf};
use bevy_math::{Rect, Vec2};
use bevy_sdf::Shape;

impl Experiment {
    pub(crate) fn begin(&mut self) {
        self.actual = Mode::Untuned;
        self.rejected = 0;
    }
    pub(crate) fn filter(&mut self, leaves: &mut Vec<Leaf>, size: Vec2) {
        let index = match self.requested {
            Mode::Untuned => return,
            Mode::Grid => viewport::Index::Grid,
            Mode::Tree => viewport::Index::Tree,
        };
        let bounds: Vec<_> = leaves.iter().map(coverage).collect();
        let mask = viewport::candidates(
            index,
            &bounds,
            Rect {
                min: Vec2::ZERO,
                max: size,
            },
        );
        let mut decisions = mask.into_iter();
        let before = leaves.len();
        leaves.retain(|_| decisions.next().unwrap());
        self.rejected = before - leaves.len();
        self.actual = self.requested;
    }
}

// Restrict initial rejection to independently painted, unmodified contours.
// Preserve whole expression streams and all appearance with nonlocal support.
fn coverage(leaf: &Leaf) -> Option<Rect> {
    if leaf.operand
        || leaf.effects.is_some()
        || leaf.lighting.is_some()
        || leaf.mask.is_some()
        || leaf.edits.is_some()
        || leaf.copies.is_some()
        || leaf.decoration.is_some()
        || leaf.probe.is_some()
        || leaf.occlusion.is_some()
        || !matches!(leaf.inspection, bevy_sdf_ui::SdfInspection::Paint)
    {
        return None;
    }
    let Item::Shape(shape) = &leaf.geometry else {
        return None;
    };
    if !matches!(
        shape,
        Shape::Circle(_)
            | Shape::Rectangle(..)
            | Shape::RoundedBox(_)
            | Shape::Ellipse(..)
            | Shape::Polygon(_)
    ) {
        return None;
    }
    let t = leaf.inverse.inverse();
    let m = t.matrix2;
    let scale = m.x_axis.length();
    // General shear and anisotropic distance ramps require wider bounds.
    if !t.is_finite()
        || !(1e-4..=1e4).contains(&scale)
        || (scale - m.y_axis.length()).abs() > scale * 1e-5
        || m.x_axis.dot(m.y_axis).abs() > scale * scale * 1e-5
    {
        return None;
    }
    let bounds = shape.geometric_bounds(t)?;
    let width = leaf.stroke.map_or(0., |stroke| match stroke.width {
        bevy_sdf_ui::StrokeWidth::Scaled(w) => scale * w.get(),
        bevy_sdf_ui::StrokeWidth::Fixed(w) => w.get(),
    });
    let margin = 2. + 2. * (width + leaf.aa.0.get());
    Some(bounds.inflate(margin))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_sdf_ui::{SdfStroke, StrokeWidth};

    fn offscreen(stack: u32) -> Leaf {
        Leaf {
            stack,
            decoration: None,
            copies: None,
            probe: None,
            inspection: Default::default(),
            size: Vec2::splat(4.),
            mask: None,
            edits: None,
            gradients: None,
            occlusion: None,
            mode: Default::default(),
            lighting: None,
            effects: None,
            layers: vec![],
            inverse: bevy_math::Affine2::from_translation(Vec2::new(8., -10.)),
            origin: Vec2::ZERO,
            geometry: Item::Shape(Shape::circle(2.).unwrap()),
            operand: false,
            hard_paint: false,
            approximate: false,
            opacity: 1.,
            fill: Some(Default::default()),
            stroke: None,
            aa: Default::default(),
            clips: Default::default(),
        }
    }

    #[test]
    fn only_proven_exclusions_are_counted_and_restoration_is_clean() {
        for name in ["o02-tree", "o02-grid"] {
            let mut experiment = Experiment::select(name).unwrap();
            let mut leaves: Vec<_> = (0..4).map(offscreen).collect();
            leaves[1].stroke = Some(SdfStroke {
                width: StrokeWidth::Scaled(16f32.try_into().unwrap()),
                ..Default::default()
            });
            leaves[2].effects = Some(Default::default());
            leaves[3].operand = true;
            experiment.filter(&mut leaves, Vec2::splat(128.));
            assert_eq!(
                leaves.iter().map(|l| l.stack).collect::<Vec<_>>(),
                [1, 2, 3]
            );
            assert_eq!(experiment.actual(), name);
            assert!(experiment.engaged());
            assert_eq!(experiment.rejected(), 1);
            experiment.begin();
            assert!(experiment.fallback().is_some());
            assert_eq!(experiment.rejected(), 0);
            experiment.restore();
            let mut fresh = vec![offscreen(0)];
            experiment.filter(&mut fresh, Vec2::splat(128.));
            assert_eq!(fresh.len(), 1);
            assert!(!experiment.engaged());
        }
    }
}
