use core::{
    f32::consts::{FRAC_PI_2, TAU},
    hash::Hash,
    ops::Range,
};

use super::shader_flags::BORDER_ALL;
use crate::clipping::clip_polygon;
use crate::mesh_gradient::{
    compute_physical_axes, CachedSurface, MeshColorEvaluation, ParameterTopology, ParameterVertex,
    QualityState, TopologyKey,
};
use crate::*;
use bevy_asset::*;
use bevy_color::{LinearRgba, Oklaba};
use bevy_ecs::{
    prelude::Component,
    system::{
        lifetimeless::{Read, SRes},
        *,
    },
};
use bevy_math::{
    ops::{cos, hypot, sin},
    FloatOrd, Rect, Vec2,
};
use bevy_math::{Affine2, Mat3, UVec4, Vec2Swizzles, Vec4};
use bevy_mesh::{Indices, VertexBufferLayout};
use bevy_platform::{
    collections::{HashMap, HashSet},
    sync::Arc,
};
use bevy_render::sync_world::MainEntity;
use bevy_render::{
    render_phase::*,
    render_resource::{binding_types::uniform_buffer, *},
    renderer::{RenderDevice, RenderQueue},
    view::*,
    Extract, ExtractSchedule, Render, RenderSystems,
};
use bevy_render::{GpuResourceAppExt, RenderStartup};
use bevy_shader::{load_shader_library, Shader, ShaderDefVal};
use bevy_ui::{
    BackgroundGradient, BorderGradient, CalculatedClipRect, ColorStop, ComputedUiRenderTargetInfo,
    ConicGradient, Gradient, InterpolationColorSpace, LinearGradient, MeshGradient, RadialGradient,
    Val, ValContext, MAX_MESH_GRADIENT_DIMENSION,
};
use bevy_utils::default;
use bytemuck::{cast_slice, Pod, Zeroable};
use tracing::warn;

pub struct GradientPlugin;

impl Plugin for GradientPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "gradient_color.wesl");
        embedded_asset!(app, "gradient.wesl");
        embedded_asset!(app, "mesh_gradient.wesl");

        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .add_render_command::<TransparentUi, DrawGradientFns>()
                .add_render_command::<TransparentUi, DrawMeshGradientFns>()
                .init_resource::<ExtractedGradients>()
                .init_resource::<MeshGradientSurfaceCache>()
                .init_gpu_resource::<MeshGradientBindingCache>()
                .init_gpu_resource::<GpuMeshTopologyCache>()
                .init_gpu_resource::<GradientMeta>()
                .init_gpu_resource::<SpecializedRenderPipelines<GradientPipeline>>()
                .add_systems(
                    RenderStartup,
                    (init_gradient_pipeline, reset_mesh_gradient_gpu),
                )
                .add_systems(
                    ExtractSchedule,
                    extract_gradients
                        .in_set(RenderUiSystems::ExtractGradient)
                        .after(extract_uinode_styles),
                )
                .add_systems(
                    Render,
                    (
                        queue_gradient.in_set(RenderSystems::Queue),
                        (prepare_gradient, prepare_mesh_gradients)
                            .in_set(RenderSystems::PrepareBindGroups),
                    ),
                );
        }
    }
}

#[derive(Component)]
pub struct GradientBatch {
    pub range: Range<u32>,
}

#[derive(Resource)]
pub struct GradientMeta {
    vertices: RawBufferVec<UiGradientVertex>,
    indices: RawBufferVec<u32>,
    view_bind_group: Option<BindGroup>,
}

impl Default for GradientMeta {
    fn default() -> Self {
        Self {
            vertices: RawBufferVec::new(BufferUsages::VERTEX),
            indices: RawBufferVec::new(BufferUsages::INDEX),
            view_bind_group: None,
        }
    }
}

#[derive(Resource)]
pub struct GradientPipeline {
    pub view_layout: BindGroupLayoutDescriptor,
    pub mesh_layout: BindGroupLayoutDescriptor,
    pub mesh_clipped_layout: BindGroupLayoutDescriptor,
    pub shader: Handle<Shader>,
    pub mesh_shader: Handle<Shader>,
}

pub fn init_gradient_pipeline(mut commands: Commands, asset_server: Res<AssetServer>) {
    let view_layout = BindGroupLayoutDescriptor::new(
        "ui_gradient_view_layout",
        &BindGroupLayoutEntries::single(
            ShaderStages::VERTEX_FRAGMENT,
            uniform_buffer::<ViewUniform>(true),
        ),
    );
    let mesh_layout = BindGroupLayoutDescriptor::new(
        "ui_mesh_gradient_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::VERTEX_FRAGMENT,
            (
                uniform_buffer::<MeshGradientPointsUniform>(false),
                uniform_buffer::<MeshGradientStyleUniform>(false),
            ),
        ),
    );
    let mesh_clipped_layout = BindGroupLayoutDescriptor::new(
        "ui_mesh_gradient_clipped_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::VERTEX_FRAGMENT,
            (
                uniform_buffer::<MeshGradientPointsUniform>(false),
                uniform_buffer::<MeshGradientStyleUniform>(false),
                uniform_buffer::<MeshGradientClipUniform>(false),
            ),
        ),
    );

    commands.insert_resource(GradientPipeline {
        view_layout,
        mesh_layout,
        mesh_clipped_layout,
        shader: load_embedded_asset!(asset_server.as_ref(), "gradient.wesl"),
        mesh_shader: load_embedded_asset!(asset_server.as_ref(), "mesh_gradient.wesl"),
    });
}

