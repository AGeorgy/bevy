//! Per-view style storage. Offset zero is the absent style for every channel.
use crate::extract::Leaf;
use bevy_color::{ColorToComponents, Hsla, Hsva, Okhsla, Oklaba, Oklcha, Srgba};
use bevy_math::{ops, UVec4, Vec2, Vec4};
use bevy_sdf_ui::{Extent, Falloff, LightBlend, Ramp, SdfFill, SdfGradient};
use bevy_ui::InterpolationColorSpace as Space;
use core::f32::consts::TAU;

fn color(c: SdfFill, space: Space) -> Vec4 {
    let c = c.color();
    let mut value = match space {
        Space::LinearRgba => c.to_f32_array(),
        Space::Srgba => Srgba::from(c).to_f32_array(),
        Space::Oklaba => Oklaba::from(c).to_f32_array(),
        Space::Oklcha | Space::OklchaLong => Oklcha::from(c).to_f32_array(),
        Space::Hsla | Space::HslaLong => Hsla::from(c).to_f32_array(),
        Space::Hsva | Space::HsvaLong => Hsva::from(c).to_f32_array(),
        Space::Okhsla | Space::OkhslaLong => Okhsla::from(c).to_f32_array(),
    };
    match space {
        Space::Oklcha | Space::OklchaLong => value[2] /= 360.,
        Space::Hsla
        | Space::HslaLong
        | Space::Hsva
        | Space::HsvaLong
        | Space::Okhsla
        | Space::OkhslaLong => value[0] /= 360.,
        _ => {}
    }
    value.into()
}
fn gradient(data: &mut Vec<Vec4>, g: &SdfGradient, size: Vec2) -> u32 {
    let start = data.len() as u32;
    let (kind, axis, len) = match g.ramp() {
        Ramp::Linear(angle) => {
            let v = Vec2::new(ops::sin(angle), -ops::cos(angle));
            let len = v.abs().dot(size);
            (1., (v / len.max(f32::EPSILON)).extend(0.).extend(0.), len)
        }
        Ramp::Radial { center, extent } => {
            let p = (Vec2::from(center) - 0.5) * size;
            let near = (size * 0.5 - p.abs()).abs();
            let far = size * 0.5 + p.abs();
            let r = match extent {
                Extent::ClosestCorner => near,
                Extent::FarthestCorner => far,
                Extent::ClosestSide => Vec2::splat(near.min_element()),
                Extent::FarthestSide => Vec2::splat(far.max_element()),
                Extent::Ellipse(r) => r.into(),
            };
            (2., Vec4::new(p.x, p.y, r.x, r.y), r.x)
        }
        Ramp::Conic { center, start } => {
            let c = (Vec2::from(center) - 0.5) * size;
            (3., Vec4::new(c.x, c.y, start, 0.), TAU)
        }
        Ramp::Distance(a, b) => (4., Vec4::new(a, b, 0., 0.), (a - b).abs()),
        Ramp::Direction => (5., Vec4::ZERO, TAU),
    };
    let space = match g.space {
        Space::LinearRgba => 0.,
        Space::Srgba => 1.,
        Space::Oklaba => 2.,
        Space::Oklcha => 3.,
        Space::OklchaLong => 4.,
        Space::Hsla => 5.,
        Space::HslaLong => 6.,
        Space::Hsva => 7.,
        Space::HsvaLong => 8.,
        Space::Okhsla => 9.,
        Space::OkhslaLong => 10.,
    };
    let stops = g.resolved(len);
    data.extend([
        Vec4::new(kind, space, f32::from_bits(stops.len() as u32), 0.),
        axis,
    ]);
    for (x, stop) in stops {
        data.extend([
            Vec4::new(x, stop.hint.get(), 0., 0.),
            color(stop.color, g.space),
        ]);
    }
    start
}
/// Offsets for fill, stroke, lights and surface effects.
pub(crate) fn encode(data: &mut Vec<Vec4>, leaf: &Leaf) -> UVec4 {
    let mut offsets = UVec4::ZERO;
    if let Some(g) = &leaf.gradients {
        if let Some(fill) = &g.fill {
            offsets.x = gradient(data, fill, leaf.size);
        }
        if let Some(stroke) = &g.stroke {
            offsets.y = gradient(data, stroke, leaf.size);
        }
    }
    if let Some(lighting) = &leaf.lighting
        && !lighting.lights.is_empty()
    {
        offsets.z = data.len() as u32;
        data.push(Vec4::new(
            f32::from_bits(lighting.lights.len() as u32),
            if lighting.blend == LightBlend::Add {
                0.
            } else {
                1.
            },
            0.,
            0.,
        ));
        let header = offsets.z as usize;
        if let Some(occ) = &leaf.occlusion {
            data[header].z = f32::from_bits(occ.blockers.len() as u32);
            data[header].w = occ.softness.get();
        }
        let batches = leaf.mode.groups(lighting.lights.len() as u32);
        data.push(Vec4::new(f32::from_bits(batches), 0., 0., 0.));
        for light in &lighting.lights {
            let [r, g, b] = light.radiance();
            let falloff = match light.falloff {
                Falloff::Linear => 0.,
                Falloff::Squared => 1.,
                Falloff::Inverse => 2.,
            };
            data.extend([light.geometry().into(), Vec4::new(r, g, b, falloff)]);
        }
        if let Some(occ) = &leaf.occlusion {
            data.push(Vec4::new(
                occ.ambient_radius.get(),
                occ.strength.get(),
                0.,
                0.,
            ));
            for blocker in &occ.blockers {
                let [x, y, r] = blocker.geometry();
                data.push(Vec4::new(x, y, r, 0.));
            }
        }
    }
    if let Some(fx) = leaf.effects {
        offsets.w = data.len() as u32;
        let mut values = [Vec4::ZERO; 12];
        if let Some(grid) = fx.grid {
            let ([x, y], [u, v], width) = grid.geometry();
            values[0].z = width;
            values[8] = Vec4::new(x, y, u, v);
            values[9] = color(grid.color, Space::LinearRgba);
        }
        if let Some(fog) = fx.fog {
            let [x, y, r] = fog.geometry();
            let mode = match fog.falloff {
                Falloff::Linear => 0.,
                Falloff::Squared => 1.,
                Falloff::Inverse => 2.,
            };
            values[10] = Vec4::new(x, y, r, mode);
            values[11] = color(fog.color, Space::LinearRgba);
        }
        values[0].x = fx.blur.get();
        if let Some(lens) = fx.lens {
            values[0].y = lens.softness.get() * lens.strength.get();
            values[1] = lens.geometry().into();
        }
        if let Some(shadow) = fx.shadow {
            let [x, y] = shadow.offset();
            values[2] = Vec4::new(x, y, shadow.softness.get(), 1.);
            values[3] = color(shadow.color, Space::LinearRgba);
        }
        for (index, halo) in [(4, fx.glow), (6, fx.bloom)] {
            if let Some(h) = halo {
                values[index] = Vec4::new(h.radius.get(), h.intensity.get(), 0., 0.);
                values[index + 1] = color(h.color, Space::LinearRgba);
            }
        }
        data.extend(values);
    }
    offsets
}

