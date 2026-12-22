use super::*;
use core::f32::consts::{PI, TAU};
/// A regular polygon's size as a vertex or edge distance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PolygonRadius {
    /// Center to vertex.
    Circumradius(Length),
    /// Center to edge.
    Apothem(Length),
}
impl Shape {
    /// Regular polygon with the first vertex along positive X.
    pub fn regular_polygon(sides: u32, radius: PolygonRadius) -> Build {
        if sides < 3 {
            return Err("A polygon needs three sides");
        }
        let r = match radius {
            PolygonRadius::Circumradius(r) => r.get(),
            PolygonRadius::Apothem(r) => r.get() / ops::cos(PI / sides as f32),
        };
        let mut v = Vec::new();
        v.try_reserve_exact(sides as usize)
            .map_err(|_| "Too many vertices")?;
        for i in 0..sides {
            v.push((Vec2::from_angle(TAU * (i as f32 / sides as f32)) * r).to_array());
        }
        Self::polygon(&v)
    }
    /// Disk retaining the region above a horizontal chord.
    pub fn cut_disk(radius: f32, chord: f32) -> Build {
        Length::try_from(radius)?;
        if chord.abs() > radius {
            return Err("Chord must intersect the disk");
        }
        if chord == radius {
            return Self::circle(radius);
        }
        if chord == -radius {
            return Self::circle(0.);
        }
        Primitive::build(Formula::CutDisk, [radius, chord, 0., 0.], [0.; 4])
    }
    /// Top-centered arc with straight tangent legs.
    pub fn horseshoe(radius: f32, sweep: f32, leg: f32, width: f32) -> Build {
        lengths(&[radius, leg, width])?;
        if !(sweep > 0. && sweep <= TAU) {
            return Err("Expected a positive sweep of at most one turn");
        }
        if sweep == TAU {
            return Self::arc(radius, width, 0., TAU);
        }
        if width == 0. {
            return Self::circle(0.);
        }
        Primitive::build(
            Formula::Horseshoe,
            [radius, sweep * 0.5, leg, width * 0.5],
            [0.; 4],
        )
    }
    /// Symmetric lens with two circular sides.
    pub fn vesica(width: f32, height: f32) -> Build {
        Length::try_from(width)?;
        Self::oriented_vesica([-width * 0.5, 0.], [width * 0.5, 0.], height)
    }
    /// Lens defined by the two tips and full thickness.
    pub fn oriented_vesica(a: [f32; 2], b: [f32; 2], thickness: f32) -> Build {
        Length::try_from(thickness)?;
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        if !a.is_finite() || !b.is_finite() || thickness > a.distance(b) {
            return Err("Expected finite tips at least one thickness apart");
        }
        if thickness == 0. {
            return Self::circle(0.);
        }
        let mid = a * 0.5 + b * 0.5;
        let axis = (b - a).normalize();
        Primitive::build(
            Formula::Vesica,
            [mid.x, mid.y, axis.x, axis.y],
            [a.distance(b) * 0.5, thickness * 0.5, 0., 0.],
        )
    }
    /// Difference between a disk and a translated cutter.
    pub fn moon(radius: f32, cutter: f32, offset: [f32; 2]) -> Build {
        lengths(&[radius, cutter])?;
        let v = Vec2::from(offset);
        if !v.is_finite() {
            return Err("Expected a finite offset");
        }
        if v.length() + radius <= cutter {
            return Self::circle(0.);
        }
        if cutter == 0. || v.length() >= radius + cutter {
            return Self::circle(radius);
        }
        Primitive::build(Formula::Moon, [radius, cutter, v.x, v.y], [0.; 4])
    }
}

pub(super) fn radial(kind: Formula, p: Vec2, v: Vec4, e: Vec4) -> f32 {
    let (a, b) = (v.x, v.y);
    match kind {
        Formula::CutDisk => {
            let half = ops::sqrt((a - b) * (a + b));
            let x = p.x.abs();
            let projected = p.normalize_or_zero() * a;
            let chord = Vec2::new(x.min(half), b).distance(Vec2::new(x, p.y));
            let d = if projected.y <= b {
                chord.min((p.length() - a).abs())
            } else {
                chord
            };
            if p.length() < a && p.y < b {
                -d
            } else {
                d
            }
        }
        Formula::Horseshoe => {
            let q = Vec2::new(p.x.abs(), -p.y);
            let dir = Vec2::new(ops::sin(b), ops::cos(b));
            let end = a * dir;
            let line = crate::distance::segment(q, end, end + v.z * Vec2::new(dir.y, -dir.x));
            let d = if ops::atan2(q.x, q.y) <= b {
                line.min((q.length() - a).abs())
            } else {
                line
            };
            d - v.w
        }
        Formula::Vesica => {
            let d = p - Vec2::new(a, b);
            let axis = Vec2::new(v.z, v.w);
            let q = Vec2::new(d.dot(axis), d.perp_dot(axis)).abs();
            let offset = (e.x - e.y) * (e.x + e.y) / (2. * e.y);
            if offset * q.x > e.x * (q.y + offset) {
                q.distance(Vec2::new(e.x, 0.))
            } else {
                (q + Vec2::Y * offset).length() - offset - e.y
            }
        }
        Formula::Moon => {
            let c = Vec2::new(v.z, v.w);
            let field = (p.length() - a).max(b - p.distance(c));
            let len = c.length();
            if len + b <= a {
                return field;
            }
            let n = c / len;
            let x = (a * a - b * b + len * len) / (2. * len);
            let y = ops::sqrt((a * a - x * x).max(0.));
            let mut d = Vec2::new(p.dot(n) - x, p.perp_dot(n).abs() - y).length();
            if (p.normalize_or_zero() * a).distance(c) >= b {
                d = d.min((p.length() - a).abs());
            }
            if (c + (p - c).normalize_or_zero() * b).length() <= a {
                d = d.min((p.distance(c) - b).abs());
            }
            if field < 0. {
                -d
            } else {
                d
            }
        }
        _ => unreachable!(),
    }
}
