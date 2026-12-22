use crate::extract::{Item, Leaf, Scenes};
use bevy_asset::{load_embedded_asset, AssetServer, Handle};
use bevy_core_pipeline::FullscreenShader;
use bevy_ecs::{entity::EntityHashMap, prelude::*};
use bevy_math::{Affine2, UVec4, Vec4};
use bevy_render::{
    render_resource::{binding_types::storage_buffer_read_only_sized, *},
    renderer::{RenderDevice, RenderQueue},
    view::ViewTarget,
};
use bevy_sdf::boundary::{Boundary, Span};
use bevy_sdf::{PathKind, Shape};
use bevy_sdf_ui::{StrokeAlignment, StrokeWidth};
use bevy_shader::{Shader, ShaderDefVal};

#[derive(Resource)]
pub(crate) struct Pipeline {
    layout: BindGroupLayoutDescriptor,
    vertex: FullscreenShader,
    fragment: Handle<Shader>,
}

pub(crate) fn init(
    mut commands: Commands,
    vertex: Res<FullscreenShader>,
    assets: Res<AssetServer>,
) {
    commands.insert_resource(Pipeline {
        layout: BindGroupLayoutDescriptor::new(
            "sdf scene",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    storage_buffer_read_only_sized(false, None),
                    storage_buffer_read_only_sized(false, None),
                ),
            ),
        ),
        vertex: vertex.clone(),
        fragment: load_embedded_asset!(assets.as_ref(), "shaders/shape.wesl"),
    });
}

impl SpecializedRenderPipeline for Pipeline {
    type Key = (TextureFormat, u32);
    fn specialize(&self, (format, depth): Self::Key) -> RenderPipelineDescriptor {
        RenderPipelineDescriptor {
            label: Some("fullscreen SDF UI".into()),
            layout: vec![self.layout.clone()],
            vertex: self.vertex.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: self.fragment.clone(),
                shader_defs: vec![ShaderDefVal::UInt("SDF_DEPTH".into(), depth)],
                targets: vec![Some(ColorTargetState {
                    format,
                    blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: ColorWrites::ALL,
                })],
                ..Default::default()
            }),
            ..Default::default()
        }
    }
}

// One leaf followed by its inherited clip rectangles. The shader walks this
// stream in paint order, evaluating every leaf for every sample.
#[derive(ShaderType, Default)]
struct Record {
    x: Vec4,
    y: Vec4,
    bounds: Vec4,
    params: Vec4,
    color: Vec4,
    stroke: Vec4,
    // Lower and upper signed distance of the band, then AA width in pixels.
    edges: Vec4,
    info: UVec4,
    style: UVec4,
    edits: UVec4,
}
impl Record {
    fn transform(t: Affine2) -> Self {
        let m = t.matrix2;
        Self {
            x: Vec4::new(m.x_axis.x, m.y_axis.x, t.translation.x, 0.),
            y: Vec4::new(m.x_axis.y, m.y_axis.y, t.translation.y, 0.),
            ..Default::default()
        }
    }
}

#[derive(Resource, Default)]
pub(crate) struct Draws(pub EntityHashMap<(CachedRenderPipelineId, BindGroup)>);