pub fn compute_gradient_line_length(angle: f32, size: Vec2) -> f32 {
    let center = 0.5 * size;
    let v = Vec2::new(sin(angle), -cos(angle));

    let (pos_corner, neg_corner) = if v.x >= 0.0 && v.y <= 0.0 {
        (size.with_y(0.), size.with_x(0.))
    } else if v.x >= 0.0 && v.y > 0.0 {
        (size, Vec2::ZERO)
    } else if v.x < 0.0 && v.y <= 0.0 {
        (Vec2::ZERO, size)
    } else {
        (size.with_x(0.), size.with_y(0.))
    };

    let t_pos = (pos_corner - center).dot(v);
    let t_neg = (neg_corner - center).dot(v);

    (t_pos - t_neg).abs()
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct UiGradientPipelineKey {
    anti_alias: bool,
    color_space: InterpolationColorSpace,
    mesh: Option<MeshColorEvaluation>,
    mesh_border: bool,
    mesh_clipped: bool,
    mesh_flipped: bool,
    pub target_format: TextureFormat,
}

// Leave headroom for extrapolation, interpolation and edge snapping.
const MESH_COMPONENT_LIMIT: f32 = f32::MAX / 128.;

// Mesh hues are unwrapped before upload, so both paths share a shader and limits.
struct MeshColorInfo {
    shader: InterpolationColorSpace,
    limits: [f32; 3],
}

impl From<InterpolationColorSpace> for MeshColorInfo {
    fn from(space: InterpolationColorSpace) -> Self {
        use InterpolationColorSpace::*;
        // Reserve headroom for nonlinear RGB conversion. Hue wraps before interpolation.
        let (shader, limits) = match space {
            LinearRgba => (LinearRgba, [MESH_COMPONENT_LIMIT; 3]),
            Srgba => (Srgba, [1e14; 3]),
            Oklaba => (Oklaba, [1e11; 3]),
            Oklcha | OklchaLong => (Oklcha, [1e11, 1e11, f32::MAX]),
            Hsla | HslaLong => (Hsla, [f32::MAX, 1e6, 1e6]),
            Hsva | HsvaLong => (Hsva, [f32::MAX, 1e6, 1e6]),
            Okhsla | OkhslaLong => (
                Okhsla,
                [f32::MAX, MESH_COMPONENT_LIMIT, MESH_COMPONENT_LIMIT],
            ),
        };
        Self { shader, limits }
    }
}

impl UiGradientPipelineKey {
    fn canonicalize(mut self) -> Self {
        if self.mesh.is_some() {
            self.color_space = MeshColorInfo::from(self.color_space).shader;
        }
        self
    }
}

fn build_mesh_gradient_primitive_state(is_mesh: bool, flipped: bool) -> PrimitiveState {
    PrimitiveState {
        // Mirroring reverses the clockwise winding of UI triangles.
        front_face: if flipped {
            FrontFace::Ccw
        } else {
            FrontFace::Cw
        },
        cull_mode: is_mesh.then_some(Face::Back),
        ..default()
    }
}

fn build_gradient_shader_defs(key: UiGradientPipelineKey) -> Vec<ShaderDefVal> {
    let color_space = match key.color_space {
        InterpolationColorSpace::Oklaba => "IN_OKLAB",
        InterpolationColorSpace::Oklcha => "IN_OKLCH",
        InterpolationColorSpace::OklchaLong => "IN_OKLCH_LONG",
        InterpolationColorSpace::Okhsla => "IN_OKHSL",
        InterpolationColorSpace::OkhslaLong => "IN_OKHSL_LONG",
        InterpolationColorSpace::Srgba => "IN_SRGB",
        InterpolationColorSpace::LinearRgba => "IN_LINEAR_RGB",
        InterpolationColorSpace::Hsla => "IN_HSL",
        InterpolationColorSpace::HslaLong => "IN_HSL_LONG",
        InterpolationColorSpace::Hsva => "IN_HSV",
        InterpolationColorSpace::HsvaLong => "IN_HSV_LONG",
    };

    let mut shader_defs = vec![color_space.into()];
    if key.anti_alias {
        shader_defs.push("ANTI_ALIAS".into());
    }
    let Some(evaluation) = key.mesh else {
        return shader_defs;
    };

    if key.color_space.is_hue_based() {
        shader_defs.push("HUE_COLOR".into());
    }
    let interpolation = match evaluation {
        MeshColorEvaluation::Bilinear => "BILINEAR_COLOR",
        MeshColorEvaluation::Vertex => "VERTEX_COLOR",
        MeshColorEvaluation::Bicubic => "BICUBIC_COLOR",
    };
    shader_defs.push(interpolation.into());
    if key.mesh_border {
        shader_defs.push("MESH_BORDER".into());
    }
    if key.mesh_clipped {
        shader_defs.push("MESH_CLIPPED".into());
    }
    shader_defs
}

impl SpecializedRenderPipeline for GradientPipeline {
    type Key = UiGradientPipelineKey;

    fn specialize(&self, key: Self::Key) -> RenderPipelineDescriptor {
        let vertex_layout = if key.mesh.is_some() {
            VertexBufferLayout::from_vertex_formats(
                VertexStepMode::Vertex,
                vec![VertexFormat::Uint32x2],
            )
        } else {
            VertexBufferLayout::from_vertex_formats(
                VertexStepMode::Vertex,
                vec![
                    // position
                    VertexFormat::Float32x3,
                    // uv
                    VertexFormat::Float32x2,
                    // flags
                    VertexFormat::Uint32,
                    // border radius x values (top left, top right, bottom right, bottom left)
                    VertexFormat::Float32x4,
                    // border radius y values (top left, top right, bottom right, bottom left)
                    VertexFormat::Float32x4,
                    // border
                    VertexFormat::Float32x4,
                    // size
                    VertexFormat::Float32x2,
                    // point
                    VertexFormat::Float32x2,
                    // start_point
                    VertexFormat::Float32x2,
                    // dir
                    VertexFormat::Float32x2,
                    // start_color
                    VertexFormat::Float32x4,
                    // start_len
                    VertexFormat::Float32,
                    // end_len
                    VertexFormat::Float32,
                    // end color
                    VertexFormat::Float32x4,
                    // hint
                    VertexFormat::Float32,
                ],
            )
        };
        let shader_defs = build_gradient_shader_defs(key);

        let shader = if key.mesh.is_some() {
            self.mesh_shader.clone()
        } else {
            self.shader.clone()
        };
        RenderPipelineDescriptor {
            vertex: VertexState {
                shader: shader.clone(),
                shader_defs: shader_defs.clone(),
                buffers: vec![vertex_layout],
                ..default()
            },
            fragment: Some(FragmentState {
                shader,
                shader_defs,
                targets: vec![Some(ColorTargetState {
                    format: key.target_format,
                    blend: Some(BlendState::ALPHA_BLENDING),
                    write_mask: ColorWrites::ALL,
                })],
                ..default()
            }),
            layout: if key.mesh.is_some() {
                vec![
                    self.view_layout.clone(),
                    if key.mesh_clipped {
                        self.mesh_clipped_layout.clone()
                    } else {
                        self.mesh_layout.clone()
                    },
                ]
            } else {
                vec![self.view_layout.clone()]
            },
            label: Some(if key.mesh.is_some() {
                "ui_mesh_gradient_pipeline".into()
            } else {
                "ui_gradient_pipeline".into()
            }),
            primitive: build_mesh_gradient_primitive_state(key.mesh.is_some(), key.mesh_flipped),
            ..default()
        }
    }
}

pub enum ResolvedGradient {
    Linear { angle: f32 },
    Conic { center: Vec2, start: f32 },
    Radial { center: Vec2, size: Vec2 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MeshGradientId {
    main_entity: MainEntity,
    layer: u32,
    border: bool,
}

enum ExtractedPaint {
    Stops(Gradient),
    Mesh(ResolvedMeshGradient),
}

struct ResolvedMeshGradient {
    color_space: InterpolationColorSpace,
    max_position: f32,
    id: MeshGradientId,
    evaluation: MeshColorEvaluation,
}

struct SurfaceEntry {
    surface: CachedSurface,
    // Keep hues wrapped here. Their winding depends on the entire grid.
    colors: Box<[Vec4]>,
}

#[derive(Resource, Default)]
pub(crate) struct MeshGradientSurfaceCache {
    entries: HashMap<MeshGradientId, SurfaceEntry>,
}

impl MeshGradientSurfaceCache {
    fn resolve(&mut self, id: MeshGradientId, mesh: &MeshGradient) -> Option<ResolvedMeshGradient> {
        use InterpolationColorSpace::*;
        let space = mesh.color_space();
        let info = MeshColorInfo::from(space);
        let len = mesh.points().len();
        let cache_len = match info.shader {
            Okhsla | Oklaba => len,
            LinearRgba if len >= 64 => len,
            _ => 0,
        };
        let (entry, max_position) = match self.entries.entry(id) {
            Entry::Vacant(slot) => {
                let mut colors = vec![Vec4::ZERO; cache_len].into_boxed_slice();
                let max_position = validate_mesh_points(mesh, &info, &mut colors, None)?;
                (
                    slot.insert(SurfaceEntry {
                        surface: CachedSurface::new(mesh),
                        colors,
                    }),
                    max_position,
                )
            }
            Entry::Occupied(mut slot) => {
                let entry = slot.get_mut();
                let previous = entry.surface.grid();
                let reusable = cache_len != 0
                    && entry.colors.len() == cache_len
                    && previous.color_space() == space;
                if entry.colors.len() != cache_len {
                    entry.colors = vec![Vec4::ZERO; cache_len].into_boxed_slice();
                }
                let Some(max_position) = validate_mesh_points(
                    mesh,
                    &info,
                    &mut entry.colors,
                    reusable.then_some(previous),
                ) else {
                    // A rejected edit may have overwritten part of the old color buffer.
                    slot.remove();
                    return None;
                };
                entry.surface.update(mesh);
                (slot.into_mut(), max_position)
            }
        };
        Some(ResolvedMeshGradient {
            id,
            max_position,
            color_space: space,
            evaluation: entry.surface.evaluation(),
        })
    }

    fn retain(&mut self, active: &HashSet<MeshGradientId>) {
        self.entries.retain(|id, _| active.contains(id));
    }
}

fn read_color_components(color: bevy_color::Color) -> [f32; 4] {
    use bevy_color::{Color, ColorToComponents};
    match color {
        Color::Srgba(color) => color.to_f32_array(),
        Color::LinearRgba(color) => color.to_f32_array(),
        Color::Hsla(color) => color.to_f32_array(),
        Color::Hsva(color) => color.to_f32_array(),
        Color::Hwba(color) => color.to_f32_array(),
        Color::Laba(color) => color.to_f32_array(),
        Color::Lcha(color) => color.to_f32_array(),
        Color::Oklaba(color) => color.to_f32_array(),
        Color::Oklcha(color) => color.to_f32_array(),
        Color::Xyza(color) => color.to_f32_array(),
        Color::Okhsla(color) => color.to_f32_array(),
        Color::Okhsva(color) => color.to_f32_array(),
        Color::Okhwba(color) => color.to_f32_array(),
    }
}

fn can_render_mesh(max_position: f32, size: Vec2, transform: Affine2) -> bool {
    if !size.is_finite()
        || !transform.is_finite()
        || transform.translation.abs().max_element() > MESH_COMPONENT_LIMIT
    {
        return false;
    }
    let [x, y] = compute_physical_axes(size, transform.matrix2);
    let scale = (x.abs() + y.abs())
        .max_element()
        .max(size.max_element() as f64)
        .max(1.);
    f64::from(max_position.max(1.)) * scale <= f64::from(MESH_COMPONENT_LIMIT)
}

// Only the position limit needs rechecking when layout changes.
fn validate_mesh_points(
    mesh: &MeshGradient,
    info: &MeshColorInfo,
    colors: &mut [Vec4],
    previous: Option<&MeshGradient>,
) -> Option<f32> {
    let mut max_position = 0.0_f32;
    let space = mesh.color_space();
    let limits = info.limits;
    for (index, point) in mesh.points().iter().enumerate() {
        if !point.position.is_finite() {
            return None;
        }
        max_position = max_position.max(point.position.abs().max_element());
        if previous.is_some_and(|grid| grid.points()[index].color == point.color) {
            continue;
        }
        // Conversion can hide non-finite inputs, such as a NaN hue at black.
        if !read_color_components(point.color)
            .into_iter()
            .all(f32::is_finite)
        {
            return None;
        }
        let [a, b, c, alpha] = space.to_components(point.color);
        if !(a.abs() <= limits[0]
            && b.abs() <= limits[1]
            && c.abs() <= limits[2]
            && (0.0..=1.0).contains(&alpha))
        {
            return None;
        }
        if let Some(slot) = colors.get_mut(index) {
            *slot = Vec4::new(a, b, c, alpha);
        }
        if info.shader == InterpolationColorSpace::Okhsla {
            // The shader also samples a lightness/chroma fallback for saturated blues.
            let lab = Oklaba::from(point.color);
            if ![lab.lightness, lab.a, lab.b]
                .iter()
                .all(|v| v.abs() <= 1e11 / 16.)
            {
                return None;
            }
        }
    }
    (max_position <= MESH_COMPONENT_LIMIT).then_some(max_position)
}

pub struct ExtractedGradient {
    paint: ExtractedPaint,
    pub node_type: NodeType,
    pub target: ComputedUiRenderTargetInfo,
}

/// A render-world resource that stores all gradients in the scene.
#[derive(Resource, Default)]
pub struct ExtractedGradients {
    /// The list of gradients grouped by their main-world entity.
    ///
    /// This is a two-level data structure so that we can quickly remove all
    /// gradients associated with a main-world entity when it changes.
    pub items: MainEntityHashMap<EntityIndexMap<ExtractedGradient>>,
    pub changed_this_frame: MainEntityHashSet,
}

impl ExtractedGradients {
    // Fully clipped meshes stay cached even when omitted from the render phase.
    fn mesh_ids(&self) -> impl Iterator<Item = MeshGradientId> + '_ {
        self.items
            .values()
            .flat_map(|gradients| gradients.values())
            .filter_map(|gradient| match &gradient.paint {
                ExtractedPaint::Mesh(mesh) => Some(mesh.id),
                _ => None,
            })
    }
}

// Interpolate implicit stops (where position is `f32::NAN`)
// If the first and last stops are implicit set them to the `min` and `max` values
// so that we always have explicit start and end points to interpolate between.
fn interpolate_color_stops(stops: &mut [(LinearRgba, f32, f32)], min: f32, max: f32) {
    if stops[0].1.is_nan() {
        stops[0].1 = min;
    }
    if stops.last().unwrap().1.is_nan() {
        stops.last_mut().unwrap().1 = max;
    }

    let mut i = 1;

    while i < stops.len() - 1 {
        let point = stops[i].1;
        if point.is_nan() {
            let start = i;
            let mut end = i + 1;
            while end < stops.len() - 1 && stops[end].1.is_nan() {
                end += 1;
            }
            let start_point = stops[start - 1].1;
            let end_point = stops[end].1;
            let steps = end - start;
            let step = (end_point - start_point) / (steps + 1) as f32;
            for j in 0..steps {
                stops[i + j].1 = start_point + step * (j + 1) as f32;
            }
            i = end;
        }
        i += 1;
    }
}

fn compute_color_stops(
    stops: &[ColorStop],
    context: &ValContext,
    length: f32,
    scratch: &mut Vec<(LinearRgba, f32, f32)>,
) -> Vec<(LinearRgba, f32, f32)> {
    let mut extracted_color_stops = vec![];

    // resolve the physical distances of explicit stops and sort them
    scratch.extend(stops.iter().filter_map(|stop| {
        stop.point
            .resolve(context, length)
            .ok()
            .map(|physical_point| (stop.color.to_linear(), physical_point, stop.hint))
    }));
    scratch.sort_by_key(|(_, point, _)| FloatOrd(*point));

    let min = scratch
        .first()
        .map(|(_, min, _)| *min)
        .unwrap_or(0.)
        .min(0.);

    // get the position of the last explicit stop and use the full length of the gradient if no explicit stops
    let max = scratch
        .last()
        .map(|(_, max, _)| *max)
        .unwrap_or(length)
        .max(length);

    let mut sorted_stops_drain = scratch.drain(..);

    // Fill the extracted color stops buffer
    extracted_color_stops.extend(stops.iter().map(|stop| {
        if stop.point == Val::Auto {
            (stop.color.to_linear(), f32::NAN, stop.hint)
        } else {
            sorted_stops_drain.next().unwrap()
        }
    }));

    interpolate_color_stops(&mut extracted_color_stops, min, max);

    extracted_color_stops
}

pub fn extract_gradients(
    mut commands: Commands,
    mut extracted_gradients: ResMut<ExtractedGradients>,
    mut surface_cache: ResMut<MeshGradientSurfaceCache>,
    mut warned_invalid_mesh: Local<bool>,
    changed_gradients_query: Extract<
        Query<
            (
                Entity,
                &ComputedUiRenderTargetInfo,
                AnyOf<(&BackgroundGradient, &BorderGradient)>,
            ),
            Or<(
                Changed<ComputedUiRenderTargetInfo>,
                Changed<BackgroundGradient>,
                Changed<BorderGradient>,
            )>,
        >,
    >,
    gradients_query: Extract<
        Query<(
            Entity,
            &ComputedUiRenderTargetInfo,
            AnyOf<(&BackgroundGradient, &BorderGradient)>,
        )>,
    >,
    (
        mut removed_computed_ui_render_target_info_query,
        mut removed_background_gradient_query,
        mut removed_border_gradient_query,
    ): (
        Extract<RemovedComponents<ComputedUiRenderTargetInfo>>,
        Extract<RemovedComponents<BackgroundGradient>>,
        Extract<RemovedComponents<BorderGradient>>,
    ),
    mut removed_gradients: Local<MainEntityHashSet>,
) {
    extracted_gradients.changed_this_frame.clear();
    removed_gradients.extend(
        removed_computed_ui_render_target_info_query
            .read()
            .chain(removed_background_gradient_query.read())
            .chain(removed_border_gradient_query.read())
            .map(MainEntity::from),
    );

    for (entity, target, (node_gradient, border_gradient)) in changed_gradients_query.iter().chain(
        gradients_query
            .iter_many(removed_gradients.iter().map(ContainsEntity::entity))
            .flatten(),
    ) {
        let main_entity = MainEntity::from(entity);

        if !extracted_gradients.changed_this_frame.insert(main_entity) {
            continue;
        }
        if node_gradient.is_none() && border_gradient.is_none() {
            if let Some(mut gradients) = extracted_gradients.items.remove(&main_entity) {
                for (render_entity, _) in gradients.drain(..) {
                    commands.entity(render_entity).despawn();
                }
            }
            continue;
        }

        let gradients_map = extracted_gradients.items.entry(main_entity).or_default();
        let mut gradient_count = 0;

        for (node_gradients, node_type) in [
            (node_gradient.map(|g| &g.0), NodeType::Rect),
            (border_gradient.map(|g| &g.0), NodeType::Border(BORDER_ALL)),
        ]
        .iter()
        .filter_map(|(gradients, node_type)| gradients.map(|gradients| (gradients, *node_type)))
        {
            for (layer, gradient) in node_gradients.iter().enumerate() {
                if gradient.is_empty() {
                    continue;
                }

                let paint = match gradient {
                    Gradient::Mesh(mesh) => {
                        let id = MeshGradientId {
                            main_entity,
                            layer: layer as u32,
                            border: matches!(node_type, NodeType::Border(_)),
                        };
                        let Some(resolved) = surface_cache.resolve(id, mesh) else {
                            if !*warned_invalid_mesh {
                                warn!("Skipping invalid mesh gradient on {main_entity:?}, layer {layer}");
                                *warned_invalid_mesh = true;
                            }
                            continue;
                        };
                        ExtractedPaint::Mesh(resolved)
                    }
                    _ => ExtractedPaint::Stops(gradient.clone()),
                };
                let extracted_gradient = ExtractedGradient {
                    paint,
                    node_type,
                    target: *target,
                };

                if let Some((render_entity, gradient)) = gradients_map.get_index_mut(gradient_count)
                {
                    if matches!(gradient.paint, ExtractedPaint::Mesh(_)) {
                        commands.entity(*render_entity).remove::<MeshGradientGpu>();
                    }
                    *gradient = extracted_gradient;
                } else {
                    gradients_map.insert(commands.spawn_empty().id(), extracted_gradient);
                }

                gradient_count += 1;
            }
        }

        // Despawn the retained entries that no longer correspond to a gradient
        for (render_entity, _) in gradients_map.drain(gradient_count..) {
            commands.entity(render_entity).despawn();
        }

        if gradients_map.is_empty() {
            extracted_gradients.items.remove(&main_entity);
        }
    }

    for main_entity in removed_gradients.drain() {
        if gradients_query.contains(main_entity.entity()) {
            continue;
        }
        let Some(mut extracted_nodes) = extracted_gradients.items.remove(&main_entity) else {
            continue;
        };
        for (render_entity, _) in extracted_nodes.drain(..) {
            commands.entity(render_entity).despawn();
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "it's a system that needs a lot of them"
)]
pub fn queue_gradient(
    extracted_gradients: Res<ExtractedGradients>,
    extracted_layout: Res<ExtractedUiLayout>,
    gradients_pipeline: Res<GradientPipeline>,
    mut pipelines: ResMut<SpecializedRenderPipelines<GradientPipeline>>,
    mut transparent_render_phases: ResMut<ViewSortedRenderPhases<TransparentUi>>,
    render_views: Query<(&UiCameraView, Option<&UiAntiAlias>), With<ExtractedView>>,
    camera_views: Query<&ExtractedView>,
    pipeline_cache: Res<PipelineCache>,
    draw_functions: Res<DrawFunctions<TransparentUi>>,
) {
    let draw_function = draw_functions.read().id::<DrawGradientFns>();
    let mesh_draw_function = draw_functions.read().id::<DrawMeshGradientFns>();
    let mut current_camera_entity = Entity::PLACEHOLDER;
    let mut current_phase = None;

    for (main_entity, sub_gradients) in extracted_gradients.items.iter() {
        let Some(layout) = extracted_layout.layout.get(main_entity) else {
            continue;
        };

        if !layout.visible {
            continue;
        }

        if current_camera_entity != layout.extracted_camera {
            current_phase = render_views.get(layout.extracted_camera).ok().and_then(
                |(default_camera_view, ui_anti_alias)| {
                    camera_views
                        .get(default_camera_view.0)
                        .ok()
                        .and_then(|view| {
                            transparent_render_phases
                                .get_mut(&view.retained_view_entity)
                                .map(|transparent_phase| {
                                    (view.target_format, ui_anti_alias, transparent_phase)
                                })
                        })
                },
            );
            current_camera_entity = layout.extracted_camera;
        }

        let Some((target_format, ui_anti_alias, transparent_phase)) = current_phase.as_mut() else {
            continue;
        };
        for (render_entity, gradient) in sub_gradients.iter() {
            let (mesh, mesh_clipped, color_space) = match &gradient.paint {
                ExtractedPaint::Mesh(mesh) => {
                    let Ok(rects) = mesh_clip_rects(layout) else {
                        continue;
                    };
                    if layout.uinode.is_empty()
                        || !can_render_mesh(mesh.max_position, layout.uinode.size, layout.transform)
                    {
                        continue;
                    }
                    (Some(mesh.evaluation), rects.is_some(), mesh.color_space)
                }
                ExtractedPaint::Stops(stops) => (None, false, stops.get_color_space()),
            };
            let is_mesh = mesh.is_some();
            let pipeline = pipelines.specialize(
                &pipeline_cache,
                &gradients_pipeline,
                UiGradientPipelineKey {
                    anti_alias: matches!(ui_anti_alias, None | Some(UiAntiAlias::On)),
                    color_space,
                    mesh,
                    mesh_border: is_mesh && matches!(gradient.node_type, NodeType::Border(_)),
                    mesh_clipped,
                    mesh_flipped: is_mesh
                        && layout.transform.matrix2.determinant().is_sign_negative(),
                    target_format: *target_format,
                }
                .canonicalize(),
            );

            transparent_phase.add_transient(TransparentUi {
                draw_function: if is_mesh {
                    mesh_draw_function
                } else {
                    draw_function
                },
                pipeline,
                entity: (*render_entity, *main_entity),
                sort_key: FloatOrd(
                    layout.stack_index as f32
                        + match gradient.node_type {
                            NodeType::Rect | NodeType::Inverted => stack_z_offsets::GRADIENT,
                            NodeType::Border(_) => stack_z_offsets::BORDER_GRADIENT,
                        },
                ),
                batch_range: 0..0,
                extra_index: PhaseItemExtraIndex::None,
                indexed: true,
            });
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct UiGradientVertex {
    position: [f32; 3],
    uv: [f32; 2],
    flags: u32,
    radius: [[f32; 4]; 2],
    border: [f32; 4],
    size: [f32; 2],
    point: [f32; 2],
    g_start: [f32; 2],
    g_dir: [f32; 2],
    start_color: [f32; 4],
    start_len: f32,
    end_len: f32,
    end_color: [f32; 4],
    hint: f32,
}

pub fn prepare_gradient(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    render_queue: Res<RenderQueue>,
    pipeline_cache: Res<PipelineCache>,
    mut ui_meta: ResMut<GradientMeta>,
    extracted_gradients: Res<ExtractedGradients>,
    extracted_geometry: Res<ExtractedUiLayout>,
    view_uniforms: Res<ViewUniforms>,
    gradients_pipeline: Res<GradientPipeline>,
    mut phases: ResMut<ViewSortedRenderPhases<TransparentUi>>,
    mut previous_len: Local<usize>,
) {
    if extracted_gradients.items.is_empty() || extracted_geometry.layout.is_empty() {
        return;
    }

    if let Some(view_binding) = view_uniforms.uniforms.binding() {
        let mut batches: Vec<(Entity, GradientBatch)> = Vec::with_capacity(*previous_len);

        ui_meta.vertices.clear();
        ui_meta.indices.clear();
        ui_meta.view_bind_group = Some(render_device.create_bind_group(
            "gradient_view_bind_group",
            &pipeline_cache.get_bind_group_layout(&gradients_pipeline.view_layout),
            &BindGroupEntries::single(view_binding),
        ));

        // Buffer indexes
        let mut vertices_index = 0;
        let mut indices_index = 0;
        let mut sorted_stops = vec![];

        for ui_phase in phases.values_mut() {
            for item_index in 0..ui_phase.items.len() {
                let item = &mut ui_phase.items[item_index];
                if let Some(gradient) = extracted_gradients
                    .items
                    .get(&item.main_entity())
                    .and_then(|subgradients| subgradients.get(&item.entity()))
                {
                    let Some(geometry) = extracted_geometry.layout.get(&item.main_entity()) else {
                        continue;
                    };
                    let uinode = &geometry.uinode;
                    if uinode.is_empty() {
                        continue;
                    }

                    let ExtractedPaint::Stops(stops) = &gradient.paint else {
                        *item.batch_range_mut() = item_index as u32..item_index as u32 + 1;
                        continue;
                    };
                    let context = ValContext::new(
                        gradient.target.scale_factor(),
                        gradient.target.physical_size().as_vec2(),
                        uinode.em_size,
                        uinode.rem_size,
                    );
                    let color_space = stops.get_color_space();
                    let (stops, resolved_gradient) = if let Some(color) = stops.get_single() {
                        // With a single color stop there's no gradient, fill the node with the color
                        let length = compute_gradient_line_length(0.0, uinode.size);
                        (
                            compute_color_stops(
                                &[
                                    ColorStop::new(color, Val::Percent(0.0)),
                                    ColorStop::new(color, Val::Percent(100.0)),
                                ],
                                &context,
                                length,
                                &mut sorted_stops,
                            ),
                            ResolvedGradient::Linear { angle: 0.0 },
                        )
                    } else {
                        match stops {
                            Gradient::Mesh(_) => unreachable!(),
                            Gradient::Linear(LinearGradient { angle, stops, .. }) => {
                                let length = compute_gradient_line_length(*angle, uinode.size);
                                (
                                    compute_color_stops(stops, &context, length, &mut sorted_stops),
                                    ResolvedGradient::Linear { angle: *angle },
                                )
                            }
                            Gradient::Radial(RadialGradient {
                                position: center,
                                shape,
                                stops,
                                ..
                            }) => {
                                let center = center.resolve(&context, uinode.size);
                                let size = shape.resolve(&context, uinode.size, center);
                                (
                                    compute_color_stops(stops, &context, size.x, &mut sorted_stops),
                                    ResolvedGradient::Radial { center, size },
                                )
                            }
                            Gradient::Conic(ConicGradient {
                                start,
                                position: center,
                                stops,
                                ..
                            }) => {
                                let center = center.resolve(&context, uinode.size);

                                // sort the explicit stops
                                sorted_stops.extend(stops.iter().filter_map(|stop| {
                                    stop.angle.map(|angle| {
                                        (stop.color.to_linear(), angle.clamp(0., TAU), stop.hint)
                                    })
                                }));
                                sorted_stops.sort_by_key(|(_, angle, _)| FloatOrd(*angle));
                                let mut sorted_stops_drain = sorted_stops.drain(..);

                                // fill the extracted stops buffer
                                let mut extracted_color_stops: Vec<_> = stops
                                    .iter()
                                    .map(|stop| {
                                        if stop.angle.is_none() {
                                            (stop.color.to_linear(), f32::NAN, stop.hint)
                                        } else {
                                            sorted_stops_drain.next().unwrap()
                                        }
                                    })
                                    .collect();

                                interpolate_color_stops(&mut extracted_color_stops, 0., TAU);
                                (
                                    extracted_color_stops,
                                    ResolvedGradient::Conic {
                                        start: *start,
                                        center,
                                    },
                                )
                            }
                        }
                    };

                    let uinode_rect = Rect {
                        min: Vec2::ZERO,
                        max: uinode.size,
                    };

                    let rect_size = uinode_rect.size();

                    // Specify the corners of the node
                    let corner_points = QUAD_VERTEX_POSITIONS.map(|pos| pos * rect_size);
                    let positions =
                        corner_points.map(|pos| geometry.transform.transform_point2(pos));

                    let uvs = { [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y] };

                    let mut flags = if let NodeType::Border(borders) = gradient.node_type {
                        borders
                    } else {
                        0
                    };

                    let (g_start, g_dir, g_flags) = match resolved_gradient {
                        ResolvedGradient::Linear { angle } => {
                            let corner_index = (angle - FRAC_PI_2).rem_euclid(TAU) / FRAC_PI_2;
                            (
                                corner_points[corner_index as usize].into(),
                                // CSS angles increase in a clockwise direction
                                [sin(angle), -cos(angle)],
                                0,
                            )
                        }
                        ResolvedGradient::Conic { center, start } => {
                            (center.into(), [start, 0.], shader_flags::CONIC)
                        }
                        ResolvedGradient::Radial { center, size } => (
                            center.into(),
                            Vec2::splat(if size.y != 0. { size.x / size.y } else { 1. }).into(),
                            shader_flags::RADIAL,
                        ),
                    };

                    flags |= g_flags;

                    let vertices = clip_polygon(
                        geometry.clip.as_ref(),
                        &[
                            (positions[0], (uvs[0], corner_points[0])),
                            (positions[1], (uvs[1], corner_points[1])),
                            (positions[2], (uvs[2], corner_points[2])),
                            (positions[3], (uvs[3], corner_points[3])),
                        ],
                        |a, b, t| (a.0.lerp(b.0, t), a.1.lerp(b.1, t)),
                    );
                    if vertices.is_empty() {
                        continue;
                    }
                    let segment_index_count = 3 * (vertices.len() as u32 - 2);

                    let range = 0..stops.len() - 1;
                    let mut segment_count = 0;

                    for stop_index in range {
                        let mut start_stop = stops[stop_index];
                        let end_stop = stops[stop_index + 1];
                        if start_stop.1 == end_stop.1 {
                            if stop_index == stops.len() - 2 {
                                if 0 < segment_count {
                                    start_stop.0 = LinearRgba::NONE;
                                }
                            } else {
                                continue;
                            }
                        }
                        let start_color = color_space.to_components(start_stop.0);
                        let end_color = color_space.to_components(end_stop.0);
                        let mut stop_flags = flags;
                        if 0. < start_stop.1 && (stop_index == 0 || segment_count == 0) {
                            stop_flags |= shader_flags::FILL_START;
                        }
                        if stop_index == stops.len() - 2 {
                            stop_flags |= shader_flags::FILL_END;
                        }

                        for &(position, (uv, point)) in &vertices {
                            ui_meta.vertices.push(UiGradientVertex {
                                position: position.extend(0.).into(),
                                uv: uv.into(),
                                flags: stop_flags,
                                radius: uinode.border_radius.into(),
                                border: [
                                    uinode.border.min_inset.x,
                                    uinode.border.min_inset.y,
                                    uinode.border.max_inset.x,
                                    uinode.border.max_inset.y,
                                ],
                                size: rect_size.xy().into(),
                                g_start,
                                g_dir,
                                point: point.into(),
                                start_color,
                                start_len: start_stop.1,
                                end_len: end_stop.1,
                                end_color,
                                hint: start_stop.2,
                            });
                        }

                        for i in 1..vertices.len() as u32 - 1 {
                            ui_meta.indices.push(indices_index);
                            ui_meta.indices.push(indices_index + i);
                            ui_meta.indices.push(indices_index + i + 1);
                        }
                        indices_index += vertices.len() as u32;
                        segment_count += 1;
                    }

                    if 0 < segment_count {
                        *item.batch_range_mut() = item_index as u32..item_index as u32 + 1;
                        let vertices_count = segment_index_count * segment_count;

                        batches.push((
                            item.entity(),
                            GradientBatch {
                                range: vertices_index..(vertices_index + vertices_count),
                            },
                        ));

                        vertices_index += vertices_count;
                    }
                }
            }
        }
        ui_meta.vertices.write_buffer(&render_device, &render_queue);
        ui_meta.indices.write_buffer(&render_device, &render_queue);
        *previous_len = batches.len();
        commands.try_insert_batch(batches);
    }
}

const MAX_MESH_GRADIENT_POINTS: usize = MAX_MESH_GRADIENT_DIMENSION * MAX_MESH_GRADIENT_DIMENSION;
// Each clip uses three vec4s in the WebGL2 uniform buffer.
const MAX_MESH_GRADIENT_CLIPS: usize = 128;

#[derive(Clone, PartialEq, ShaderType)]
struct MeshGradientPointsUniform {
    positions: [Vec4; MAX_MESH_GRADIENT_POINTS],
    colors: [Vec4; MAX_MESH_GRADIENT_POINTS],
}

#[derive(Clone, PartialEq, ShaderType)]
struct MeshGradientStyleUniform {
    transform_x: Vec4,
    transform_y: Vec4,
    radius_x: Vec4,
    radius_y: Vec4,
    border: Vec4,
    size: Vec4,
    metadata: UVec4,
}

impl MeshGradientStyleUniform {
    fn point_count(&self) -> usize {
        (self.metadata.x * self.metadata.y) as usize
    }
}

impl MeshGradientPointsUniform {
    // Clear the old tail on shrink so later growth cannot expose stale points.
    fn write_changes(
        &self,
        old: &Self,
        old_len: usize,
        new_len: usize,
        mut write: impl FnMut(u64, &[u8]),
    ) {
        let len = old_len.max(new_len);
        if old.positions[..len] != self.positions[..len] {
            write(0, cast_slice(&self.positions[..len]));
        }
        if old.colors[..len] != self.colors[..len] {
            write(
                size_of_val(&self.positions) as u64,
                cast_slice(&self.colors[..len]),
            );
        }
    }
}

#[derive(Clone, PartialEq, ShaderType)]
struct MeshGradientClipUniform {
    metadata: UVec4,
    clip_rects: [Vec4; MAX_MESH_GRADIENT_CLIPS],
    clip_transform_x: [Vec4; MAX_MESH_GRADIENT_CLIPS],
    clip_transform_y: [Vec4; MAX_MESH_GRADIENT_CLIPS],
}

const _: () = assert!(MeshGradientPointsUniform::SHADER_SIZE.get() <= 16 * 1024);
const _: () = assert!(MeshGradientStyleUniform::SHADER_SIZE.get() <= 16 * 1024);
const _: () = assert!(MeshGradientClipUniform::SHADER_SIZE.get() <= 16 * 1024);

struct GpuParameterTopology {
    key: TopologyKey,
    vertices: Buffer,
    indices: Buffer,
    index_format: IndexFormat,
    index_count: u32,
}

#[derive(Component)]
pub(crate) struct MeshGradientGpu {
    bind_group: BindGroup,
    topology: Arc<GpuParameterTopology>,
}

// Retained entities can outlive the GPU resources they reference.
fn reset_mesh_gradient_gpu(mut commands: Commands, prepared: Query<Entity, With<MeshGradientGpu>>) {
    for entity in &prepared {
        commands.entity(entity).remove::<MeshGradientGpu>();
    }
}

struct CachedMeshGradientBindings {
    points: UniformBuffer<MeshGradientPointsUniform>,
    style: UniformBuffer<MeshGradientStyleUniform>,
    clip: Option<UniformBuffer<MeshGradientClipUniform>>,
    bind_group: BindGroup,
}

#[derive(Resource, Default)]
struct MeshGradientBindingCache {
    entries: HashMap<MeshGradientId, CachedMeshGradientBindings>,
}

impl MeshGradientBindingCache {
    #[expect(
        clippy::too_many_arguments,
        reason = "the cache owns and updates all mesh-gradient bindings"
    )]
    fn get(
        &mut self,
        id: MeshGradientId,
        points_value: MeshGradientPointsUniform,
        style_value: MeshGradientStyleUniform,
        clip_value: Option<MeshGradientClipUniform>,
        layout: &BindGroupLayoutDescriptor,
        pipeline_cache: &PipelineCache,
        render_device: &RenderDevice,
        render_queue: &RenderQueue,
    ) -> BindGroup {
        if let Some(entry) = self.entries.get_mut(&id)
            && entry.clip.is_some() == clip_value.is_some()
        {
            let buffer = entry
                .points
                .buffer()
                .expect("cached point buffer was initialized");
            points_value.write_changes(
                entry.points.get(),
                entry.style.get().point_count(),
                style_value.point_count(),
                |offset, bytes| {
                    render_queue.write_buffer(buffer, offset, bytes);
                },
            );
            entry.points.set(points_value);
            if entry.style.get() != &style_value {
                entry.style.set(style_value);
                entry.style.write_buffer(render_device, render_queue);
            }
            if let (Some(clip), Some(clip_value)) = (&mut entry.clip, clip_value)
                && clip.get() != &clip_value
            {
                clip.set(clip_value);
                clip.write_buffer(render_device, render_queue);
            }
            return entry.bind_group.clone();
        }

        let mut points = UniformBuffer::from(points_value);
        points.set_label(Some("ui_mesh_gradient_points"));
        points.write_buffer(render_device, render_queue);
        let mut style = UniformBuffer::from(style_value);
        style.set_label(Some("ui_mesh_gradient_style"));
        style.write_buffer(render_device, render_queue);
        let clip = clip_value.map(|value| {
            let mut uniform = UniformBuffer::from(value);
            uniform.set_label(Some("ui_mesh_gradient_clips"));
            uniform.write_buffer(render_device, render_queue);
            uniform
        });
        let bind_group = match clip.as_ref() {
            Some(clip) => render_device.create_bind_group(
                "ui_mesh_gradient_clipped_bind_group",
                &pipeline_cache.get_bind_group_layout(layout),
                &BindGroupEntries::sequential((
                    points.binding().unwrap(),
                    style.binding().unwrap(),
                    clip.binding().unwrap(),
                )),
            ),
            None => render_device.create_bind_group(
                "ui_mesh_gradient_bind_group",
                &pipeline_cache.get_bind_group_layout(layout),
                &BindGroupEntries::sequential((
                    points.binding().unwrap(),
                    style.binding().unwrap(),
                )),
            ),
        };
        self.entries.insert(
            id,
            CachedMeshGradientBindings {
                points,
                style,
                clip,
                bind_group: bind_group.clone(),
            },
        );
        bind_group
    }

    fn retain(&mut self, seen: &HashSet<MeshGradientId>) {
        self.entries.retain(|id, _| seen.contains(id));
    }
}

#[derive(Resource, Default)]
struct GpuMeshTopologyCache {
    entries: HashMap<TopologyKey, Arc<GpuParameterTopology>>,
}

impl GpuMeshTopologyCache {
    fn get(
        &mut self,
        key: &TopologyKey,
        render_device: &RenderDevice,
    ) -> Arc<GpuParameterTopology> {
        if let Some(topology) = self.entries.get(key) {
            return topology.clone();
        }
        let topology = ParameterTopology::new(key);
        let indices = render_device.create_buffer_with_data(&BufferInitDescriptor {
            label: Some("ui_mesh_gradient_parameter_indices"),
            contents: match &topology.indices {
                Indices::U16(indices) => cast_slice(indices),
                Indices::U32(indices) => cast_slice(indices),
            },
            usage: BufferUsages::INDEX,
        });
        let gpu = Arc::new(GpuParameterTopology {
            key: key.clone(),
            vertices: render_device.create_buffer_with_data(&BufferInitDescriptor {
                label: Some("ui_mesh_gradient_parameter_vertices"),
                contents: cast_slice::<ParameterVertex, u8>(&topology.vertices),
                usage: BufferUsages::VERTEX,
            }),
            indices,
            index_format: IndexFormat::from(&topology.indices),
            index_count: topology.indices.len() as u32,
        });
        self.entries.insert(key.clone(), gpu.clone());
        gpu
    }
}

fn prune_unused_mesh_topologies<T>(entries: &mut HashMap<TopologyKey, Arc<T>>) {
    entries.retain(|_, topology| Arc::strong_count(topology) > 1);
}

#[derive(Debug)]
enum MeshUniformError {
    FullyClipped,
    TooManyClips(usize),
    Invalid,
}

fn mesh_clip_rects(
    layout: &ExtractedUiNodeLayout,
) -> Result<Option<&[CalculatedClipRect]>, MeshUniformError> {
    match &layout.clip {
        Some(CalculatedClip::FullyClipped) => Err(MeshUniformError::FullyClipped),
        Some(CalculatedClip::Rects(rects)) if !rects.is_empty() => Ok(Some(rects)),
        _ => Ok(None),
    }
}

fn build_mesh_gradient_points_uniform(
    mesh: &MeshGradient,
    converted: &[Vec4],
) -> MeshGradientPointsUniform {
    let mut positions = [Vec4::ZERO; MAX_MESH_GRADIENT_POINTS];
    let mut colors = [Vec4::ZERO; MAX_MESH_GRADIENT_POINTS];
    let space = mesh.color_space();
    let uses_okhsl = MeshColorInfo::from(space).shader == InterpolationColorSpace::Okhsla;
    for (index, point) in mesh.points().iter().enumerate() {
        positions[index] = point.position.extend(0.0).extend(0.0);
        colors[index] = converted
            .get(index)
            .copied()
            .unwrap_or_else(|| Vec4::from_array(space.to_components(point.color)));
        if uses_okhsl {
            let lab = Oklaba::from(point.color);
            positions[index].z = lab.lightness;
            positions[index].w = hypot(lab.a, lab.b);
        }
    }
    unwrap_mesh_hues(&mut colors[..mesh.points().len()], mesh.width(), space);
    MeshGradientPointsUniform { positions, colors }
}

/// Hue paths can conflict around a loop. Unwrap the first column, then each
/// row so adjacent patches agree on shared hues.
fn unwrap_mesh_hues(colors: &mut [Vec4], width: usize, space: InterpolationColorSpace) {
    let Some(hue_channel) = space.hue_channel() else {
        return;
    };
    // Match the shader's chroma threshold when assigning hues to gray points.
    let chromatic_count = colors.iter().filter(|color| color.y >= 0.0001).count();
    let mut chromatic = Vec::new();
    if chromatic_count < colors.len() {
        chromatic.reserve_exact(chromatic_count);
        chromatic.extend(
            colors
                .iter()
                .enumerate()
                .filter(|(_, color)| color.y >= 0.0001)
                .map(|(index, color)| (index, color[hue_channel].rem_euclid(1.0))),
        );
    }
    for (index, color) in colors.iter_mut().enumerate() {
        color[hue_channel] = if color.y < 0.0001 {
            chromatic
                .iter()
                .min_by_key(|(other, _)| {
                    let dx = (index % width).abs_diff(other % width);
                    let dy = (index / width).abs_diff(other / width);
                    dx * dx + dy * dy
                })
                .map_or(0.0, |(_, hue)| *hue)
        } else {
            color[hue_channel].rem_euclid(1.0)
        };
    }
    let parent = |index: usize| {
        if index.is_multiple_of(width) {
            index - width
        } else {
            index - 1
        }
    };
    // Process children first. Rounding an already unwrapped parent hue can
    // reverse the long path between equal hues.
    for index in (1..colors.len()).rev() {
        let difference = colors[index][hue_channel] - colors[parent(index)][hue_channel];
        colors[index][hue_channel] = match space {
            InterpolationColorSpace::Hsla | InterpolationColorSpace::Okhsla => {
                (difference + 0.5).rem_euclid(1.0) - 0.5
            }
            InterpolationColorSpace::HslaLong | InterpolationColorSpace::OkhslaLong => {
                let short = (difference + 0.5).rem_euclid(1.0) - 0.5;
                short + if short > 0.0 { -1.0 } else { 1.0 }
            }
            InterpolationColorSpace::HsvaLong | InterpolationColorSpace::OklchaLong => {
                if difference.abs() < 0.5 {
                    difference + if difference >= 0.0 { -1.0 } else { 1.0 }
                } else {
                    difference
                }
            }
            _ => {
                if difference.abs() > 0.5 {
                    difference - difference.signum()
                } else {
                    difference
                }
            }
        };
    }
    for index in 1..colors.len() {
        let start = colors[parent(index)][hue_channel];
        colors[index][hue_channel] += start;
    }
}

fn build_mesh_gradient_clip_uniform(
    clip_rects: &[CalculatedClipRect],
) -> Result<MeshGradientClipUniform, MeshUniformError> {
    if clip_rects.len() > MAX_MESH_GRADIENT_CLIPS {
        return Err(MeshUniformError::TooManyClips(clip_rects.len()));
    }
    if clip_rects.iter().any(|clip| {
        let valid_axis = |min: f32, max: f32| {
            (min.is_finite() && max.is_finite())
                || (min == f32::NEG_INFINITY && max == f32::INFINITY)
        };
        !valid_axis(clip.rect.min.x, clip.rect.max.x)
            || !valid_axis(clip.rect.min.y, clip.rect.max.y)
            || !clip.world_to_clip_local.is_finite()
    }) {
        return Err(MeshUniformError::Invalid);
    }

    let mut uniform_clip_rects = [Vec4::ZERO; MAX_MESH_GRADIENT_CLIPS];
    let mut clip_transform_x = [Vec4::ZERO; MAX_MESH_GRADIENT_CLIPS];
    let mut clip_transform_y = [Vec4::ZERO; MAX_MESH_GRADIENT_CLIPS];
    for (index, clip) in clip_rects.iter().enumerate() {
        // Visible axes use infinite bounds in layout. Keep the shader inputs finite.
        uniform_clip_rects[index] =
            Vec4::from((clip.rect.min, clip.rect.max)).clamp(Vec4::MIN, Vec4::MAX);
        let transform = Mat3::from(clip.world_to_clip_local);
        clip_transform_x[index] = transform.row(0).extend(0.0);
        clip_transform_y[index] = transform.row(1).extend(0.0);
    }
    Ok(MeshGradientClipUniform {
        metadata: UVec4::new(clip_rects.len() as u32, 0, 0, 0),
        clip_rects: uniform_clip_rects,
        clip_transform_x,
        clip_transform_y,
    })
}

fn build_mesh_gradient_style_uniform(
    layout: &ExtractedUiNodeLayout,
    node_type: NodeType,
    mesh: &MeshGradient,
) -> Result<(MeshGradientStyleUniform, Option<MeshGradientClipUniform>), MeshUniformError> {
    let size = layout.uinode.size;
    if !size.is_finite() || size.x <= 0.0 || size.y <= 0.0 || !layout.transform.is_finite() {
        return Err(MeshUniformError::Invalid);
    }

    let clip_uniform = mesh_clip_rects(layout)?
        .map(build_mesh_gradient_clip_uniform)
        .transpose()?;

    let radius: [[f32; 4]; 2] = layout.uinode.border_radius.into();
    let flags = match node_type {
        NodeType::Border(flags) => flags,
        NodeType::Rect | NodeType::Inverted => 0,
    };
    let transform = Mat3::from(layout.transform);
    let style = MeshGradientStyleUniform {
        transform_x: transform.row(0).extend(0.0),
        transform_y: transform.row(1).extend(0.0),
        radius_x: Vec4::from_array(radius[0]),
        radius_y: Vec4::from_array(radius[1]),
        border: Vec4::from((
            layout.uinode.border.min_inset,
            layout.uinode.border.max_inset,
        )),
        size: size.extend(0.0).extend(0.0),
        metadata: UVec4::new(mesh.width() as u32, mesh.height() as u32, 0, flags),
    };
    Ok((style, clip_uniform))
}

#[expect(
    clippy::too_many_arguments,
    reason = "it's a render preparation system"
)]
fn prepare_mesh_gradients(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    render_queue: Res<RenderQueue>,
    pipeline_cache: Res<PipelineCache>,
    gradients_pipeline: Res<GradientPipeline>,
    extracted_gradients: Res<ExtractedGradients>,
    extracted_layout: Res<ExtractedUiLayout>,
    phases: Res<ViewSortedRenderPhases<TransparentUi>>,
    mut quality_states: Local<HashMap<MeshGradientId, QualityState>>,
    mut surface_cache: ResMut<MeshGradientSurfaceCache>,
    mut binding_cache: ResMut<MeshGradientBindingCache>,
    mut topology_cache: ResMut<GpuMeshTopologyCache>,
    mut invalid: Local<HashSet<MeshGradientId>>,
    mut active: Local<HashSet<MeshGradientId>>,
    mut prepared: Query<&mut MeshGradientGpu>,
) {
    active.clear();
    active.extend(extracted_gradients.mesh_ids());

    for phase in phases.values() {
        for (_, item) in &phase.items {
            let Some(gradient) = extracted_gradients
                .items
                .get(&item.main_entity())
                .and_then(|gradients| gradients.get(&item.entity()))
            else {
                continue;
            };
            let ExtractedPaint::Mesh(mesh) = &gradient.paint else {
                continue;
            };
            let geometry = &extracted_layout.layout[&item.main_entity()];
            let SurfaceEntry { surface, colors } = &surface_cache.entries[&mesh.id];
            let grid = surface.grid();
            let axes = compute_physical_axes(geometry.uinode.size, geometry.transform.matrix2);
            let selection = quality_states
                .entry(mesh.id)
                .or_default()
                .update(surface.bounds(), axes);
            if selection.report_cap {
                warn!(
                    "mesh gradient reached its adaptive tessellation cap: {} triangles, maximum axis subdivision {}, geometry error {:.3}px, color error {:.4}",
                    selection.key.count_triangles(),
                    selection.key.find_maximum_subdivisions(),
                    selection.error.geometry,
                    selection.error.color,
                );
            }

            if !extracted_layout.changed.contains(&item.main_entity())
                && let Ok(mut gpu) = prepared.get_mut(item.entity())
            {
                if gpu.topology.key != *selection.key {
                    gpu.topology = topology_cache.get(selection.key, &render_device);
                }
                invalid.remove(&mesh.id);
                continue;
            }

            let (style_value, clip_value) = match build_mesh_gradient_style_uniform(
                geometry,
                gradient.node_type,
                grid,
            ) {
                Ok(uniform) => uniform,
                Err(MeshUniformError::FullyClipped) => continue,
                Err(error) => {
                    commands.entity(item.entity()).remove::<MeshGradientGpu>();
                    if invalid.insert(mesh.id) {
                        match error {
                            MeshUniformError::TooManyClips(count) => warn!(
                                "skipping mesh gradient with {count} inherited clip rectangles; the WebGL2-safe maximum is {MAX_MESH_GRADIENT_CLIPS}"
                            ),
                            MeshUniformError::Invalid => warn!(
                                "skipping malformed mesh gradient render data"
                            ),
                            MeshUniformError::FullyClipped => unreachable!(),
                        }
                    }
                    continue;
                }
            };

            let layout = if clip_value.is_some() {
                &gradients_pipeline.mesh_clipped_layout
            } else {
                &gradients_pipeline.mesh_layout
            };
            let bind_group = binding_cache.get(
                mesh.id,
                build_mesh_gradient_points_uniform(grid, colors),
                style_value,
                clip_value,
                layout,
                &pipeline_cache,
                &render_device,
                &render_queue,
            );
            let topology = topology_cache.get(selection.key, &render_device);
            commands.entity(item.entity()).insert(MeshGradientGpu {
                bind_group,
                topology,
            });
            invalid.remove(&mesh.id);
        }
    }

    // Deferred insertions must own their topology before unused entries are pruned.
    prune_unused_mesh_topologies(&mut topology_cache.entries);
    quality_states.retain(|id, _| active.contains(id));
    surface_cache.retain(&active);
    binding_cache.retain(&active);
    invalid.retain(|id| active.contains(id));
}

pub type DrawGradientFns = (SetItemPipeline, SetGradientViewBindGroup<0>, DrawGradient);
pub(crate) type DrawMeshGradientFns = (
    SetItemPipeline,
    SetGradientViewBindGroup<0>,
    SetMeshGradientBindGroup<1>,
    DrawMeshGradient,
);

pub struct SetGradientViewBindGroup<const I: usize>;
impl<P: PhaseItem, const I: usize> RenderCommand<P> for SetGradientViewBindGroup<I> {
    type Param = SRes<GradientMeta>;
    type ViewQuery = Read<ViewUniformOffset>;
    type ItemQuery = ();

    fn render<'w>(
        _item: &P,
        view_uniform: &'w ViewUniformOffset,
        _entity: Option<()>,
        ui_meta: SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        let Some(view_bind_group) = ui_meta.into_inner().view_bind_group.as_ref() else {
            return RenderCommandResult::Failure("view_bind_group not available");
        };
        pass.set_bind_group(I, view_bind_group, &[view_uniform.offset]);
        RenderCommandResult::Success
    }
}

pub(crate) struct SetMeshGradientBindGroup<const I: usize>;
impl<P: PhaseItem, const I: usize> RenderCommand<P> for SetMeshGradientBindGroup<I> {
    type Param = ();
    type ViewQuery = ();
    type ItemQuery = Read<MeshGradientGpu>;

    fn render<'w>(
        _item: &P,
        _view: (),
        mesh: Option<&'w MeshGradientGpu>,
        _param: SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        let Some(mesh) = mesh else {
            return RenderCommandResult::Skip;
        };
        pass.set_bind_group(I, &mesh.bind_group, &[]);
        RenderCommandResult::Success
    }
}

