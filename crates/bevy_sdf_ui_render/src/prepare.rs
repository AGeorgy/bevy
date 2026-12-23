use crate::extract::{Item, Leaf, Scenes};
use crate::variants::pan_zoom;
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
    surfaces: BindGroupLayoutDescriptor,
    retained: BindGroupLayoutDescriptor,
    present: Handle<Shader>,
    reproject: Handle<Shader>,
    motion: BindGroupLayoutDescriptor,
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
        surfaces: BindGroupLayoutDescriptor::new(
            "SDF effects",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    binding_types::texture_2d_array(TextureSampleType::Float { filterable: true }),
                    binding_types::sampler(SamplerBindingType::Filtering),
                ),
            ),
        ),
        retained: BindGroupLayoutDescriptor::new(
            "cached SDF UI",
            &BindGroupLayoutEntries::single(
                ShaderStages::FRAGMENT,
                binding_types::texture_2d(TextureSampleType::Float { filterable: false }),
            ),
        ),
        reproject: load_embedded_asset!(assets.as_ref(), "shaders/variants/pan_zoom.wesl"),
        motion: BindGroupLayoutDescriptor::new(
            "SDF reprojection",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    binding_types::texture_2d(TextureSampleType::Float { filterable: false }),
                    binding_types::uniform_buffer::<Vec4>(false),
                ),
            ),
        ),
        present: load_embedded_asset!(assets.as_ref(), "shaders/variants/persistent.wesl"),
        vertex: vertex.clone(),
        fragment: load_embedded_asset!(assets.as_ref(), "shaders/shape.wesl"),
    });
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(crate) enum Stage {
    Direct,
    Source,
    Composite,
    PanelSource,
    PanelComposite,
    Retain,
    Reproject,
    Present,
}
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(crate) enum Evaluation {
    Full,
    Bounds,
    Mask,
    Lists,
    Candidates {
        skip_empty: bool,
        detail: bool,
        patterns: bool,
    },
}
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, Default)]
pub(crate) struct ContourFeatures {
    implicit: bool,
    local_bands: bool,
    inspect: bool,
}
impl SpecializedRenderPipeline for Pipeline {
    type Key = (TextureFormat, u32, Stage, ContourFeatures, Evaluation);
    fn specialize(
        &self,
        (format, depth, stage, features, evaluation): Self::Key,
    ) -> RenderPipelineDescriptor {
        RenderPipelineDescriptor {
            label: Some("fullscreen SDF UI".into()),
            layout: if stage == Stage::Present {
                vec![self.retained.clone()]
            } else if stage == Stage::Reproject {
                vec![self.motion.clone()]
            } else if matches!(stage, Stage::Composite | Stage::PanelComposite) {
                vec![self.layout.clone(), self.surfaces.clone()]
            } else {
                vec![self.layout.clone()]
            },
            vertex: self.vertex.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: if stage == Stage::Present {
                    self.present.clone()
                } else if stage == Stage::Reproject {
                    self.reproject.clone()
                } else {
                    self.fragment.clone()
                },
                shader_defs: vec![
                    ShaderDefVal::UInt("SDF_DEPTH".into(), depth),
                    ShaderDefVal::Bool("SDF_IMPLICIT".into(), features.implicit),
                    ShaderDefVal::Bool("SDF_PROJECTION".into(), features.inspect),
                    ShaderDefVal::Bool("SDF_LOCAL_BANDS".into(), features.local_bands),
                    ShaderDefVal::Bool("SDF_BOUNDS".into(), evaluation != Evaluation::Full),
                    ShaderDefVal::Bool("SDF_TILED".into(), evaluation == Evaluation::Mask),
                    ShaderDefVal::Bool("SDF_LISTS".into(), evaluation == Evaluation::Lists),
                    ShaderDefVal::Bool(
                        "SDF_CANDIDATES".into(),
                        matches!(evaluation, Evaluation::Candidates { .. }),
                    ),
                    ShaderDefVal::Bool(
                        "SDF_EMPTY".into(),
                        matches!(
                            evaluation,
                            Evaluation::Candidates {
                                skip_empty: true,
                                ..
                            }
                        ),
                    ),
                    ShaderDefVal::Bool(
                        "SDF_STANDARD".into(),
                        !matches!(evaluation, Evaluation::Candidates { .. }),
                    ),
                    ShaderDefVal::Bool(
                        "SDF_LOD".into(),
                        matches!(evaluation, Evaluation::Candidates { detail: true, .. }),
                    ),
                    ShaderDefVal::Bool(
                        "SDF_PATTERNS".into(),
                        matches!(evaluation, Evaluation::Candidates { patterns: true, .. }),
                    ),
                    ShaderDefVal::Bool("PANEL_SOURCE".into(), stage == Stage::PanelSource),
                    ShaderDefVal::Bool("PANEL_COMPOSITE".into(), stage == Stage::PanelComposite),
                    ShaderDefVal::Bool(
                        "SDF_SOURCE".into(),
                        matches!(stage, Stage::Source | Stage::PanelSource),
                    ),
                    ShaderDefVal::Bool(
                        "SDF_COMPOSITE".into(),
                        matches!(stage, Stage::Composite | Stage::PanelComposite),
                    ),
                ],
                targets: vec![Some(ColorTargetState {
                    format,
                    blend: (!matches!(
                        stage,
                        Stage::Source | Stage::PanelSource | Stage::Retain | Stage::Reproject
                    ))
                    .then_some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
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
#[derive(ShaderType, Default, Clone, PartialEq)]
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
    inspect: UVec4,
    filter: UVec4,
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
pub(crate) struct Draws(pub EntityHashMap<ViewDraw>);
// Own the view and bind group across frames. No texture-cache lease can
// be recycled underneath the retained image.
pub(crate) struct ImageLayer {
    pub view: TextureView,
    pub group: BindGroup,
}
struct MotionHistory {
    policy: pan_zoom::Policy,
    current: pan_zoom::Frame,
    temporary: bool,
    spare: Option<ImageLayer>,
    other: Option<(pan_zoom::Frame, ImageLayer)>,
}
pub(crate) struct Layer {
    key: (
        Entity,
        bevy_camera::NormalizedRenderTarget,
        bevy_math::UVec2,
        TextureFormat,
        CachedRenderPipelineId,
    ),
    pub image: ImageLayer,
    motion: Option<Box<MotionHistory>>,
    pub warp: Option<(CachedRenderPipelineId, BindGroup)>,
    pub present: CachedRenderPipelineId,
    pub valid: core::sync::atomic::AtomicBool,
    pub regions: Vec<bevy_math::URect>,
}
pub(crate) struct ViewDraw {
    pub layer: Option<Layer>,
    pub entries: usize,
    pub id: CachedRenderPipelineId,
    pub groups: Vec<BindGroup>,
    pub inputs: Option<BindGroup>,
    pub passes: Vec<SurfacePass>,
}
pub(crate) struct SurfacePass {
    pub view: TextureView,
    pub id: CachedRenderPipelineId,
    pub group: BindGroup,
}

// Keep exact encoded values rather than hashes. A command owns its trailing
// clip/geometry payload and the range of style vectors emitted for it.
// Source identity and boundaries of each encoded section for diagnostics.
// Offsets alone may shift when an earlier shape gains payload.
struct Sections {
    source: Entity,
    start: usize,
    geometry: core::ops::Range<usize>,
    material: core::ops::Range<usize>,
    shading: core::ops::Range<usize>,
}
pub(crate) struct Snapshot {
    sections: Vec<Sections>,
    view: Entity,
    records: Vec<Record>,
    styles: Vec<Vec4>,
}
impl Snapshot {
    fn classify(&self, records: &[Record], styles: &[Vec4], sections: &[Sections]) -> [bool; 5] {
        let mut kinds = [false; 5];
        kinds[3] = self.sections.len() != sections.len();
        for (old, new) in self.sections.iter().zip(sections) {
            if old.source != new.source {
                kinds[3] = true;
                continue;
            }
            let a = &self.records[old.start];
            let b = &records[new.start];
            kinds[0] |= a.x != b.x || a.y.truncate() != b.y.truncate();
            let end_a = old.start + 1 + a.info.w as usize + a.info.y as usize;
            let end_b = new.start + 1 + b.info.w as usize + b.info.y as usize;
            kinds[1] |= a.info != b.info
                || a.bounds != b.bounds
                || a.params != b.params
                || a.edges != b.edges
                || self.records[old.start + 1..end_a] != records[new.start + 1..end_b]
                || self.styles[old.geometry.clone()] != styles[new.geometry.clone()];
            kinds[2] |= a.color != b.color
                || a.stroke != b.stroke
                || a.y.w != b.y.w
                || self.styles[old.material.clone()] != styles[new.material.clone()];
            kinds[4] |= self.styles[old.shading.clone()] != styles[new.shading.clone()];
        }
        kinds
    }
    fn changes(
        &self,
        records: &[Record],
        styles: &[Vec4],
        paint: &[(usize, core::ops::Range<usize>)],
    ) -> Vec<bool> {
        let mut paint = paint.iter().peekable();
        instructions(records)
            .map(|(start, _)| {
                let info = records[start].info;
                let range = start..start + 1 + info.y as usize + info.w as usize;
                let style_changed = paint
                    .next_if(|(at, _)| *at == start)
                    .is_some_and(|(_, r)| self.styles.get(r.clone()) != Some(&styles[r.clone()]));
                style_changed || self.records.get(range.clone()) != Some(&records[range])
            })
            .collect()
    }
}

pub(crate) fn prepare(
    mut history: Local<Option<Snapshot>>,
    mut experiment: Option<ResMut<crate::variants::Experiment>>,
    profile: Option<Res<crate::diagnostics::FrameProfile>>,
    isolated: Option<Res<crate::diagnostics::IsolatedTrial>>,
    mut draws: ResMut<Draws>,
    scenes: Res<Scenes>,
    targets: Query<(&ViewTarget, &bevy_render::camera::ExtractedCamera)>,
    mut textures: ResMut<bevy_render::texture::TextureCache>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    cache: Res<PipelineCache>,
    pipeline: Res<Pipeline>,
    mut variants: ResMut<SpecializedRenderPipelines<Pipeline>>,
) {
    let started = profile.as_ref().map(|_| std::time::Instant::now());
    let mut previous = history.take();
    let mut retained = draws.0.values_mut().find_map(|draw| draw.layer.take());
    draws.0.clear();
    let limits = device.limits();
    for (&view, leaves) in &scenes.0 {
        let Ok((target, camera)) = targets.get(view) else {
            continue;
        };
        let guards = experiment
            .as_deref()
            .and_then(crate::variants::Experiment::limits);
        let bounded = guards.is_some();
        let cropped = experiment.as_ref().is_some_and(|e| e.crop);
        if !cropped && experiment.as_ref().is_some_and(|e| e.fixed.is_some()) {
            bevy_log::error_once!("Unsupported fixed-zoom scene, refusing full-size effect layers");
            continue;
        }
        let reduced = experiment.as_ref().is_some_and(|e| e.reduce_blur());
        let tiles = experiment
            .as_deref()
            .is_some_and(crate::variants::Experiment::wants_tiles);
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
                n.checked_add(contour.screen.as_ref().map_or(0, Vec::len))?
                    .checked_add(contour.stroke.as_ref().map_or(0, Vec::len))?
                    .checked_add(1)?
                    .checked_add(leaf.clips.rects()?.len())?
                    .checked_add(leaf.layers.len().checked_mul(2)?)?
                    .checked_add(points)
            });
        let capacity = limits
            .max_storage_buffer_binding_size
            .min(limits.max_buffer_size)
            / Record::min_size();
        if limits.max_storage_buffers_per_shader_stage < 2 || count.is_none() {
            bevy_log::error_once!("SDF view exceeds device storage limits");
            continue;
        }
        let mut styles = vec![Vec4::ZERO];
        let tracking = experiment
            .as_deref()
            .is_some_and(crate::variants::Experiment::tracks_changes);
        let mut paint = Vec::new();
        let selective = experiment
            .as_deref()
            .is_some_and(crate::variants::Experiment::selective);
        let mut sections = Vec::new();
        let mut records = Vec::new();
        let mut depth = 0u32;
        let mut peak = 1u32;
        let mut layers: &[(Entity, f32)] = &[];
        let mut continuous = true;
        let mut hard = true;
        let mut features = ContourFeatures::default();
        let patterns = experiment.as_ref().is_some_and(|e| e.patterns);
        let mut counts = [0usize; 6];
        let mut compact = [0usize; 4];
        for (i, (leaf, prepared)) in leaves.iter().zip(contours).enumerate() {
            let Contours {
                screen: contour,
                stroke: local,
                cancelled,
            } = prepared;
            match &leaf.geometry {
                Item::Shape(s) if leaf.operand => {
                    use bevy_sdf::modifiers::Operation;
                    continuous &= !matches!(s, Shape::Primitive(_))
                        && leaf.mask.as_ref().is_none_or(|m| m.data().2 == [0.; 3])
                        && leaf.edits.as_ref().is_none_or(|e| {
                            e.0.iter().all(|edit| {
                                !matches!(
                                    edit.parameters().0,
                                    Operation::Grid
                                        | Operation::MirroredGrid
                                        | Operation::Polar
                                        | Operation::Row
                                )
                            })
                        });
                }
                Item::Combine(join) => {
                    hard &= join.strength.get() == 0. && leaf.decoration.is_none();
                }
                _ => {}
            }
            if !leaf.operand {
                change_layers(&mut records, layers, &leaf.layers);
                layers = &leaf.layers;
                peak = peak.max(layers.len() as u32);
            }
            let style_start = styles.len();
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
                    // The last lane selects a sampled footprint when a domain
                    // deformation can change the physical distance scale.
                    let changes_metric = match op {
                        Operation::Offset
                        | Operation::Shell
                        | Operation::Bands
                        | Operation::Rotation => false,
                        Operation::Wave | Operation::Bend | Operation::Twist => values.x != 0.,
                        _ => true,
                    };
                    record.filter.w |= u32::from(changes_metric);
                    if (op == Operation::Shell && values.x == 0.)
                        || (op == Operation::Bands && values.y == 0.)
                    {
                        record.edits.z = 1;
                    }
                    styles.extend([Vec4::splat(op as u32 as f32), values]);
                }
            }
            if leaf
                .mask
                .as_ref()
                .is_some_and(|mask| mask.data().2 != [0.; 3])
            {
                record.filter.w = 1;
            }
            record.edits.w = crate::appearance::mask(&mut styles, leaf);
            record.inspect = crate::appearance::diagnostics(&mut styles, leaf, contour.as_deref());
            if let Some(copies) = &leaf.copies {
                if let Some(explicit) = copies.0.copies() {
                    compact[3] += explicit.len();
                    if explicit.is_empty() {
                        record.edits.z = 1;
                    }
                } else if let Item::Shape(s) = &leaf.geometry {
                    let start = styles.len();
                    let group = crate::variants::patterns::encode(&mut styles, s, &copies.0)
                        .expect("compact pattern validated during extraction");
                    if !patterns {
                        counts[group] += 1;
                    }
                    compact[0] += 1;
                    compact[1] += copies.0.replacements().len();
                    compact[2] += (styles.len() - start) * 16;
                    record.inspect.z = start as u32;
                    record.inspect.w = u32::MAX;
                }
            }
            if leaf.effects.is_some_and(|fx| {
                fx.blur.get() > 0.
                    || fx
                        .bloom
                        .is_some_and(|b| b.radius.get() > 0. && b.intensity.get() > 0.)
            }) {
                record.filter.x = 1;
            }
            let material_start = styles.len();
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
                    let detail = leaf.decoration.map_or(Vec4::ZERO, |d| {
                        let (kind, span, depth, count) = d.0.parameters();
                        Vec4::new(
                            kind as u32 as f32,
                            span * scale,
                            depth * scale,
                            count as f32,
                        )
                    });
                    // A negative decoration tag is a proof about both complete
                    // operands. It cannot be inferred from equal sample values.
                    (11, if cancelled { Vec4::NEG_X } else { detail })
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
            if patterns && let Some(copies) = leaf.copies.as_ref().and_then(|c| c.0.copies()) {
                // Use unused parameters on circles, boxes and capsules only.
                // Keep the explicit transforms for analytic derivatives and
                // for the original path if the tile index exceeds capacity.
                let layout = match &leaf.geometry {
                    Item::Shape(s)
                        if !leaf.operand
                            && leaf.edits.is_none()
                            && leaf.mask.is_none()
                            && leaf.effects.is_none()
                            && leaf.stroke.is_none()
                            && leaf.lighting.is_none()
                            && leaf.gradients.is_none()
                            && matches!(
                                leaf.inspection,
                                bevy_sdf_ui::SdfInspection::Paint
                                    | bevy_sdf_ui::SdfInspection::Distance
                            ) =>
                    {
                        crate::variants::patterns::recognize(s, copies)
                    }
                    _ => None,
                };
                if let Some((params, kind)) = layout {
                    record.params = params;
                    counts[kind] += 1;
                } else {
                    counts[5] += 1;
                }
            }
            if leaf.operand && (kind <= 10 || kind >= 15) {
                depth += 1;
                peak = peak.max(depth);
            }
            if !leaf.operand && kind == 10 {
                continue;
            }
            if kind == 9
                && experiment
                    .as_deref()
                    .is_some_and(|e| e.detail() && e.tag(i) == 6)
                && let Some(stroke) = leaf.stroke
                && let StrokeWidth::Scaled(width) = stroke.width
            {
                let v = bounds.to_array();
                record.params.z = crate::variants::lod::deviation(
                    bevy_math::Vec2::new(v[0], v[1]),
                    record.params.truncate().truncate(),
                    bevy_math::Vec2::new(v[2], v[3]),
                ) + width.get() * 0.5
                    + (leaf.aa.0.get() + 1.) / scale;
            }
            if selective {
                let shading_start = [record.style.z, record.style.w]
                    .into_iter()
                    .find(|&v| v != 0)
                    .map_or(styles.len(), |i| i as usize);
                sections.push(Sections {
                    source: leaf.source,
                    start: records.len(),
                    geometry: style_start..material_start,
                    material: material_start..shading_start,
                    shading: shading_start..styles.len(),
                });
            }
            // Disk and rectangle records have no geometry parameters in w.
            // Keep the tag in the snapshot so threshold transitions invalidate paint.
            if kind <= 1
                && let Some(e) = experiment.as_deref().filter(|e| e.detail())
            {
                record.params.w = f32::from(e.tag(i));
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
            if matches!(leaf.geometry, Item::Finish) && !leaf.operand {
                let scaled = hard && local_outline(leaf);
                // Finish records store the number of local spans plus one.
                // Negative means that a local implicit search is required.
                if hard && (scaled || local.is_some()) {
                    features.local_bands = true;
                    record.edges.w = local.as_ref().map_or(-1., |v| v.len() as f32 + 1.);
                }
                if hard && diagnostic(leaf) {
                    let local_metric = anisotropic(leaf);
                    let search = if local_metric {
                        local.is_none()
                    } else {
                        contour.is_none()
                    };
                    // An unsupported field needs only the status overlay.
                    // Keep the projection solver out of otherwise ordinary
                    // stroke pipelines, even with a Probe on that field.
                    features.inspect |= !search || continuous || leaf.approximate;
                    features.implicit |= search && continuous;
                    // Finish has no copy descriptor. Use its free z lane to
                    // carry hard-inspection status and optional test controls.
                    record.inspect.z = 1
                        | (u32::from(leaf.approximate) * 2)
                        | experiment.as_ref().map_or(0, |e| e.inspection_flags())
                        | (u32::from(search && !continuous) * 16)
                        | (u32::from(local_metric) * 32);
                }
                let needs_search = if scaled {
                    local.is_none()
                } else {
                    contour.is_none()
                };
                if needs_search
                    && hard
                    && leaf.stroke.is_some_and(|s| match s.width {
                        StrokeWidth::Scaled(w) => w.get() > 0.,
                        StrokeWidth::Fixed(w) => w.get() > 0.,
                    })
                {
                    features.implicit |= continuous;
                    record.filter.y = if continuous {
                        1
                    } else {
                        bevy_log::warn_once!("SDF implicit stroke precision unresolved for an unbounded field variation");
                        2
                    };
                    record.filter.z = u32::from(leaf.approximate && record.info.z == 0);
                }
                hard = true;
                continuous = true;
            }
            if let Some(spans) = &contour {
                record.params.y = if leaf.approximate && record.info.z == 0 {
                    2.
                } else {
                    1.
                };
                record.info.w = spans.len() as u32;
            }
            record.info.w += local.as_ref().map_or(0, |v| v.len() as u32);
            // filter.z belongs to the implicit solver on Finish records only.
            // Independent shapes can use it for an optional style-buffer index.
            if let Some(extent) = guards.and_then(|g| g[i]) {
                // Tags 1 and 2 are reserved for implicit Finish records.
                // Keep the original stream index across ordered draw splits.
                if tiles {
                    record.filter.y = i as u32 + 3;
                }
                // A compound's shared limit applies only to tile membership.
                // Its individual distances must remain unrestricted.
                if !leaf.operand && matches!(leaf.geometry, Item::Shape(_)) {
                    record.filter.z = styles.len() as u32;
                    styles.push(Vec4::new(
                        extent.min.x,
                        extent.min.y,
                        extent.max.x,
                        extent.max.y,
                    ));
                }
            }
            if tracking {
                paint.push((records.len(), style_start..styles.len()));
            }
            if cropped && !leaf.operand && kind == 12 {
                let center = leaf.inverse.inverse().translation + leaf.origin;
                let origin = (center * 0.5).floor() * 2. - 64.;
                record.params.z = origin.x;
                record.params.w = origin.y;
                if reduced && scale == 0.5 {
                    let w = crate::variants::lod::blur_weights();
                    record.bounds = Vec4::new(w[0], w[1], w[2], 1.);
                }
            }
            records.push(record);
            for span in contour.into_iter().chain(local).flatten() {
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
        let sources = isolated_sources(&mut records);
        let capacity = capacity.min(u64::from(u32::MAX)) as usize;
        // A single large compound must remain indivisible. The smaller
        // working limit bounds the interpreter loop for flat stress scenes.
        let Some(ranges) = ordered_ranges(&records, capacity.min(4096))
            .or_else(|| ordered_ranges(&records, capacity))
        else {
            bevy_log::error_once!("An SDF expression exceeds the device binding limit");
            continue;
        };
        if sources.iter().any(|source| source.len() > capacity) {
            bevy_log::error_once!("SDF filter input exceeds the device binding limit");
            continue;
        }
        let mut evaluation = if bounded {
            Evaluation::Bounds
        } else {
            Evaluation::Full
        };
        if bounded
            && tiles
            && let Some(exp) = experiment.as_deref_mut()
        {
            if tracking {
                let mut snapshot = if let Some(old) = previous.take().filter(|s| s.view == view) {
                    if selective {
                        exp.kinds = old.classify(&records, &styles, &sections);
                    }
                    exp.changes = old.changes(&records, &styles, &paint);
                    old
                } else {
                    exp.invalidate();
                    exp.changes.clear();
                    Snapshot {
                        sections: Vec::new(),
                        view,
                        records: Vec::new(),
                        styles: Vec::new(),
                    }
                };
                snapshot.sections = sections;
                snapshot.records.clone_from(&records);
                snapshot.styles.clone_from(&styles);
                *history = Some(snapshot);
            }
            // A direct draw needs one additional record for the global base.
            // If it cannot fit, use the existing bounds draw without truncation.
            if exp.direct() && ranges.iter().any(|r| r.len() >= capacity) {
                exp.fallback_to_bounds();
            } else if exp.pack_tiles(
                &mut styles,
                leaves[0].origin,
                max_vectors as usize,
                instructions(&records),
            ) {
                if patterns || compact[0] + compact[3] > 0 {
                    exp.record_patterns(counts, compact);
                }
                evaluation = if exp.direct() {
                    Evaluation::Candidates {
                        skip_empty: exp.skips_empty(),
                        detail: exp.detail(),
                        patterns,
                    }
                } else if exp.uses_lists() {
                    Evaluation::Lists
                } else {
                    Evaluation::Mask
                };
            }
        }
        if tracking && !matches!(evaluation, Evaluation::Candidates { .. }) {
            *history = None;
        }
        if let Some(exp) = experiment.as_deref_mut() {
            exp.inspected = features.inspect;
        }
        let style_bytes = styles.len() as u64 * 16;
        if let Some(e) = experiment.as_deref_mut() {
            let headers = if matches!(evaluation, Evaluation::Candidates { .. }) {
                ranges.len()
            } else {
                0
            };
            let count = records.len() + headers + sources.iter().map(Vec::len).sum::<usize>();
            e.uploaded(style_bytes + count as u64 * Record::min_size().get());
        }
        let mut style_buffer = StorageBuffer::from(styles);
        let write = profile.as_ref().map(|_| std::time::Instant::now());
        style_buffer.write_buffer(&device, &queue);
        if let (Some(profile), Some(t)) = (&profile, write) {
            profile.update(|s| {
                s.upload_ns += t.elapsed().as_nanos() as u64;
                s.bytes_uploaded += style_bytes;
            });
        }
        let upload = |records: Vec<Record>| {
            let bytes = records.len() as u64 * Record::min_size().get();
            let mut buffer = StorageBuffer::from(records);
            let write = profile.as_ref().map(|_| std::time::Instant::now());
            buffer.write_buffer(&device, &queue);
            if let (Some(profile), Some(t)) = (&profile, write) {
                profile.update(|s| {
                    s.upload_ns += t.elapsed().as_nanos() as u64;
                    s.bytes_uploaded += bytes;
                });
            }
            device.create_bind_group(
                "sdf scene",
                &cache.get_bind_group_layout(&pipeline.layout),
                &BindGroupEntries::sequential((&buffer, &style_buffer)),
            )
        };
        let filtered = !sources.is_empty();
        let mut passes = Vec::new();
        let inputs = if filtered {
            let Ok(count) = u32::try_from(sources.len()) else {
                continue;
            };
            if count > limits.max_texture_array_layers {
                bevy_log::error_once!("SDF effect layer count exceeds device limits");
                continue;
            }
            let size = Extent3d {
                width: if cropped {
                    128
                } else {
                    target.main_texture().width()
                },
                height: if cropped {
                    128
                } else {
                    target.main_texture().height()
                },
                depth_or_array_layers: count,
            };
            let format = TextureFormat::Rgba16Float;
            let surface = textures.get(
                &device,
                TextureDescriptor {
                    label: Some("SDF isolated shaded surfaces"),
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format,
                    usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                },
            );
            let id = variants.specialize(
                &cache,
                &pipeline,
                (
                    format,
                    peak,
                    if cropped {
                        Stage::PanelSource
                    } else {
                        Stage::Source
                    },
                    features,
                    Evaluation::Full,
                ),
            );
            for (layer, items) in sources.into_iter().enumerate() {
                let view = surface.texture.create_view(&TextureViewDescriptor {
                    dimension: Some(TextureViewDimension::D2),
                    base_array_layer: layer as u32,
                    array_layer_count: Some(1),
                    ..Default::default()
                });
                passes.push(SurfacePass {
                    view,
                    id,
                    group: upload(items),
                });
            }
            let array = surface.texture.create_view(&TextureViewDescriptor {
                dimension: Some(TextureViewDimension::D2Array),
                ..Default::default()
            });
            let sampler = device.create_sampler(&SamplerDescriptor {
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                ..Default::default()
            });
            Some(device.create_bind_group(
                "SDF filter inputs",
                &cache.get_bind_group_layout(&pipeline.surfaces),
                &BindGroupEntries::sequential((&array, &sampler)),
            ))
        } else {
            None
        };
        let entries = leaves
            .iter()
            .filter(|l| !l.operand && matches!(l.geometry, Item::Shape(_) | Item::Finish))
            .count();
        let size = target.main_texture().size();
        let dims = bevy_math::UVec2::new(size.width, size.height);
        let format = target.main_texture_format();
        let mut layer = None;
        let mut stage = if cropped && filtered {
            Stage::PanelComposite
        } else if filtered {
            Stage::Composite
        } else {
            Stage::Direct
        };
        if let Some(exp) = experiment.as_deref_mut().filter(|e| e.persistent()) {
            // Retain only a single unfiltered, full-target layer. Oversized
            // scans must still use the existing bounded submission path.
            if let Some(target_id) = camera.target.clone()
                && camera.viewport.is_none()
                && camera.physical_viewport_size == Some(dims)
                && !filtered
                && ranges.len() == 1
                && bounded
                && (isolated.is_none()
                    || u64::from(size.width) * u64::from(size.height)
                        <= 300_000_000 / (entries.max(1) as u64))
                && matches!(evaluation, Evaluation::Candidates { .. })
            {
                let present = variants.specialize(
                    &cache,
                    &pipeline,
                    (
                        format,
                        1,
                        Stage::Present,
                        ContourFeatures::default(),
                        Evaluation::Full,
                    ),
                );
                let key = (view, target_id, dims, format, present);
                let allocate = || {
                    let texture = device.create_texture(&TextureDescriptor {
                        label: Some("persistent SDF UI"),
                        size,
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: TextureDimension::D2,
                        format: TextureFormat::Rgba32Float,
                        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                        view_formats: &[],
                        texture_binding_view_dimension: None,
                    });
                    let surface = texture.create_view(&TextureViewDescriptor::default());
                    let group = device.create_bind_group(
                        "persistent SDF UI",
                        &cache.get_bind_group_layout(&pipeline.retained),
                        &BindGroupEntries::single(&surface),
                    );
                    ImageLayer {
                        view: surface,
                        group,
                    }
                };
                let mut saved = retained
                    .take()
                    .filter(|l| l.key == key && l.motion.as_ref().map(|m| m.policy) == exp.pan)
                    .unwrap_or_else(|| Layer {
                        key,
                        image: allocate(),
                        motion: None,
                        warp: None,
                        present,
                        valid: Default::default(),
                        regions: Vec::new(),
                    });
                // A skipped or pending draw cannot validate the next frame.
                let valid = saved
                    .valid
                    .swap(false, core::sync::atomic::Ordering::AcqRel);
                if let Some(policy) = exp.pan {
                    if let Some(frame) = crate::variants::motion_frame(leaves) {
                        let id = variants.specialize(
                            &cache,
                            &pipeline,
                            (
                                TextureFormat::Rgba32Float,
                                1,
                                Stage::Reproject,
                                ContourFeatures::default(),
                                Evaluation::Full,
                            ),
                        );
                        // Render the analytic layer while reprojection compiles.
                        let old = saved.motion.take().filter(|h| {
                            valid
                                && cache.get_render_pipeline(id).is_some()
                                && h.current.retain_for(&frame, h.temporary)
                        });
                        let plan = pan_zoom::plan(
                            dims,
                            policy,
                            &frame,
                            old.as_ref().map(|m| &m.current),
                            old.as_ref().and_then(|m| m.other.as_ref().map(|(f, _)| f)),
                            old.as_ref().is_some_and(|m| m.temporary),
                        );
                        let mut spare = None;
                        let mut other = None;
                        saved.warp = None;
                        if let Some(mut history) = old {
                            spare = history.spare.take();
                            other = history.other.take();
                            // On a level switch retain the current image in world
                            // coordinates. Recycle the least recent level first.
                            let switching = policy == pan_zoom::Policy::World
                                && history.current.scale != frame.scale;
                            if switching {
                                let replacement = other
                                    .take()
                                    .map(|(_, image)| image)
                                    .or_else(|| spare.take())
                                    .unwrap_or_else(allocate);
                                let previous = core::mem::replace(&mut saved.image, replacement);
                                other = Some((history.current, previous));
                            }
                            if let Some(map) = plan.mapping {
                                // Never read from the receiving attachment. If
                                // revisiting the alternate level, it is now current.
                                let source = if let Some((_, image)) =
                                    other.as_ref().filter(|_| switching && !plan.other)
                                {
                                    image
                                } else {
                                    let replacement = spare.take().unwrap_or_else(allocate);
                                    spare.insert(core::mem::replace(&mut saved.image, replacement))
                                };
                                let mut params = UniformBuffer::from(map);
                                let start = profile.as_ref().map(|_| std::time::Instant::now());
                                params.write_buffer(&device, &queue);
                                if let (Some(prof), Some(t)) = (&profile, start) {
                                    prof.update(|s| {
                                        s.upload_ns += t.elapsed().as_nanos() as u64;
                                        s.bytes_uploaded += 16;
                                    });
                                }
                                let group = device.create_bind_group(
                                    "SDF motion source",
                                    &cache.get_bind_group_layout(&pipeline.motion),
                                    &BindGroupEntries::sequential((&source.view, &params)),
                                );
                                saved.warp = Some((id, group));
                            }
                        }
                        exp.record_motion(plan.counts, plan.mapping.is_some());
                        saved.motion = Some(Box::new(MotionHistory {
                            policy,
                            current: frame,
                            temporary: plan.counts[3] > 0,
                            other,
                            spare,
                        }));
                        saved.regions = plan.regions;
                        layer = Some(saved);
                        stage = Stage::Retain;
                    }
                } else if let Some(plan) = exp.reuse_plan(valid) {
                    saved.regions = plan.regions;
                    layer = Some(saved);
                    stage = Stage::Retain;
                }
            }
            if layer.is_none() {
                exp.full_redraw();
            }
        }
        let output = if layer.is_some() {
            TextureFormat::Rgba32Float
        } else {
            format
        };
        let id = variants.specialize(
            &cache,
            &pipeline,
            (output, peak, stage, features, evaluation),
        );
        draws.0.insert(
            view,
            ViewDraw {
                entries,
                layer,
                id,
                groups: ranges
                    .into_iter()
                    .map(|range| {
                        let mut chunk = records[range.clone()].to_vec();
                        if matches!(evaluation, Evaluation::Candidates { .. }) {
                            chunk.push(Record {
                                info: UVec4::new(range.start as u32, 0, 0, 0),
                                ..Default::default()
                            });
                        }
                        upload(chunk)
                    })
                    .collect(),
                inputs,
                passes,
            },
        );
    }
    if let (Some(profile), Some(t)) = (profile, started) {
        profile.update(|s| s.prepare_ns = t.elapsed().as_nanos() as u64);
    }
}

// Only visit validated command headers. Payloads remain adjacent for the
// existing polygon, clip, curve and Boolean evaluators.
fn instructions(records: &[Record]) -> impl Iterator<Item = (usize, Option<usize>)> + '_ {
    let mut at = 0;
    core::iter::from_fn(move || {
        let start = at;
        let r = records.get(start)?;
        at += 1 + r.info.y as usize + r.info.w as usize;
        Some((start, r.filter.y.checked_sub(3).map(|id| id as usize)))
    })
}

// A boundary is legal only after a top-level result, including all its
// trailing payload, or after closing the outermost opacity layer.
fn ordered_ranges(records: &[Record], limit: usize) -> Option<Vec<core::ops::Range<usize>>> {
    let mut ranges = Vec::new();
    let (mut start, mut previous, mut index) = (0, 0, 0);
    let mut layers = 0usize;
    while index < records.len() {
        let info = records[index].info;
        index = index.checked_add(1 + info.y as usize + info.w as usize)?;
        if index > records.len() {
            return None;
        }
        match info.x {
            13 => layers += 1,
            14 => layers = layers.checked_sub(1)?,
            10 | 11 => continue,
            _ if info.z == 2 => continue,
            _ => {}
        }
        if layers > 0 {
            continue;
        }
        if index - start > limit {
            if index - previous > limit {
                return None;
            }
            ranges.push(start..previous);
            start = previous;
        }
        previous = index;
    }
    if previous != records.len() {
        return None;
    }
    if start < previous {
        ranges.push(start..previous);
    }
    Some(ranges)
}

// Under a similarity both metrics differ by a single scalar. Otherwise a
// scaled outline is the transformed band around the local exposed contour.
fn local_outline(item: &Leaf) -> bool {
    if item.operand
        || !matches!(item.geometry, Item::Finish)
        || !item
            .stroke
            .is_some_and(|s| matches!(s.width, StrokeWidth::Scaled(w) if w.get()>0.))
    {
        return false;
    }
    anisotropic(item)
}
fn diagnostic(item: &Leaf) -> bool {
    matches!(
        item.inspection,
        bevy_sdf_ui::SdfInspection::Distance | bevy_sdf_ui::SdfInspection::Probe
    )
}
fn anisotropic(item: &Leaf) -> bool {
    let m = item.inverse.matrix2;
    let x = m.x_axis;
    let y = m.y_axis;
    let tolerance = 1e-6 * x.length_squared().max(y.length_squared());
    (x.length_squared() - y.length_squared()).abs() > tolerance || x.dot(y).abs() > tolerance
}

#[derive(Default)]
struct Contours {
    screen: Option<Vec<Span>>,
    stroke: Option<Vec<Span>>,
    cancelled: bool,
}

// Keep screen-space geometry for fill, effects and inspection regardless
// of stroke. Only nonuniform scaled outlines need a second contour set.
fn prepare_contours(items: &[Leaf]) -> Vec<Contours> {
    let mut contours = Vec::with_capacity(items.len());
    for program in items.split_inclusive(|l| !l.operand) {
        let Some(last) = program.last() else { continue };
        let offset = contours.len();
        contours.resize_with(offset + program.len() - 1, Contours::default);
        let mut result = Contours::default();
        if matches!(last.geometry, Item::Finish) {
            result.screen = exposed(program, None, &mut contours[offset..]);
            if local_outline(last) || diagnostic(last) && anisotropic(last) {
                result.stroke = exposed(
                    program,
                    Some(last.inverse * Affine2::from_translation(-last.origin)),
                    &mut contours[offset..],
                );
            }
        }
        contours.push(result);
    }
    contours
}
// Exact structural identity is sufficient for hard cancellation. Entity IDs,
// opacity and paint cannot affect the geometry. A difference is inconclusive:
// keep the full operation even when two boundaries touch at a sample.
fn geometry_steps(program: &[Leaf]) -> impl Iterator<Item = &Leaf> {
    program
        .iter()
        .filter(|l| !matches!(l.geometry, Item::Finish))
}

fn displacement(leaf: &Leaf) -> Option<([u32; 2], &[bevy_sdf_ui::SdfFill], [f32; 3])> {
    leaf.mask
        .as_ref()
        .map(bevy_sdf_ui::SdfMask::data)
        .filter(|(_, _, d)| *d != [0.; 3])
}

fn same_displacement(a: &Leaf, b: &Leaf) -> bool {
    match (displacement(a), displacement(b)) {
        (None, None) => true,
        (Some((size, x, amp)), Some((size_b, y, other)))
            if size == size_b && a.size == b.size && amp == other =>
        {
            x.iter().zip(y).all(|(x, y)| {
                let (x, y) = (x.color(), y.color());
                (amp[0] == 0. || x.red == y.red)
                    && (amp[1] == 0. || x.green == y.green)
                    && (amp[2] == 0. || x.blue == y.blue)
            })
        }
        _ => false,
    }
}

fn edits(leaf: &Leaf) -> &[bevy_sdf::modifiers::Modifier] {
    leaf.edits.as_ref().map_or(&[], |e| e.0.as_slice())
}

fn same_geometry(left: &[Leaf], right: &[Leaf]) -> bool {
    let mut right = geometry_steps(right);
    geometry_steps(left).all(|a| {
        let Some(b) = right.next() else { return false };
        match (&a.geometry, &b.geometry) {
            (Item::Shape(sa), Item::Shape(sb)) => {
                let copies = match (&a.copies, &b.copies) {
                    (Some(x), Some(y)) => {
                        x.0.layout() == y.0.layout()
                            && x.0.replacements() == y.0.replacements()
                            && x.0.copies() == y.0.copies()
                    }
                    (None, None) => true,
                    _ => false,
                };
                sa == sb
                    && a.inverse == b.inverse
                    && a.origin == b.origin
                    && edits(a) == edits(b)
                    && same_displacement(a, b)
                    && copies
            }
            (Item::Combine(x), Item::Combine(y)) => {
                x == y
                    && a.inverse == b.inverse
                    && a.decoration.map(|d| d.0) == b.decoration.map(|d| d.0)
            }
            (Item::Empty, Item::Empty) => true,
            _ => false,
        }
    }) && right.next().is_none()
}

// Sufficient, not necessary: after normalizing the cutter to a unit disk,
// the translated base fits inside a disk of radius max(a.x/b.x,a.y/b.y).
// Bound the center displacement by its L1 length in those coordinates.
// Products in f64 preserve tangency for aligned f32 inputs without an
// epsilon that could erase a nearby sliver.
fn covered_ellipse(base: &[Leaf], cutter: &[Leaf]) -> bool {
    fn ellipse(items: &[Leaf]) -> Option<(&Leaf, f64, f64)> {
        let mut steps = geometry_steps(items);
        let item = steps.next()?;
        if steps.next().is_some()
            || !edits(item).is_empty()
            || item.copies.is_some()
            || displacement(item).is_some()
        {
            return None;
        }
        let (x, y) = match item.geometry {
            Item::Shape(Shape::Ellipse(x, y)) => (x.get(), y.get()),
            Item::Shape(Shape::Circle(r)) => (r.get(), r.get()),
            _ => return None,
        };
        (x > 0. && y > 0.).then_some((item, f64::from(x), f64::from(y)))
    }
    let (Some((a, ax, ay)), Some((b, bx, by))) = (ellipse(base), ellipse(cutter)) else {
        return false;
    };
    if a.inverse.matrix2 != b.inverse.matrix2 || a.origin != b.origin {
        return false;
    }
    let delta = (a.inverse.translation.as_dvec2() - b.inverse.translation.as_dvec2()).abs();
    delta.x * by + delta.y * bx <= bx * by - (ax * by).max(ay * bx)
}

fn exposed(items: &[Leaf], local: Option<Affine2>, prepared: &mut [Contours]) -> Option<Vec<Span>> {
    use bevy_sdf::composition::Boolean;
    let mut stack: Vec<(usize, Option<Boundary>)> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        match &item.geometry {
            Item::Shape(s) if item.operand => {
                let world = Affine2::from_translation(item.origin) * item.inverse.inverse();
                let transform = local.map_or(world, |t| t * world);
                stack.push((
                    i,
                    if item.copies.is_some()
                        || item.edits.is_some()
                        || item.mask.as_ref().is_some_and(|m| m.data().2 != [0.; 3])
                    {
                        None
                    } else {
                        Boundary::new(s, transform)
                    },
                ));
            }
            Item::Empty => stack.push((i, Some(Boundary::empty()))),
            Item::Combine(join) => {
                let (right, b) = stack.pop()?;
                let (left, a) = stack.pop()?;
                let hard = join.strength.get() == 0. && item.decoration.is_none();
                if local.is_none()
                    && hard
                    && matches!(join.operation, Boolean::Subtract | Boolean::Xor)
                {
                    let (base, cutter) = (&items[left..right], &items[right..i]);
                    prepared[i].cancelled = same_geometry(base, cutter)
                        || (join.operation == Boolean::Subtract && covered_ellipse(base, cutter));
                }
                let boundary = if prepared[i].cancelled {
                    Some(Boundary::empty())
                } else if hard {
                    a.zip(b).map(|(a, b)| a.apply(b, join.operation))
                } else {
                    None
                };
                stack.push((left, boundary));
            }
            Item::Finish if !item.operand => {
                return stack.pop()?.1.map(|b| b.exposed());
            }
            _ => {}
        }
    }
    None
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

// A source pass gets precisely one postfix expression, with the original
// operand coordinates, no ancestor clipping and no final opacity.
fn isolated_sources(records: &mut [Record]) -> Vec<Vec<Record>> {
    let mut sources = Vec::new();
    let mut index = 0;
    let mut program = Vec::new();
    while index < records.len() {
        let info = records[index].info;
        let end = index + 1 + info.w as usize;
        if !matches!(info.x, 13 | 14) {
            if info.z == 2 || matches!(info.x, 10 | 11) {
                program.extend_from_slice(&records[index..end]);
            } else {
                if records[index].filter.x != 0 {
                    records[index].filter.x = sources.len() as u32 + 1;
                    let root = program.len();
                    program.extend_from_slice(&records[index..end]);
                    program[root].info.y = 0;
                    program[root].y.w = 1.;
                    program[root].inspect.x = 0;
                    sources.push(core::mem::take(&mut program));
                }
                program.clear();
            }
        }
        index = end + info.y as usize;
    }
    sources
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isolated_surface_keeps_operands_and_drops_final_clip_and_opacity() {
        let mut scene = vec![Record::default(); 7];
        scene[0].info.x = 1;
        scene[1].info.z = 2;
        scene[2].info.z = 2;
        scene[3].info.x = 11;
        scene[4].info = UVec4::new(12, 1, 0, 1);
        scene[4].y.w = 0.5;
        scene[4].filter.x = 1;
        let surfaces = isolated_sources(&mut scene);
        assert_eq!(surfaces.len(), 1);
        let source = &surfaces[0];
        assert_eq!(source.len(), 5);
        assert_eq!(source[0].info.z, 2);
        assert_eq!(source[2].info.x, 11);
        assert_eq!(source[3].info.y, 0);
        assert_eq!(source[3].y.w, 1.);
        assert_eq!(scene[4].y.w, 0.5);
    }
}

#[cfg(test)]
mod submission_tests {
    use super::*;
    #[test]
    fn separate_edit_categories_do_not_depend_on_style_offsets() {
        let section = |base| Sections {
            source: Entity::PLACEHOLDER,
            start: 0,
            geometry: base..base + 1,
            material: base + 1..base + 2,
            shading: base + 2..base + 3,
        };
        let old = Snapshot {
            view: Entity::PLACEHOLDER,
            sections: vec![section(0)],
            records: vec![Record::default()],
            styles: vec![Vec4::ZERO; 3],
        };
        let check = |row: Record, styles: &[Vec4], sections: &[Sections]| {
            old.classify(&[row], styles, sections)
        };
        let mut styles = vec![Vec4::ZERO; 4];
        let mut current = [section(1)];
        assert_eq!(check(Record::default(), &styles, &current), [false; 5]);
        for (i, kind) in [(1, 1), (2, 2), (3, 4)] {
            styles[i] = Vec4::X;
            let mut expected = [false; 5];
            expected[kind] = true;
            assert_eq!(check(Record::default(), &styles, &current), expected);
            styles[i] = Vec4::ZERO;
        }
        let moved = Record {
            x: Vec4::Z,
            ..Default::default()
        };
        assert_eq!(
            check(moved, &styles, &current),
            [true, false, false, false, false]
        );
        current[0].source = Entity::from_raw_u32(7).unwrap();
        assert_eq!(
            check(Record::default(), &styles, &current),
            [false, false, false, true, false]
        );
    }
    #[test]
    fn snapshot_tracks_style_and_clip_payload_changes() {
        let mut records = vec![Record::default(); 4];
        records[0].info.y = 1;
        records[2].info.w = 1;
        let mut styles = vec![Vec4::ZERO; 3];
        let paint = [(0, 1..2), (2, 2..3)];
        let old = Snapshot {
            sections: Vec::new(),
            view: Entity::PLACEHOLDER,
            records: records.clone(),
            styles: styles.clone(),
        };
        assert_eq!(old.changes(&records, &styles, &paint), [false, false]);
        styles[2].y = 0.25;
        assert_eq!(old.changes(&records, &styles, &paint), [false, true]);
        records[1].bounds.x = 16.;
        assert_eq!(old.changes(&records, &styles, &paint), [true, true]);
        styles[2].y = 0.;
        records[3].bounds.y = 7.;
        assert_eq!(old.changes(&records, &styles, &paint), [true, true]);
    }
    #[test]
    fn splits_only_between_complete_draws() {
        let mut scene = Vec::new();
        for (kind, role, extra) in [
            (0, 0, 0),
            (4, 2, 1),
            (0, 0, 0),
            (1, 2, 0),
            (11, 0, 0),
            (12, 0, 0),
            (13, 0, 0),
            (1, 0, 0),
            (14, 0, 0),
        ] {
            scene.push(Record {
                info: UVec4::new(kind, 0, role, extra),
                ..Default::default()
            });
        }
        assert_eq!(ordered_ranges(&scene, 5), Some(vec![0..1, 1..6, 6..9]));
        assert!(ordered_ranges(&scene, 4).is_none());
    }
}