pub(crate) fn prepare(
    mut draws: ResMut<Draws>,
    scenes: Res<Scenes>,
    targets: Query<&ViewTarget>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    cache: Res<PipelineCache>,
    pipeline: Res<Pipeline>,
    mut variants: ResMut<SpecializedRenderPipelines<Pipeline>>,
) {
    draws.0.clear();
    let limits = device.limits();
    for (&view, leaves) in &scenes.0 {
        let Ok(target) = targets.get(view) else {
            continue;
        };
        let contours = prepare_contours(leaves);
        let count = leaves
            .iter()
            .zip(&contours)
            .try_fold(0usize, |n, (leaf, contour)| {
                let points = match &leaf.geometry {
                    Item::Shape(Shape::Polygon(v)) => v.vertices().len(),
                    Item::Shape(Shape::Polyline(line)) => line.points().len(),
                    _ => 0,
                };
                n.checked_add(contour.as_ref().map_or(0, Vec::len))?
                    .checked_add(1)?
                    .checked_add(leaf.clips.rects()?.len())?
                    .checked_add(leaf.layers.len().checked_mul(2)?)?
                    .checked_add(points)
            });
        let capacity = limits
            .max_storage_buffer_binding_size
            .min(limits.max_buffer_size)
            / Record::min_size();
        if limits.max_storage_buffers_per_shader_stage < 2
            || count.is_none_or(|n| n as u64 > capacity)
        {
            bevy_log::error_once!("SDF view exceeds device storage limits");
            continue;
        }
        let mut styles = vec![Vec4::ZERO];
        let mut records = Vec::new();
        let mut depth = 0u32;
        let mut peak = 1u32;
        let mut layers: &[(Entity, f32)] = &[];
        for (leaf, contour) in leaves.iter().zip(contours) {
            if !leaf.operand {
                change_layers(&mut records, layers, &leaf.layers);
                layers = &leaf.layers;
                peak = peak.max(layers.len() as u32);
            }
            let clips = leaf.clips.rects().unwrap_or_default();
            let offset = Affine2::from_translation(-leaf.origin);
            let mut record = Record::transform(leaf.inverse * offset);
            let mut points = &[][..];
            if let Some(edits) = &leaf.edits {
                use bevy_sdf::modifiers::Operation;
                record.edits.x = styles.len() as u32;
                record.edits.y = edits.0.len() as u32;
                for change in &edits.0 {
                    let (op, values) = change.parameters();
                    if (op == Operation::Shell && values.x == 0.)
                        || (op == Operation::Bands && values.y == 0.)
                    {
                        record.edits.z = 1;
                    }
                    styles.extend([Vec4::splat(op as u32 as f32), values]);
                }
            }
            record.edits.w = crate::appearance::mask(&mut styles, leaf);
            record.style = crate::appearance::encode(&mut styles, leaf);
            record.info.y = clips.len() as u32;
            let scale = leaf.inverse.matrix2.x_axis.length().recip();
            record.x.w = scale;
            record.y.w = leaf.opacity;
            if leaf.operand {
                record.info.z = 2;
            }
            let (kind, bounds) = match &leaf.geometry {
                Item::Empty => (10, Vec4::ZERO),
                Item::Combine(join) => {
                    depth -= 1;
                    record.params = Vec4::new(
                        join.operation as u32 as f32,
                        join.profile as u32 as f32,
                        join.strength.get() * scale,
                        if leaf.hard_paint { 1. } else { 0. },
                    );
                    (11, Vec4::ZERO)
                }
                Item::Finish => {
                    if !leaf.operand {
                        depth -= 1;
                    }
                    if leaf.fill.is_some() || record.style.x != 0 {
                        record.params.x = 1.;
                    }
                    (12, Vec4::ZERO)
                }
                Item::Shape(shape) => match shape {
                    Shape::Polyline(line) => {
                        points = line.points();
                        record.info.w = points.len() as u32;
                        record.edges.w = line.radius();
                        (34, Vec4::ZERO)
                    }
                    Shape::Primitive(field) => {
                        let (kind, data, params) = field.parameters();
                        record.params = params;
                        (kind as u32, data)
                    }
                    Shape::Circle(r) => (0, Vec4::splat(r.get())),
                    Shape::Rectangle(w, h) => (1, Vec4::new(w.get() * 0.5, h.get() * 0.5, 0., 0.)),
                    Shape::Ellipse(x, y) => (2, Vec4::new(x.get(), y.get(), 0., 0.)),
                    Shape::RoundedBox(r) => {
                        record.params = Vec4::from_array(r.radii());
                        record.edges.w = r.profile() as u32 as f32;
                        (3, (r.size() * 0.5).extend(0.).extend(0.))
                    }
                    Shape::Polygon(v) => {
                        if !v.is_collinear() {
                            points = v.vertices();
                        }
                        record.info.w = points.len() as u32;
                        (if points.is_empty() { 10 } else { 4 }, Vec4::ONE)
                    }
                    Shape::Sweep(s) => (
                        if s.round() { 6 } else { 5 },
                        Vec4::new(s.radius(), s.width(), s.start(), s.angle()),
                    ),
                    Shape::Path(path) => {
                        record.edges.w = path.radius();
                        let [a, b] = path.endpoints();
                        let kind = match path.kind() {
                            PathKind::Line => 7,
                            PathKind::Dashed(dash, gap, phase) => {
                                record.params = Vec4::new(dash, gap, phase, 0.);
                                8
                            }
                            PathKind::Quadratic(c) => {
                                record.params = c.extend(0.).extend(0.);
                                9
                            }
                        };
                        (kind, Vec4::new(a.x, a.y, b.x, b.y))
                    }
                },
            };
            if leaf.operand && (kind <= 10 || kind >= 15) {
                depth += 1;
                peak = peak.max(depth);
            }
            if !leaf.operand && kind == 10 {
                continue;
            }
            record.info.x = kind;
            record.bounds = bounds;
            let c = leaf.fill.unwrap_or_default().color();
            if !matches!(&leaf.geometry,Item::Shape(s) if s.is_open()) {
                record.color = Vec4::new(c.red, c.green, c.blue, c.alpha);
            }
            record.edges.z = leaf.aa.0.get();
            if let Some(stroke) = leaf.stroke {
                let width = match stroke.width {
                    StrokeWidth::Scaled(w) => {
                        if kind == 12 {
                            w.get() * scale
                        } else {
                            w.get()
                        }
                    }
                    StrokeWidth::Fixed(w) => {
                        record.info.z = 1;
                        w.get()
                    }
                };
                let lower = match stroke.alignment {
                    StrokeAlignment::Inner => -width,
                    StrokeAlignment::Center => -width * 0.5,
                    StrokeAlignment::Outer => 0.,
                };
                record.edges.x = lower;
                record.edges.y = lower + width;
                let paint = stroke.paint.color();
                record.stroke = Vec4::new(paint.red, paint.green, paint.blue, paint.alpha);
            }
            if let Some(spans) = &contour {
                record.params.y = if leaf.approximate && record.info.z == 0 {
                    2.
                } else {
                    1.
                };
                record.info.w = spans.len() as u32;
            }
            records.push(record);
            for span in contour.into_iter().flatten() {
                let (bounds, sweep) = match span {
                    Span::Line(a, b) => (Vec4::new(a.x, a.y, b.x, b.y), -1.),
                    Span::Arc {
                        center,
                        radius,
                        start,
                        sweep,
                    } => (Vec4::new(center.x, center.y, radius, start), sweep),
                };
                records.push(Record {
                    bounds,
                    params: Vec4::splat(sweep),
                    ..Default::default()
                });
            }
            for point in points {
                records.push(Record {
                    bounds: point.extend(0.).extend(0.),
                    ..Default::default()
                });
            }
            for clip in clips {
                let mut record = Record::transform(clip.world_to_clip_local * offset);
                record.bounds = Vec4::new(
                    clip.rect.min.x,
                    clip.rect.min.y,
                    clip.rect.max.x,
                    clip.rect.max.y,
                );
                records.push(record);
            }
        }
        change_layers(&mut records, layers, &[]);
        if records.is_empty() {
            continue;
        }
        let max_vectors = limits
            .max_storage_buffer_binding_size
            .min(limits.max_buffer_size)
            / 16;
        if styles.len() as u64 > max_vectors.min(u64::from(u32::MAX)) {
            bevy_log::error_once!("SDF appearance data exceeds device storage limits");
            continue;
        }
        let mut style_buffer = StorageBuffer::from(styles);
        style_buffer.write_buffer(&device, &queue);
        let mut buffer = StorageBuffer::from(records);
        buffer.write_buffer(&device, &queue);
        let id = variants.specialize(&cache, &pipeline, (target.main_texture_format(), peak));
        let group = device.create_bind_group(
            "sdf scene",
            &cache.get_bind_group_layout(&pipeline.layout),
            &BindGroupEntries::sequential((&buffer, &style_buffer)),
        );
        draws.0.insert(view, (id, group));
    }
}