pub struct DrawGradient;
impl<P: PhaseItem> RenderCommand<P> for DrawGradient {
    type Param = SRes<GradientMeta>;
    type ViewQuery = ();
    type ItemQuery = Read<GradientBatch>;

    #[inline]
    fn render<'w>(
        _item: &P,
        _view: (),
        batch: Option<&'w GradientBatch>,
        ui_meta: SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        let Some(batch) = batch else {
            return RenderCommandResult::Skip;
        };
        let ui_meta = ui_meta.into_inner();
        let Some(vertices) = ui_meta.vertices.buffer() else {
            return RenderCommandResult::Failure("missing vertices to draw ui");
        };
        let Some(indices) = ui_meta.indices.buffer() else {
            return RenderCommandResult::Failure("missing indices to draw ui");
        };

        // Store the vertices
        pass.set_vertex_buffer(0, vertices.slice(..));
        // Define how to "connect" the vertices
        pass.set_index_buffer(indices.slice(..), IndexFormat::Uint32);
        // Draw the vertices
        pass.draw_indexed(batch.range.clone(), 0, 0..1);
        RenderCommandResult::Success
    }
}

pub(crate) struct DrawMeshGradient;
impl<P: PhaseItem> RenderCommand<P> for DrawMeshGradient {
    type Param = ();
    type ViewQuery = ();
    type ItemQuery = Read<MeshGradientGpu>;

