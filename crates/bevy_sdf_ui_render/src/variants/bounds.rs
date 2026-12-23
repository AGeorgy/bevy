//! Support in physical viewport coordinates. None always keeps full evaluation.
use bevy_math::{Affine2, Rect, Vec2};
use bevy_sdf::{
    modifiers::{Modifier, Operation},
    PathKind, Shape,
};
use bevy_sdf_ui::{SdfAntialias, SdfEffects, SdfStroke, StrokeWidth};

pub(super) enum Query {
    Exact,
    /// Finite extra reach in target pixels, including any known blend support.
    Range(f32),
    Coverage,
}

pub(super) struct Support {
    geometry: Rect,
    transform: Affine2,
    slope: f32,
    pub(super) stroke: Option<SdfStroke>,
    pub(super) effects: Option<SdfEffects>,
    pub(super) aa: SdfAntialias,
}

fn finite(r: Rect) -> Option<Rect> {
    (r.min.is_finite() && r.max.is_finite() && r.min.cmple(r.max).all()).then_some(r)
}

impl Support {
    pub(super) fn new(shape: &Shape, transform: Affine2, edits: &[Modifier]) -> Option<Self> {
        let inverse = transform.inverse();
        if !transform.is_finite() || !inverse.is_finite() {
            return None;
        }
        let m = inverse.matrix2;
        // A unit step in either screen direction changes a Euclidean distance
        // by at most the length of the corresponding inverse-transform column.
        let mut slope = (m.x_axis.length_squared() + m.y_axis.length_squared())
            .sqrt()
            .max(1e-6);
        for edit in edits {
            let (op, v) = edit.parameters();
            match op {
                Operation::Wave => slope *= 1. + core::f32::consts::TAU * v.x.abs() / v.y,
                Operation::Offset | Operation::Shell => {}
                _ => return None,
            }
        }
        // Gaps cannot extend the endpoints of the continuous stroke.
        let line;
        let shape = if let Shape::Path(path) = shape
            && matches!(path.kind(), PathKind::Dashed(..))
        {
            let [a, b] = path.endpoints();
            line = Shape::segment(a.into(), b.into(), path.radius()).ok()?;
            &line
        } else {
            shape
        };
        let geometry = finite(shape.modified_bounds(transform, edits)?)?;
        Some(Self {
            geometry,
            transform,
            slope,
            stroke: None,
            effects: None,
            aa: Default::default(),
        })
    }

    pub(super) fn extent(&self, query: Query) -> Option<Rect> {
        match query {
            Query::Range(r) if r >= 0. && r.is_finite() => finite(self.geometry.inflate(r)),
            Query::Exact | Query::Range(_) => None,
            Query::Coverage => {
                let m = self.transform.matrix2;
                let scale = Vec2::new(m.row(0).length(), m.row(1).length());
                let mut local = self.slope * self.aa.0.get() * 0.5;
                if let Some(stroke) = self.stroke {
                    // Fixed strokes may use d / slope or exact world distance.
                    local += match stroke.width {
                        StrokeWidth::Scaled(w) => w.get(),
                        StrokeWidth::Fixed(w) => w.get() * self.slope,
                    };
                }
                if let Some(f) = self.effects {
                    // A filtered source has a different clip and tap footprint.
                    if f.blur.get() > 0. || f.bloom.is_some() || f.lens.is_some() {
                        return None;
                    }
                    local += f.glow.map_or(0., |h| h.radius.get());
                }
                let mut margin = scale * local;
                if let Some(shadow) = self.effects.and_then(|f| f.shadow) {
                    margin +=
                        (m * Vec2::from(shadow.offset())).abs() + scale * shadow.softness.get();
                }
                // Neighboring lanes must still compute d for dpdx/dpdy at an edge.
                let guard = self.extent(Query::Range(2.))?;
                finite(Rect {
                    min: guard.min - margin,
                    max: guard.max + margin,
                })
            }
        }
    }
}

/// Intersect the finished paint with a projected clip. Keep the two-pixel
/// derivative guard even where a clip cuts through a shape's interior.
pub(super) fn clip(painted: Rect, rect: Rect, world_to_local: Affine2) -> Rect {
    let t = world_to_local.inverse();
    if !t.is_finite() || finite(rect).is_none() {
        return painted;
    }
    let center = t.transform_point2(rect.center());
    let half = rect.size() * 0.5;
    let reach = t.matrix2.x_axis.abs() * half.x + t.matrix2.y_axis.abs() * half.y + 2.;
    let Some(bounds) = finite(Rect {
        min: center - reach,
        max: center + reach,
    }) else {
        return painted;
    };
    painted.intersect(bounds)
}
