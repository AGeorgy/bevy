//! Map destination pixel centers back to a retained view of the same world.
//! Only flat circles on exact power-of-two scales enter this comparison.
use bevy_ecs::entity::Entity;
use bevy_math::{URect, UVec2, Vec2, Vec4};
use bevy_sdf_ui::SdfFill;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Policy {
    Shift,
    Resample,
    World,
}

#[derive(PartialEq)]
pub(crate) struct Disc {
    pub entity: Entity,
    pub center: Vec2,
    pub radius: f32,
    pub opacity: f32,
    pub fill: Option<SdfFill>,
}
#[derive(PartialEq)]
pub(crate) struct Frame {
    pub scale: f32,
    pub discs: Vec<Disc>,
}

impl Frame {
    // A temporary image cannot seed another transform or enter the world
    // cache. Keep its identity only to tag a settled regeneration.
    pub(crate) fn retain_for(&self, next: &Self, temporary: bool) -> bool {
        !temporary || self == next
    }

    fn mapping(&self, source: &Self) -> Option<Vec4> {
        let scale = source.scale / self.scale;
        let delta = source.discs.first()?.center - self.discs.first()?.center * scale;
        (self.discs.len() == source.discs.len()
            && self.discs.iter().zip(&source.discs).all(|(a, b)| {
                a.entity == b.entity
                    && a.center * scale + delta == b.center
                    && a.radius == b.radius
                    && a.opacity == b.opacity
                    && a.fill == b.fill
            }))
        .then(|| Vec4::new(delta.x, delta.y, scale, 0.))
    }
}
pub(crate) struct Plan {
    pub regions: Vec<URect>,
    pub mapping: Option<Vec4>,
    pub other: bool,
    pub counts: [usize; 6],
}

pub(crate) fn plan(
    size: UVec2,
    policy: Policy,
    now: &Frame,
    old: Option<&Frame>,
    other: Option<&Frame>,
    temporary: bool,
) -> Plan {
    let pixels = size.x as usize * size.y as usize;
    let full = |settled| Plan {
        regions: vec![URect {
            min: UVec2::ZERO,
            max: size,
        }],
        mapping: None,
        other: false,
        counts: [0, pixels, 0, 0, settled, 0],
    };
    let Some(old) = old else { return full(0) };
    if old == now {
        return if temporary {
            full(pixels)
        } else {
            Plan {
                regions: Vec::new(),
                mapping: None,
                other: false,
                counts: [pixels, 0, 0, 0, 0, 0],
            }
        };
    }
    let alternate = other
        .filter(|o| policy == Policy::World && o.scale == now.scale && old.scale != now.scale)
        .and_then(|o| now.mapping(o));
    let Some(map) = alternate.or_else(|| now.mapping(old)) else {
        return full(0);
    };
    let shift = map.truncate().truncate();
    let exact = map.z == 1. && shift == shift.round();
    let mut regions = Vec::new();
    if exact {
        // Four disjoint strips around the destination overlap.
        let min = (-shift).clamp(Vec2::ZERO, size.as_vec2()).as_uvec2();
        let max = (size.as_vec2() - shift)
            .clamp(Vec2::ZERO, size.as_vec2())
            .as_uvec2();
        if min.x >= max.x || min.y >= max.y {
            return full(0);
        }
        regions.extend(
            [
                URect::new(0, 0, size.x, min.y),
                URect::new(0, max.y, size.x, size.y),
                URect::new(0, min.y, min.x, max.y),
                URect::new(max.x, min.y, size.x, max.y),
            ]
            .into_iter()
            .filter(|r| !r.is_empty()),
        );
    } else if policy == Policy::Shift {
        return full(0);
    } else {
        // A bilinear footprint spans <2 source pixels. Allow another two
        // for the AA band and roundoff. Reject an entire tile if a contour
        // can enter this margin, so even subpixel holes stay analytic.
        let margin = 4.0_f32.max(4. / map.z);
        for y in (0..size.y).step_by(32) {
            let mut start = None;
            let bottom = (y + 32).min(size.y);
            for x in (0..size.x).step_by(32) {
                let min = Vec2::new(x as f32, y as f32);
                let max = Vec2::new((x + 32).min(size.x) as f32, bottom as f32);
                let center = (min + max) * 0.5;
                let bound = (max - min).length() * 0.5 + margin;
                let safe = (min * map.z + shift).min_element() >= 1.
                    && (size.as_vec2() - (max * map.z + shift)).min_element() >= 1.
                    && now
                        .discs
                        .iter()
                        .all(|d| (d.center.distance(center) - d.radius * now.scale).abs() > bound);
                if !safe {
                    start.get_or_insert(x);
                } else if let Some(first) = start.take() {
                    regions.push(URect::new(first, y, x, bottom));
                }
            }
            if let Some(first) = start {
                regions.push(URect::new(first, y, size.x, bottom));
            }
        }
    }
    let fresh = regions
        .iter()
        .map(|r| r.width() as usize * r.height() as usize)
        .sum();
    let saved = pixels - fresh;
    if saved == 0 {
        return full(0);
    }
    let other = alternate.is_some();
    Plan {
        regions,
        mapping: Some(map),
        other,
        counts: [
            saved,
            fresh,
            if exact && shift != Vec2::ZERO {
                saved
            } else {
                0
            },
            if exact { 0 } else { saved },
            0,
            if other { saved } else { 0 },
        ],
    }
}