    #[inline]
    fn render<'w>(
        _item: &P,
        _view: (),
        mesh: Option<&'w MeshGradientGpu>,
        _param: SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        let Some(mesh) = mesh else {
            return RenderCommandResult::Skip;
        };
        pass.set_vertex_buffer(0, mesh.topology.vertices.slice(..));
        pass.set_index_buffer(mesh.topology.indices.slice(..), mesh.topology.index_format);
        pass.draw_indexed(0..mesh.topology.index_count, 0, 0..1);
        RenderCommandResult::Success
    }
}

#[cfg(test)]
pub(super) const ALL_COLOR_SPACES: [InterpolationColorSpace; 11] = [
    InterpolationColorSpace::LinearRgba,
    InterpolationColorSpace::Srgba,
    InterpolationColorSpace::Oklaba,
    InterpolationColorSpace::Oklcha,
    InterpolationColorSpace::OklchaLong,
    InterpolationColorSpace::Hsla,
    InterpolationColorSpace::HslaLong,
    InterpolationColorSpace::Hsva,
    InterpolationColorSpace::HsvaLong,
    InterpolationColorSpace::Okhsla,
    InterpolationColorSpace::OkhslaLong,
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh_gradient::SurfaceBounds;
    use bevy_asset::{uuid::Uuid, AssetId};
    use bevy_color::{Color, ColorToComponents, Hsla, Hsva, Okhsla, Oklcha};
    use bevy_math::{Mat2, Vec4Swizzles};
    use bevy_shader::{ShaderCache, ShaderCacheSource};
    use bevy_sprite::BorderRect;
    use bevy_ui::{ComputedNode, InColorSpace, MeshGradientColorInterpolation, MeshGradientPoint};
    use smallvec::SmallVec;

    fn uncached_uniform(mesh: &MeshGradient) -> MeshGradientPointsUniform {
        build_mesh_gradient_points_uniform(mesh, &[])
    }

    fn validate_uncached(mesh: &MeshGradient) -> Option<f32> {
        validate_mesh_points(
            mesh,
            &MeshColorInfo::from(mesh.color_space()),
            &mut [],
            None,
        )
    }

    #[test]
    fn mesh_rendering_skips_invalid_values_and_recovers_after_edits() {
        let mut mesh = MeshGradient::from_colors([[Color::WHITE; 2]; 2]);
        let valid = |m: &MeshGradient| {
            validate_uncached(m)
                .is_some_and(|max| can_render_mesh(max, Vec2::splat(512.), Affine2::IDENTITY))
        };
        for x in [f32::NAN, f32::INFINITY, 1e36] {
            mesh.points_mut()[0].position.x = x;
            assert!(!valid(&mesh));
        }
        mesh.points_mut()[0].position = Vec2::new(1.25, -0.5);
        for color in [
            Color::okhsla(f32::NAN, 1., 0., 1.),
            Color::linear_rgba(0., 0., 0., 1.1),
            Color::linear_rgb(f32::MAX, 0., 0.),
        ] {
            mesh.points_mut()[0].color = color;
            assert!(!valid(&mesh));
        }
        mesh.points_mut()[0].color = Color::linear_rgba(8., 4., 2., 0.5);
        assert!(valid(&mesh));
        assert!(!can_render_mesh(
            validate_uncached(&mesh).unwrap(),
            Vec2::splat(512.),
            Affine2::from_scale(Vec2::splat(1e36))
        ));
        mesh.set_color_space(InterpolationColorSpace::Oklaba);
        assert!(valid(&mesh));
        mesh.points_mut()[0].color = Color::from(Oklaba::new(1e20, 0., 0., 1.));
        assert!(!valid(&mesh));
    }

    fn create_full_capacity_mesh() -> MeshGradient {
        let mut points = Vec::with_capacity(MAX_MESH_GRADIENT_POINTS);
        for y in 0..16 {
            for x in 0..16 {
                let position = Vec2::new(x as f32, y as f32) / 15.0;
                points.push(MeshGradientPoint::new(
                    position,
                    Color::linear_rgba(position.x * 4.0, position.y * 2.0, -0.5, 0.75),
                ));
            }
        }
        MeshGradient::try_from_vec(16, 16, points).unwrap()
    }

    fn create_shader_id(value: u128) -> AssetId<Shader> {
        AssetId::Uuid {
            uuid: Uuid::from_u128(value),
        }
    }

    fn create_gradient_shader_cache() -> ShaderCache<String, ()> {
        let mut cache = ShaderCache::new((), |_, source, _| match source {
            ShaderCacheSource::Wgsl(source) => {
                let module = naga::front::wgsl::parse_str(&source)
                    .unwrap_or_else(|error| panic!("generated WGSL did not parse: {error}"));
                naga::valid::Validator::new(
                    naga::valid::ValidationFlags::all(),
                    naga::valid::Capabilities::empty(),
                )
                .validate(&module)
                .unwrap_or_else(|error| panic!("generated WGSL did not validate: {error}"));
                Ok(source)
            }
            ShaderCacheSource::SpirV(_) => panic!("mesh gradients use WESL"),
        });
        let shaders = [
            (
                create_shader_id(1),
                "embedded://bevy_ui_render/mesh_gradient.wesl",
                include_str!("mesh_gradient.wesl"),
            ),
            (
                create_shader_id(2),
                "embedded://bevy_ui_render/ui.wesl",
                include_str!("ui.wesl"),
            ),
            (
                create_shader_id(3),
                "embedded://bevy_render/view.wesl",
                include_str!("../../bevy_render/src/view.wesl"),
            ),
            (
                create_shader_id(4),
                "embedded://bevy_render/color_operations.wesl",
                include_str!("../../bevy_render/src/color_operations.wesl"),
            ),
            (
                create_shader_id(5),
                "embedded://bevy_render/maths.wesl",
                include_str!("../../bevy_render/src/maths.wesl"),
            ),
            (
                create_shader_id(6),
                "embedded://bevy_ui_render/gradient_color.wesl",
                include_str!("gradient_color.wesl"),
            ),
            (
                create_shader_id(7),
                "embedded://bevy_ui_render/gradient.wesl",
                include_str!("gradient.wesl"),
            ),
        ];
        for (id, path, source) in shaders {
            cache.set_shader(id, Shader::from_wesl(source, path));
        }
        cache
    }

    #[test]
    fn hue_channel_matches_shader_input() {
        for space in ALL_COLOR_SPACES {
            use InterpolationColorSpace::*;
            let expected = match space {
                LinearRgba | Oklaba | Srgba => None,
                Oklcha | OklchaLong => Some(2),
                _ => Some(0),
            };
            assert_eq!(space.hue_channel(), expected);
            assert_eq!(space.is_hue_based(), expected.is_some());
        }
    }

    #[test]
    fn every_mesh_shader_permutation_compiles() {
        let mut cache = create_gradient_shader_cache();
        let mesh_shader_id = create_shader_id(1);
        let mut permutation = 0;

        for anti_alias in [false, true] {
            for color_space in ALL_COLOR_SPACES {
                for mesh_color_interpolation in [
                    MeshGradientColorInterpolation::Vertex,
                    MeshGradientColorInterpolation::Bicubic,
                ] {
                    for mesh_border in [false, true] {
                        for mesh_clipped in [false, true] {
                            let key = UiGradientPipelineKey {
                                anti_alias,
                                color_space,
                                mesh: Some(MeshColorEvaluation::resolve(
                                    mesh_color_interpolation,
                                    color_space,
                                )),
                                mesh_border,
                                mesh_clipped,
                                mesh_flipped: false,
                                target_format: TextureFormat::Rgba8UnormSrgb,
                            };
                            let compiled = cache
                                .get(
                                    permutation,
                                    mesh_shader_id,
                                    &build_gradient_shader_defs(key),
                                )
                                .unwrap_or_else(|error| {
                                    panic!("mesh-gradient permutation {key:?} failed: {error}")
                                });

                            assert!(compiled.contains("fn vertex"));
                            assert!(compiled.contains("fn fragment"));
                            assert_eq!(compiled.contains("world_point: vec2<f32>"), mesh_clipped);
                            assert_eq!(
                                compiled.contains("fn blend_okhsl_blue_cusp"),
                                matches!(
                                    color_space,
                                    InterpolationColorSpace::Okhsla
                                        | InterpolationColorSpace::OkhslaLong
                                )
                            );
                            assert_eq!(
                                compiled.contains("interpolation_color: vec4<f32>"),
                                mesh_color_interpolation == MeshGradientColorInterpolation::Vertex
                                    && !color_space.is_hue_based()
                            );
                            permutation += 1;
                        }
                    }
                }
            }
        }

        assert_eq!(permutation, 176);
    }

    #[test]
    fn every_regular_gradient_color_space_compiles() {
        let mut cache = create_gradient_shader_cache();
        for (index, color_space) in ALL_COLOR_SPACES.into_iter().enumerate() {
            let key = UiGradientPipelineKey {
                anti_alias: true,
                color_space,
                mesh: None,
                mesh_border: false,
                mesh_clipped: false,
                mesh_flipped: false,
                target_format: TextureFormat::Rgba8UnormSrgb,
            };
            cache
                .get(index, create_shader_id(7), &build_gradient_shader_defs(key))
                .unwrap_or_else(|error| {
                    panic!("regular gradient color space {color_space:?} failed: {error}")
                });
        }
    }

    #[test]
    fn cached_colors_match_fresh_uniforms_after_edits_and_grid_replacement() {
        let id = MeshGradientId {
            main_entity: Entity::PLACEHOLDER.into(),
            layer: 0,
            border: false,
        };
        let mut cache = MeshGradientSurfaceCache::default();
        let mut check = |mesh: &MeshGradient, expected_len| {
            cache.resolve(id, mesh).unwrap();
            let entry = &cache.entries[&id];
            assert_eq!(entry.colors.len(), expected_len);
            let actual = build_mesh_gradient_points_uniform(entry.surface.grid(), &entry.colors);
            let expected = uncached_uniform(mesh);
            assert_eq!(actual.colors, expected.colors);
            assert_eq!(actual.positions, expected.positions);
            entry.colors.as_ptr()
        };
        let mut mesh = MeshGradient::from_colors([[Color::srgb(0.1, 0.2, 0.3); 4]; 4]);
        check(&mesh, 0);
        for space in ALL_COLOR_SPACES {
            mesh.set_color_space(space);
            let len = match space {
                InterpolationColorSpace::Oklaba
                | InterpolationColorSpace::Okhsla
                | InterpolationColorSpace::OkhslaLong => 16,
                _ => 0,
            };
            let storage = check(&mesh, len);
            mesh.points_mut()[5].position.x += 0.01;
            assert_eq!(check(&mesh, len), storage);
            mesh.points_mut()[5].color = Color::srgb(0.7, 0.15, 0.3);
            check(&mesh, len);
            mesh.points_mut()[5].color = Color::WHITE;
            check(&mesh, len);
        }
        check(&create_full_capacity_mesh(), 256);
        check(&MeshGradient::from_colors([[Color::WHITE; 2]; 2]), 0);
    }

    #[test]
    fn rejected_edit_cannot_leave_partially_cached_colors() {
        let id = MeshGradientId {
            main_entity: Entity::PLACEHOLDER.into(),
            layer: 0,
            border: false,
        };
        let mut cache = MeshGradientSurfaceCache::default();
        let mesh = MeshGradient::from_colors([[Color::WHITE; 4]; 4]).in_oklaba();
        cache.resolve(id, &mesh).unwrap();
        let mut invalid = mesh.clone();
        invalid.points_mut()[0].color = Color::BLACK;
        invalid.points_mut()[15].position.x = f32::NAN;
        assert!(cache.resolve(id, &invalid).is_none());
        cache.resolve(id, &mesh).unwrap();
        let entry = &cache.entries[&id];
        let restored = build_mesh_gradient_points_uniform(entry.surface.grid(), &entry.colors);
        assert_eq!(restored.colors, uncached_uniform(&mesh).colors);
    }

    #[test]
    fn cached_mesh_refreshes_colors_even_when_bounds_are_reused() {
        let mut cache = MeshGradientSurfaceCache::default();
        let id = MeshGradientId {
            main_entity: Entity::PLACEHOLDER.into(),
            layer: 0,
            border: false,
        };
        let mut mesh = create_full_capacity_mesh()
            .with_color_interpolation(MeshGradientColorInterpolation::Bicubic);
        cache.resolve(id, &mesh).unwrap();
        let bounds = Arc::clone(cache.entries[&id].surface.bounds());

        mesh.points_mut()[0].color = Color::linear_rgba(0.5, 0.1, 0.2, 0.3);
        cache.resolve(id, &mesh).unwrap();
        let cached = cache.entries[&id].surface.grid();
        let current = cache.entries[&id].surface.bounds();
        assert_eq!(cached, &mesh);
        assert!(Arc::ptr_eq(current, &bounds));

        mesh.set_color_interpolation(MeshGradientColorInterpolation::Vertex);
        cache.resolve(id, &mesh).unwrap();
        assert!(!Arc::ptr_eq(cache.entries[&id].surface.bounds(), &bounds));
    }

    #[test]
    fn folded_meshes_cull_only_the_locally_reversed_surface() {
        let ordinary = build_mesh_gradient_primitive_state(false, false);
        assert_eq!(ordinary.cull_mode, None);

        let forward = build_mesh_gradient_primitive_state(true, false);
        assert_eq!(forward.cull_mode, Some(Face::Back));
        assert_eq!(forward.front_face, FrontFace::Cw);

        let mirrored = build_mesh_gradient_primitive_state(true, true);
        assert_eq!(mirrored.cull_mode, Some(Face::Back));
        assert_eq!(mirrored.front_face, FrontFace::Ccw);
    }

    fn create_layout(clip: Option<CalculatedClip>) -> ExtractedUiNodeLayout {
        ExtractedUiNodeLayout {
            extracted_camera: Entity::PLACEHOLDER,
            stack_index: 0,
            transform: Affine2::IDENTITY,
            uinode: ComputedNode {
                size: Vec2::new(320., 180.),
                ..default()
            },
            clip,
            visible: true,
        }
    }

    #[test]
    fn mesh_clip_transitions_keep_the_surface_and_match_the_uniform() {
        let mesh = create_full_capacity_mesh();
        let id = MeshGradientId {
            main_entity: Entity::PLACEHOLDER.into(),
            layer: 0,
            border: false,
        };
        let mut cache = MeshGradientSurfaceCache::default();
        cache.resolve(id, &mesh).unwrap();
        let bounds = Arc::clone(cache.entries[&id].surface.bounds());
        let rect = CalculatedClipRect {
            rect: Rect::from_corners(Vec2::ZERO, Vec2::ONE),
            world_to_clip_local: Affine2::IDENTITY,
        };
        let mut extracted = ExtractedGradients::default();
        for (clip, expected) in [
            (None, Some(false)),
            (Some(CalculatedClip::default()), Some(false)),
            (
                Some(CalculatedClip::Rects(SmallVec::from_iter([rect]))),
                Some(true),
            ),
            (Some(CalculatedClip::FullyClipped), None),
            (None, Some(false)),
        ] {
            let gradient = create_layout(clip);
            let queued = mesh_clip_rects(&gradient);
            let prepared = build_mesh_gradient_style_uniform(&gradient, NodeType::Rect, &mesh);
            assert_eq!(queued.map(|rects| rects.is_some()).ok(), expected);
            assert_eq!(
                prepared.map(|(_, uniform)| uniform.is_some()).ok(),
                expected
            );
            extracted.items.entry(id.main_entity).or_default().insert(
                Entity::PLACEHOLDER,
                ExtractedGradient {
                    paint: ExtractedPaint::Mesh(cache.resolve(id, &mesh).unwrap()),
                    node_type: NodeType::Rect,
                    target: default(),
                },
            );
            cache.retain(&extracted.mesh_ids().collect());
            assert!(Arc::ptr_eq(cache.entries[&id].surface.bounds(), &bounds));
        }
    }

    #[test]
    fn topology_survives_render_entity_replacement_and_deferred_insertion() {
        use bevy_ecs::world::{CommandQueue, World};

        #[derive(Component)]
        struct TopologyOwner(Arc<()>);

        let make_key = |mesh: &MeshGradient| {
            QualityState::default()
                .update(
                    &Arc::new(SurfaceBounds::new(mesh)),
                    compute_physical_axes(Vec2::splat(64.0), Mat2::IDENTITY),
                )
                .key
                .clone()
        };
        let key = make_key(&create_full_capacity_mesh());
        let small_mesh = MeshGradient::from_colors([[Color::WHITE; 2]; 2]);
        let unused_key = make_key(&small_mesh);
        let mut cache =
            HashMap::from_iter([(key.clone(), Arc::new(())), (unused_key, Arc::new(()))]);
        let mut world = World::new();
        let previous = world.spawn(TopologyOwner(Arc::clone(&cache[&key]))).id();
        let mut queue = CommandQueue::default();
        Commands::new(&mut queue, &world).entity(previous).despawn();
        queue.apply(&mut world);
        assert_eq!(Arc::strong_count(&cache[&key]), 1);

        let current = Commands::new(&mut queue, &world)
            .spawn(TopologyOwner(Arc::clone(&cache[&key])))
            .id();
        prune_unused_mesh_topologies(&mut cache);
        assert_eq!(cache.len(), 1);
        queue.apply(&mut world);
        assert!(Arc::ptr_eq(
            &cache[&key],
            &world.get::<TopologyOwner>(current).unwrap().0,
        ));

        world.despawn(current);
        prune_unused_mesh_topologies(&mut cache);
        assert!(cache.is_empty());
    }

    #[test]
    fn mesh_pipeline_keys_share_hue_paths_without_changing_uploaded_colors() {
        let pairs = [
            (
                InterpolationColorSpace::Oklcha,
                InterpolationColorSpace::OklchaLong,
            ),
            (
                InterpolationColorSpace::Hsla,
                InterpolationColorSpace::HslaLong,
            ),
            (
                InterpolationColorSpace::Hsva,
                InterpolationColorSpace::HsvaLong,
            ),
            (
                InterpolationColorSpace::Okhsla,
                InterpolationColorSpace::OkhslaLong,
            ),
        ];
        let mut shader_cache = create_gradient_shader_cache();
        let mut permutation = 0;
        for (short, long) in pairs {
            for interpolation in [
                MeshGradientColorInterpolation::Vertex,
                MeshGradientColorInterpolation::Bicubic,
            ] {
                let short_key = UiGradientPipelineKey {
                    anti_alias: true,
                    color_space: short,
                    mesh: Some(MeshColorEvaluation::resolve(interpolation, short)),
                    mesh_border: false,
                    mesh_clipped: false,
                    mesh_flipped: false,
                    target_format: TextureFormat::Rgba8UnormSrgb,
                };
                let long_key = UiGradientPipelineKey {
                    color_space: long,
                    ..short_key
                };
                assert_eq!(short_key.canonicalize(), long_key.canonicalize());
                let regular_key = UiGradientPipelineKey {
                    mesh: None,
                    ..long_key
                };
                assert_eq!(regular_key.canonicalize().color_space, long);

                let compiled_short = shader_cache
                    .get(
                        permutation,
                        create_shader_id(1),
                        &build_gradient_shader_defs(short_key),
                    )
                    .unwrap()
                    .to_string();
                permutation += 1;
                let compiled_long = shader_cache
                    .get(
                        permutation,
                        create_shader_id(1),
                        &build_gradient_shader_defs(long_key),
                    )
                    .unwrap()
                    .to_string();
                permutation += 1;
                // WESL can reorder independent declarations. Keep statement order intact.
                let declarations = |source: &str| {
                    let mut result = Vec::new();
                    let mut depth = 0usize;
                    let mut start = 0;
                    for (index, character) in source.char_indices() {
                        match character {
                            '{' => depth += 1,
                            '}' => depth -= 1,
                            _ => {}
                        }
                        if depth == 0 && matches!(character, '}' | ';') {
                            result.push(source[start..=index].trim().to_string());
                            start = index + 1;
                        }
                    }
                    assert!(source[start..].trim().is_empty());
                    result.sort_unstable();
                    result
                };
                assert_eq!(declarations(&compiled_short), declarations(&compiled_long));

                let make_mesh = |space: InterpolationColorSpace| {
                    let row = [350.0, 10.0].map(|hue| Color::hsla(hue, 0.8, 0.5, 1.0));
                    MeshGradient::from_colors([row; 2])
                        .in_color_space(space)
                        .with_color_interpolation(interpolation)
                };
                let short_points = uncached_uniform(&make_mesh(short));
                let long_points = uncached_uniform(&make_mesh(long));
                assert_ne!(short_points.colors[..4], long_points.colors[..4]);
            }
        }
    }

    #[test]
    fn partial_uploads_match_full_uniform_encoding_across_edits_and_resizes() {
        let encode = |points: &MeshGradientPointsUniform| {
            let mut encoded = encase::UniformBuffer::new(Vec::new());
            encoded.write(points).unwrap();
            encoded.into_inner()
        };
        let mut mesh = create_full_capacity_mesh();
        let mut old = uncached_uniform(&mesh);
        let mut bytes = encode(&old);
        let mut old_len = mesh.points().len();
        let mut upload = |mesh: &MeshGradient| {
            let new = uncached_uniform(mesh);
            let mut written = 0;
            let len = mesh.points().len();
            new.write_changes(&old, old_len, len, |offset, data| {
                let start = offset as usize;
                bytes[start..start + data.len()].copy_from_slice(data);
                written += data.len();
            });
            assert_eq!(bytes, encode(&new));
            old = new;
            old_len = len;
            written
        };
        assert_eq!(upload(&mesh), 0);
        let point = |p| MeshGradientPoint::new(p, Color::WHITE);
        mesh.replace_grid([
            [point(Vec2::ZERO), point(Vec2::X)],
            [point(Vec2::Y), point(Vec2::ONE)],
        ]);
        upload(&mesh);
        mesh.points_mut()[0].position = Vec2::splat(0.01);
        assert_eq!(upload(&mesh), 64);
        mesh.points_mut()[1].color = Color::BLACK;
        assert_eq!(upload(&mesh), 64);
        let full = create_full_capacity_mesh();
        upload(&full);
        assert_eq!(upload(&full), 0);
    }

    #[test]
    fn full_capacity_uniform_is_webgl2_safe_and_preserves_control_data() {
        assert!(MeshGradientPointsUniform::SHADER_SIZE.get() <= 16 * 1024);
        assert!(MeshGradientStyleUniform::SHADER_SIZE.get() <= 16 * 1024);
        assert!(MeshGradientClipUniform::SHADER_SIZE.get() <= 16 * 1024);
        let mesh = create_full_capacity_mesh();
        let points = uncached_uniform(&mesh);
        let (style, clip) =
            build_mesh_gradient_style_uniform(&create_layout(None), NodeType::Rect, &mesh).unwrap();
        assert!(clip.is_none());
        assert_eq!(style.metadata, UVec4::new(16, 16, 0, 0));
        assert_eq!(
            Vec2::new(points.positions[0].x, points.positions[0].y),
            Vec2::ZERO
        );
        assert_eq!(
            Vec2::new(points.positions[255].x, points.positions[255].y),
            Vec2::ONE
        );
        assert_eq!(points.colors[255], Vec4::new(4.0, 2.0, -0.5, 0.75));
    }

    #[test]
    fn gray_points_borrow_the_nearest_chromatic_hue() {
        let mut colors = [
            Vec4::new(0.25, 1.0, 1.0, 1.0),
            Vec4::new(0.0, 0.0, 0.5, 1.0),
            Vec4::new(0.0, 0.0, 0.5, 1.0),
            Vec4::new(0.625, 1.0, 1.0, 1.0),
        ];
        unwrap_mesh_hues(&mut colors, 2, InterpolationColorSpace::Hsva);
        assert_eq!(colors.map(|color| color.x), [0.25, 0.25, 0.25, 0.625]);
    }

    #[test]
    fn mesh_hues_keep_one_winding_across_the_control_grid() {
        for (space, expected_top_delta) in [
            (InterpolationColorSpace::Hsva, 20.0 / 360.0),
            (InterpolationColorSpace::HsvaLong, -340.0 / 360.0),
        ] {
            let colors = [[350.0, 10.0], [240.0, 280.0]]
                .map(|row| row.map(|hue| Color::hsva(hue, 1.0, 1.0, 1.0)));
            let mesh = MeshGradient::from_colors(colors).in_color_space(space);
            let points = uncached_uniform(&mesh);
            assert!((points.colors[1].x - points.colors[0].x - expected_top_delta).abs() < 1e-5);
            for (index, hue) in [350.0, 10.0, 240.0, 280.0].into_iter().enumerate() {
                assert!((points.colors[index].x.rem_euclid(1.0) - hue / 360.0).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn equal_mesh_hues_keep_the_shader_long_path_direction() {
        for (space, channel, turn) in [
            (InterpolationColorSpace::HsvaLong, 0, -1.0),
            (InterpolationColorSpace::OklchaLong, 2, -1.0),
            (InterpolationColorSpace::HslaLong, 0, 1.0),
            (InterpolationColorSpace::OkhslaLong, 0, 1.0),
        ] {
            let mut colors = [Vec4::new(0.1, 1.0, 0.1, 1.0); 16];
            unwrap_mesh_hues(&mut colors, 4, space);
            for (index, color) in colors.iter().enumerate() {
                let steps = index / 4 + index % 4;
                let expected = 0.1 + turn * steps as f32;
                assert!(
                    (color[channel] - expected).abs() < 1e-5,
                    "{space:?} at {index}"
                );
            }
        }
    }

    #[test]
    fn continuous_hue_field_avoids_large_center_seams() {
        for space in [
            InterpolationColorSpace::Oklcha,
            InterpolationColorSpace::OklchaLong,
            InterpolationColorSpace::Hsla,
            InterpolationColorSpace::HslaLong,
            InterpolationColorSpace::Hsva,
            InterpolationColorSpace::HsvaLong,
            InterpolationColorSpace::Okhsla,
            InterpolationColorSpace::OkhslaLong,
        ] {
            let mesh = MeshGradient::from_colors([
                [Color::srgb(1.0, 0.0, 0.0), Color::srgb(0.0, 1.0, 0.0)],
                [Color::srgb(0.294, 0.0, 0.51), Color::srgb(0.0, 0.0, 1.0)],
            ])
            .in_color_space(space);
            let points = uncached_uniform(&mesh);
            let sample = |u: f32, v: f32| {
                let value = points.colors[0]
                    .lerp(points.colors[1], u)
                    .lerp(points.colors[2].lerp(points.colors[3], u), v);
                let color = match space {
                    InterpolationColorSpace::Oklcha | InterpolationColorSpace::OklchaLong => {
                        Color::from(Oklcha::new(
                            value.x,
                            value.y,
                            value.z.rem_euclid(1.0) * 360.0,
                            value.w,
                        ))
                    }
                    InterpolationColorSpace::Hsla | InterpolationColorSpace::HslaLong => {
                        Color::from(Hsla::new(
                            value.x.rem_euclid(1.0) * 360.0,
                            value.y,
                            value.z,
                            value.w,
                        ))
                    }
                    InterpolationColorSpace::Hsva | InterpolationColorSpace::HsvaLong => {
                        Color::from(Hsva::new(
                            value.x.rem_euclid(1.0) * 360.0,
                            value.y,
                            value.z,
                            value.w,
                        ))
                    }
                    _ => Color::from(Okhsla::new(
                        value.x.rem_euclid(1.0) * 360.0,
                        value.y,
                        value.z,
                        value.w,
                    )),
                };
                let mut rgb = color.to_linear().to_f32_array();
                if matches!(
                    space,
                    InterpolationColorSpace::Okhsla | InterpolationColorSpace::OkhslaLong
                ) {
                    let distance = ((value.x - 264.052 / 360.0 + 0.5).rem_euclid(1.0) - 0.5).abs();
                    if distance < 0.01 {
                        let t = ((distance - 0.002) / 0.008).clamp(0.0, 1.0);
                        let weight = 1.0 - t * t * (3.0 - 2.0 * t);
                        let lc = points.positions[0]
                            .zw()
                            .lerp(points.positions[1].zw(), u)
                            .lerp(
                                points.positions[2].zw().lerp(points.positions[3].zw(), u),
                                v,
                            );
                        let angle = value.x * TAU;
                        let smooth = Color::from(Oklaba::new(
                            lc.x,
                            lc.y.max(0.0) * cos(angle),
                            lc.y.max(0.0) * sin(angle),
                            value.w,
                        ))
                        .to_linear()
                        .to_f32_array();
                        for (original, fallback) in rgb[..3].iter_mut().zip(smooth) {
                            *original += (fallback - *original) * weight;
                        }
                    }
                }
                rgb
            };
            if matches!(
                space,
                InterpolationColorSpace::Okhsla | InterpolationColorSpace::OkhslaLong
            ) {
                for (index, (u, v)) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]
                    .into_iter()
                    .enumerate()
                {
                    let expected = mesh.points()[index].color.to_linear().to_f32_array();
                    for (actual, expected) in sample(u, v).into_iter().zip(expected) {
                        assert!(
                            (actual - expected).abs() < 0.003,
                            "{space:?} changes control point {index}"
                        );
                    }
                }
            }
            for row in 0..=128 {
                for column in 1..128 {
                    let u = column as f32 / 128.0;
                    let v = row as f32 / 128.0;
                    let field = |u: f32| {
                        points.colors[0]
                            .lerp(points.colors[1], u)
                            .lerp(points.colors[2].lerp(points.colors[3], u), v)
                    };
                    let hue_channel = if matches!(
                        space,
                        InterpolationColorSpace::Oklcha | InterpolationColorSpace::OklchaLong
                    ) {
                        2
                    } else {
                        0
                    };
                    assert!(
                        (field(u - 0.000001)[hue_channel] - field(u + 0.000001)[hue_channel]).abs()
                            < 0.0001
                    );
                    let before = sample(u - 0.000001, v);
                    let after = sample(u + 0.000001, v);
                    for (a, b) in before.into_iter().zip(after) {
                        assert!(a.is_finite() && b.is_finite());
                        assert!(
                            (a - b).abs() < 0.001,
                            "{space:?} jumps at ({u}, {v}): {a} -> {b}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn single_axis_clips_preserve_the_visible_axis() {
        use bevy_ui::Overflow;
        let mesh = create_full_capacity_mesh();
        let node = ComputedNode {
            size: Vec2::new(80., 60.),
            inverse_scale_factor: 1.,
            ..default()
        };
        for (overflow, expected) in [
            (Overflow::clip_x(), Vec4::new(-40., f32::MIN, 40., f32::MAX)),
            (
                Overflow::scroll_y(),
                Vec4::new(f32::MIN, -30., f32::MAX, 30.),
            ),
        ] {
            let rect = node.resolve_clip_rect(overflow, default());
            let mut clip = CalculatedClip::default();
            clip.push_rect(rect, Affine2::IDENTITY);
            let gradient = create_layout(Some(clip));
            for kind in [NodeType::Rect, NodeType::Border(BORDER_ALL)] {
                let (_, clip) = build_mesh_gradient_style_uniform(&gradient, kind, &mesh).unwrap();
                assert_eq!(clip.unwrap().clip_rects[0], expected);
            }
        }
    }

    #[test]
    fn clipping_uses_its_own_optional_uniform() {
        let clip_rect = CalculatedClipRect {
            rect: Rect::from_corners(Vec2::new(2.0, 3.0), Vec2::new(17.0, 19.0)),
            world_to_clip_local: Affine2::from_mat2_translation(
                Mat2::from_cols(Vec2::new(2.0, 3.0), Vec2::new(5.0, 7.0)),
                Vec2::new(11.0, 13.0),
            ),
        };
        let mut gradient = create_layout(Some(CalculatedClip::Rects(SmallVec::from_iter([
            clip_rect,
        ]))));
        gradient.transform = Affine2::from_mat2_translation(
            Mat2::from_cols(Vec2::new(-2.0, 3.0), Vec2::new(5.0, 7.0)),
            Vec2::new(11.0, 13.0),
        );
        gradient.uinode.border = BorderRect {
            min_inset: Vec2::new(2.0, 3.0),
            max_inset: Vec2::new(5.0, 7.0),
        };
        let (style, clip) = build_mesh_gradient_style_uniform(
            &gradient,
            NodeType::Rect,
            &create_full_capacity_mesh(),
        )
        .unwrap();
        let clip = clip.unwrap();

        assert_eq!(style.metadata.z, 0);
        assert_eq!(style.border, Vec4::new(2.0, 3.0, 5.0, 7.0));
        assert_eq!(clip.metadata.x, 1);
        assert_eq!(clip.clip_rects[0], Vec4::new(2.0, 3.0, 17.0, 19.0));
        let point = Vec4::new(17.0, 19.0, 1.0, 0.0);
        assert_eq!(clip.clip_transform_x[0].dot(point), 140.0);
        assert_eq!(clip.clip_transform_y[0].dot(point), 197.0);
        assert_eq!(style.transform_x.dot(point), 72.0);
        assert_eq!(style.transform_y.dot(point), 197.0);
    }

    #[test]
    fn uniform_rejects_clip_data_that_would_exceed_webgl2_limits() {
        let clips: SmallVec<[CalculatedClipRect; 2]> =
            SmallVec::from_iter((0..=MAX_MESH_GRADIENT_CLIPS).map(|_| CalculatedClipRect {
                rect: Rect::from_corners(Vec2::ZERO, Vec2::ONE),
                world_to_clip_local: Affine2::IDENTITY,
            }));
        assert!(matches!(
            build_mesh_gradient_style_uniform(
                &create_layout(Some(CalculatedClip::Rects(clips))),NodeType::Rect,
                &create_full_capacity_mesh(),
            ),
            Err(MeshUniformError::TooManyClips(count)) if count == MAX_MESH_GRADIENT_CLIPS + 1
        ));
    }
}