pub(crate) fn mask(data: &mut Vec<Vec4>, leaf: &Leaf) -> u32 {
    let Some(mask) = &leaf.mask else { return 0 };
    let position = data.len() as u32;
    let ([w, h], texels, [x, y, z]) = mask.data();
    data.push(Vec4::new(w as f32, h as f32, leaf.size.x, leaf.size.y));
    data.push(Vec4::new(x, y, z, mask.strength.get()));
    data.extend(texels.iter().map(|&c| color(c, Space::LinearRgba)));
    position
}

pub(crate) fn diagnostics(
    data: &mut Vec<Vec4>,
    leaf: &Leaf,
    spans: Option<&[bevy_sdf::boundary::Span]>,
) -> UVec4 {
    use bevy_math::Affine2;
    use bevy_sdf::Trace;
    use bevy_sdf_ui::{Influence, SdfInspection};
    let mut result = UVec4::ZERO;
    if let Some(copies) = &leaf.copies {
        result.z = data.len() as u32;
        result.w = copies.0.copies().len() as u32;
        for placement in copies.0.copies() {
            let (t, s) = placement.parameters();
            data.extend([
                t.matrix2.row(0).extend(t.translation.x).extend(s),
                t.matrix2.row(1).extend(t.translation.y).extend(0.),
            ]);
        }
    }
    let direction_paint = leaf.inspection == SdfInspection::Paint
        && leaf.gradients.as_ref().is_some_and(|g| {
            [&g.fill, &g.stroke]
                .into_iter()
                .flatten()
                .any(|r| matches!(r.ramp(), Ramp::Direction))
        });
    if leaf.inspection == SdfInspection::Paint && !leaf.operand && !direction_paint {
        return result;
    }
    result.x = leaf.inspection as u32;
    result.y = data.len() as u32;
    let t = Affine2::from_translation(leaf.origin) * leaf.inverse.inverse();
    let mut traces = Vec::new();
    let shape = if let crate::extract::Item::Shape(s) = &leaf.geometry {
        Some(s)
    } else {
        None
    };
    if leaf.inspection == SdfInspection::Maximum && leaf.edits.is_none() && leaf.copies.is_none() {
        traces = if let Some(spans) = spans {
            spans
                .iter()
                .map(|&s| Trace::from_span(s, Affine2::IDENTITY))
                .collect()
        } else {
            shape.and_then(|s| s.traces(t)).unwrap_or_default()
        };
    }
    if leaf.operand
        || direction_paint
        || matches!(
            leaf.inspection,
            SdfInspection::Direction | SdfInspection::Magnitude
        )
    {
        traces = shape
            .and_then(|s| s.traces(Affine2::IDENTITY))
            .unwrap_or_default();
    }
    let bounds = shape
        .and_then(|s| {
            let changes = leaf
                .edits
                .as_ref()
                .map_or(&[][..], |edits| edits.0.as_slice());
            let mut r = if let Some(repetition) = &leaf.copies {
                let mut all = None;
                for copy in repetition.0.copies() {
                    let b = s.modified_bounds(t * copy.parameters().0.inverse(), changes)?;
                    all = Some(all.map_or(b, |previous: bevy_math::Rect| previous.union(b)));
                }
                all?
            } else {
                s.modified_bounds(t, changes)?
            };
            if let Some(mask) = &leaf.mask {
                let (_, _, [x, y, d]) = mask.data();
                let m = t.matrix2;
                let extent = m.x_axis.abs() * x.abs()
                    + m.y_axis.abs() * y.abs()
                    + Vec2::new(m.row(0).length(), m.row(1).length()) * d.abs();
                r.min -= extent;
                r.max += extent;
            }
            Some(r)
        })
        .map(|r| Influence::new(r, t, leaf.aa, leaf.stroke, leaf.effects));
    data.push(Vec4::new(
        leaf.size.x * 0.5,
        leaf.size.y * 0.5,
        f32::from_bits(traces.len() as u32),
        if bounds.is_some() { 1. } else { 0. },
    ));
    if let Some(b) = bounds {
        for r in [b.geometry, b.painted] {
            data.push(Vec4::new(r.min.x, r.min.y, r.max.x, r.max.y));
        }
    } else {
        data.extend([Vec4::ZERO; 2]);
    }
    let mut point = Vec4::ZERO;
    let mut closest = Vec4::ZERO;
    if let Some(probe) = leaf.probe
        && leaf.inspection == SdfInspection::Maximum
    {
        let p = t.transform_point2(probe.position());
        point = p.extend(1.).extend(0.);
        if let Some(hit) = Trace::maximum_projection(&traces, p) {
            closest = hit.point.extend(1.).extend(hit.distance);
        } else {
            closest.z = -1.;
        }
    } else if let Some(probe) = leaf.probe
        && let Some(s) = shape
    {
        let q = probe.position();
        let screen = t.transform_point2(q);
        point = screen.extend(1.).extend(0.);
        if leaf.edits.is_none()
            && leaf.copies.is_none()
            && leaf.mask.is_none()
            && let Some(sample) = bevy_sdf::FieldSample::at(s, q)
            && let Some(n) = sample.gradient
        {
            closest = t
                .transform_point2(q - sample.distance * n)
                .extend(1.)
                .extend(sample.distance);
        } else if let Some(edits) = &leaf.edits
            && leaf.copies.is_none()
            && leaf.mask.is_none()
        {
            let scale = t.matrix2.x_axis.length() + t.matrix2.y_axis.length();
            match s.refine_distance(q, &edits.0, leaf.size.length(), 0.01 / scale) {
                Ok(hit) => {
                    closest = t
                        .transform_point2(hit.point)
                        .extend(2.)
                        .extend(hit.distance);
                }
                Err(_) => closest.z = -1.,
            }
        }
    }
    data.extend([point, closest]);
    for trace in traces {
        let record = match trace {
            Trace::Line(a, b) => [a.extend(0.).extend(0.), b.extend(0.).extend(0.), Vec4::ZERO],
            Trace::Harmonic {
                center,
                u,
                v,
                start,
                sweep,
            } => [
                center.extend(1.).extend(start),
                u.extend(sweep).extend(0.),
                v.extend(0.).extend(0.),
            ],
            Trace::Polynomial([a, b, c], interval) => [
                a.extend(if interval.is_some() { 2. } else { 3. })
                    .extend(0.),
                b.extend(0.).extend(0.),
                c.extend(0.).extend(0.),
            ],
        };
        data.extend(record);
    }
    result
}
