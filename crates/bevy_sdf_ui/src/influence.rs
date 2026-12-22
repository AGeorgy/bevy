//! Inspection only. Bounds here never reject rendering work.
use crate::{SdfAntialias, SdfEffects, SdfStroke, StrokeAlignment, StrokeWidth};
use bevy_math::{Affine2, Rect, Vec2};
/// Finite geometric and conservative paint extents in target pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Influence {
    /// Before paint.
    pub geometry: Rect,
    /// After stroke, AA, surface effects and displaced shadow.
    pub painted: Rect,
}
impl Influence {
    /// Compute the influence of one unmodified shape.
    pub fn new(
        geometry: Rect,
        t: Affine2,
        aa: SdfAntialias,
        stroke: Option<SdfStroke>,
        fx: Option<SdfEffects>,
    ) -> Self {
        let m = t.matrix2;
        let scale = Vec2::new(m.row(0).length(), m.row(1).length());
        let mut margin = Vec2::splat(aa.0.get() * 0.5);
        if let Some(s) = stroke {
            let width = match s.width {
                StrokeWidth::Scaled(w) => scale * w.get(),
                StrokeWidth::Fixed(w) => Vec2::splat(w.get()),
            };
            margin += width
                * match s.alignment {
                    StrokeAlignment::Inner => 0.,
                    StrokeAlignment::Center => 0.5,
                    StrokeAlignment::Outer => 1.,
                };
        }
        let base = Rect {
            min: geometry.min - margin,
            max: geometry.max + margin,
        };
        let mut painted = base;
        if let Some(f) = fx {
            let radius = f
                .blur
                .get()
                .max(f.lens.map_or(0., |s| s.softness.get()))
                .max(f.glow.map_or(0., |s| s.radius.get()))
                .max(f.bloom.map_or(0., |s| s.radius.get()));
            let halo = (m.x_axis.abs() + m.y_axis.abs()) * radius;
            painted.min -= halo;
            painted.max += halo;
            if let Some(shadow) = f.shadow {
                let shift = m * Vec2::from(shadow.offset());
                let soft = scale * shadow.softness.get();
                painted.min = painted.min.min(base.min + shift - soft);
                painted.max = painted.max.max(base.max + shift + soft);
            }
        }
        Self { geometry, painted }
    }
}