// Keep the full expression until the outer finish. An internal join can
// change the exposed spans of a later intersection or subtraction.
fn prepare_contours(items: &[Leaf]) -> Vec<Option<Vec<Span>>> {
    let mut stack: Vec<Option<Boundary>> = Vec::new();
    let mut contours = Vec::with_capacity(items.len());
    for item in items {
        let mut spans = None;
        match &item.geometry {
            Item::Shape(s) if item.operand => {
                let transform = Affine2::from_translation(item.origin) * item.inverse.inverse();
                stack.push(
                    if item.edits.is_some()
                        || item.mask.as_ref().is_some_and(|m| m.data().2 != [0.; 3])
                    {
                        None
                    } else {
                        Boundary::new(s, transform)
                    },
                );
            }
            Item::Empty => stack.push(Some(Boundary::empty())),
            Item::Combine(join) => {
                let b = stack.pop().flatten();
                let a = stack.pop().flatten();
                stack.push(if join.strength.get() == 0. {
                    a.zip(b).map(|(a, b)| a.apply(b, join.operation))
                } else {
                    None
                });
            }
            Item::Finish if !item.operand => {
                spans = stack.pop().flatten().map(|b| b.exposed());
            }
            _ => {}
        }
        contours.push(spans);
    }
    contours
}

// Close inner layers first. Adjacent siblings share the same accumulated color.
fn change_layers(records: &mut Vec<Record>, previous: &[(Entity, f32)], next: &[(Entity, f32)]) {
    let common = previous
        .iter()
        .zip(next)
        .take_while(|(a, b)| a.0 == b.0)
        .count();
    for &(_, alpha) in previous[common..].iter().rev() {
        records.push(Record {
            info: UVec4::new(14, 0, 0, 0),
            params: Vec4::splat(alpha),
            ..Default::default()
        });
    }
    for _ in &next[common..] {
        records.push(Record {
            info: UVec4::new(13, 0, 0, 0),
            ..Default::default()
        });
    }
}
