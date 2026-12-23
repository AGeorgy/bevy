//! Single-view experiments are opt-in. The normal renderer has no selector.
use bevy_ecs::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Mode {
    #[default]
    Untuned,
    Grid,
    Tree,
    Bounds,
}
impl Mode {
    fn label(self) -> &'static str {
        match self {
            Self::Untuned => "untuned",
            Self::Grid => "o02-grid",
            Self::Tree => "o02-tree",
            Self::Bounds => "o03-bounds",
        }
    }
}

/// A diagnostic selector for a single isolated render world.
#[derive(Resource, Default, Debug)]
pub struct Experiment {
    requested: Mode,
    actual: Mode,
    rejected: usize,
    limits: Vec<Option<Rect>>,
    bounded: usize,
}
impl Experiment {
    /// Start with the control until the requested implementation runs.
    pub fn select(name: &str) -> Result<Self, &'static str> {
        let requested = match name {
            "untuned" => Mode::Untuned,
            "o02-grid" => Mode::Grid,
            "o02-tree" => Mode::Tree,
            "o03-bounds" => Mode::Bounds,
            _ => return Err("Expected untuned, o02-grid, o02-tree or o03-bounds"),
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
    /// Entries with a nontrivial coverage guard, separate from CPU rejections.
    pub fn bounded(&self) -> usize {
        self.bounded
    }
    pub(crate) fn limits(&self) -> Option<&[Option<Rect>]> {
        (self.actual == Mode::Bounds && self.bounded > 0).then_some(&self.limits)
    }
    /// Distinguish active guards from viewport-wide fallback.
    pub fn engaged(&self) -> bool {
        self.fallback().is_none() && (self.rejected > 0 || self.bounded > 0)
    }
}

mod bounds;
mod viewport;
use crate::extract::{Item, Leaf};
use bevy_math::{Rect, Vec2};
use bevy_sdf::Shape;

impl Experiment {
    pub(crate) fn begin(&mut self) {
        self.actual = Mode::Untuned;
        self.rejected = 0;
        self.limits.clear();
        self.bounded = 0;
    }
    pub(crate) fn filter(&mut self, leaves: &mut Vec<Leaf>, size: Vec2) {
        let index = match self.requested {
            Mode::Untuned => return,
            Mode::Bounds => {
                self.actual = Mode::Bounds;
                self.limits = leaves.iter().map(|leaf| guard(leaf, size)).collect();
                self.bounded = self.limits.iter().flatten().count();
                return;
            }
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

// Do not truncate operands, even of finite smooth joins. Their distance and
// paint ownership can still affect a parent far beyond their own silhouette.
fn guard(leaf: &Leaf, size: Vec2) -> Option<Rect> {
    use bounds::{Query, Support};
    let Item::Shape(shape) = &leaf.geometry else {
        return None;
    };
    if leaf.mask.is_some()
        || leaf.copies.is_some()
        || leaf.decoration.is_some()
        || leaf.probe.is_some()
        || leaf.lighting.is_some()
        || leaf.occlusion.is_some()
    {
        return None;
    }
    let query = if leaf.operand || !matches!(leaf.inspection, bevy_sdf_ui::SdfInspection::Paint) {
        Query::Exact
    } else {
        Query::Coverage
    };
    let edits = leaf
        .edits
        .as_ref()
        .map_or(&[][..], |edits| edits.0.as_slice());
    let mut support = Support::new(shape, leaf.inverse.inverse(), edits)?;
    support.stroke = leaf.stroke;
    support.aa = leaf.aa;
    support.effects = leaf.effects;
    let mut r = support.extent(query)?;
    for clip in leaf.clips.rects()? {
        r = bounds::clip(r, clip.rect, clip.world_to_clip_local);
    }
    if r.min.cmple(Vec2::splat(0.5)).all() && r.max.cmpge(size - 0.5).all() {
        return None;
    }
    Some(Rect {
        min: r.min + leaf.origin,
        max: r.max + leaf.origin,
    })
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
    fn coverage_guards_do_not_reject_operands_or_count_as_removed_entries() {
        let mut selection = Experiment::select("o03-bounds").unwrap();
        let mut leaves: Vec<_> = (0..5).map(offscreen).collect();
        leaves[0].origin = Vec2::new(200., 120.);
        leaves[1].operand = true;
        leaves[2].inspection = bevy_sdf_ui::SdfInspection::Distance;
        leaves[3].effects = Some(bevy_sdf_ui::SdfEffects {
            blur: 4_f32.try_into().unwrap(),
            ..Default::default()
        });
        leaves[4].edits = Some(bevy_sdf_ui::SdfModifiers(vec![
            bevy_sdf::modifiers::Modifier::grid([10.; 2], [0.; 2]).unwrap(),
        ]));
        selection.filter(&mut leaves, Vec2::splat(128.));
        assert_eq!(selection.bounded(), 1);
        assert!(selection.limits().unwrap()[0]
            .unwrap()
            .contains(Vec2::new(192., 130.)));
        assert_eq!(selection.rejected(), 0);
        assert_eq!(leaves.len(), 5);
        selection.begin();
        assert!(selection.limits().is_none());
        assert!(!selection.engaged());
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
