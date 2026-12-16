use core::{
    f32::consts::{FRAC_PI_2, TAU},
    hash::Hash,
    ops::Range,
};

use super::shader_flags::BORDER_ALL;
use crate::clipping::clip_polygon;
use crate::mesh_gradient::{
    compute_physical_axes, uses_vertex_colors, ParameterTopology, ParameterVertex, QualityState,
    SurfaceBounds, TopologyKey,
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
use bevy_sprite::BorderRect;
use bevy_ui::{
    BackgroundGradient, BorderGradient, ColorStop, ComputedStackIndex, ComputedUiRenderTargetInfo,
    ConicGradient, Gradient, InterpolationColorSpace, LinearGradient, MeshGradient,
    MeshGradientColorInterpolation, RadialGradient, ResolvedBorderRadius, Val, ValContext,
    MAX_MESH_GRADIENT_DIMENSION,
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
                        .after(extract_uinode_background_colors),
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
    mesh: bool,
    mesh_color_interpolation: MeshGradientColorInterpolation,
    mesh_border: bool,
    mesh_clipped: bool,
    mesh_flipped: bool,
    pub target_format: TextureFormat,
}

impl UiGradientPipelineKey {
    fn canonicalize(mut self) -> Self {
        if self.mesh {
            // Mesh hue paths are selected when uploading the control grid.
            // Their GPU conversion and interpolation code is identical.
            self.color_space = match self.color_space {
                InterpolationColorSpace::OklchaLong => InterpolationColorSpace::Oklcha,
                InterpolationColorSpace::HslaLong => InterpolationColorSpace::Hsla,
                InterpolationColorSpace::HsvaLong => InterpolationColorSpace::Hsva,
                InterpolationColorSpace::OkhslaLong => InterpolationColorSpace::Okhsla,
                space => space,
            };
        }
        self
    }
}

fn build_mesh_gradient_primitive_state(is_mesh: bool, flipped: bool) -> PrimitiveState {
    PrimitiveState {
        // Parameter triangles are clockwise after the UI coordinate system's
        // downward Y axis is projected to the render target. A mirrored node
        // reverses that winding without changing which surface side is valid.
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
    if !key.mesh {
        return shader_defs;
    }

    let hue_based = key.color_space.is_hue_based();
    if hue_based {
        shader_defs.push("HUE_COLOR".into());
    }
    let interpolation = match key.mesh_color_interpolation {
        MeshGradientColorInterpolation::Vertex if hue_based => "BILINEAR_COLOR",
        MeshGradientColorInterpolation::Vertex => "VERTEX_COLOR",
        MeshGradientColorInterpolation::Bicubic => "BICUBIC_COLOR",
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
        let vertex_layout = if key.mesh {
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

        let shader = if key.mesh {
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
            layout: if key.mesh {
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
            label: Some(if key.mesh {
                "ui_mesh_gradient_pipeline".into()
            } else {
                "ui_gradient_pipeline".into()
            }),
            primitive: build_mesh_gradient_primitive_state(key.mesh, key.mesh_flipped),
            ..default()
        }
    }
}

pub enum ResolvedGradient {
    Linear { angle: f32 },
    Conic { center: Vec2, start: f32 },
    Radial { center: Vec2, size: Vec2 },
    Mesh(ResolvedMeshGradient),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MeshGradientId {
    main_entity: MainEntity,
    layer: u32,
    border: bool,
}

pub struct ResolvedMeshGradient {
    id: MeshGradientId,
    color_interpolation: MeshGradientColorInterpolation,
}

#[derive(Resource, Default)]
pub(crate) struct MeshGradientSurfaceCache {
    entries: HashMap<MeshGradientId, (MeshGradient, Arc<SurfaceBounds>)>,
}

impl MeshGradientSurfaceCache {
    fn resolve(&mut self, id: MeshGradientId, mesh: &MeshGradient) -> ResolvedMeshGradient {
        self.entries
            .entry(id)
            .and_modify(|(cached, bounds)| {
                if cached != mesh {
                    if !have_matching_surface_bounds_inputs(cached, mesh) {
                        *bounds = Arc::new(SurfaceBounds::from_mesh(mesh, Some((cached, bounds))));
                    }
                    // Color edits can change the uniforms without affecting tessellation.
                    cached.clone_from(mesh);
                }
            })
            .or_insert_with(|| (mesh.clone(), Arc::new(SurfaceBounds::from_mesh(mesh, None))));

        ResolvedMeshGradient {
            id,
            color_interpolation: mesh.color_interpolation(),
        }
    }

    fn retain(&mut self, active: &HashSet<MeshGradientId>) {
        self.entries.retain(|id, _| active.contains(id));
    }
}

fn have_matching_surface_bounds_inputs(left: &MeshGradient, right: &MeshGradient) -> bool {
    let compare_colors = uses_vertex_colors(left);
    if left.dimensions() != right.dimensions()
        || compare_colors != uses_vertex_colors(right)
        || (compare_colors && left.color_space() != right.color_space())
    {
        return false;
    }
    left.points()
        .iter()
        .zip(right.points())
        .all(|(left, right)| {
            left.position == right.position && (!compare_colors || left.color == right.color)
        })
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

// Check only changed layers, before computing bounds or uploading uniforms.
// Boundary extrapolation can amplify coordinates by 3 per axis, and the
// absolute Catmull-Rom weights sum to less than 2 per axis. Reserve extra
// room for snapping edges, centering the node and rounding.
fn can_render_mesh(mesh: &MeshGradient, size: Vec2, transform: Affine2) -> bool {
    use InterpolationColorSpace::*;
    const LIMIT: f32 = f32::MAX / 128.;
    if !size.is_finite()
        || !transform.is_finite()
        || transform.translation.abs().max_element() > LIMIT
    {
        return false;
    }
    let [x, y] = compute_physical_axes(size, transform.matrix2);
    let scale = (x.abs() + y.abs())
        .max_element()
        .max(size.max_element() as f64)
        .max(1.);
    let position_limit = (LIMIT as f64 / scale) as f32;
    if position_limit < 1. {
        return false;
    }
    // Bound the inputs to the cubic Oklab and power-law sRGB conversions.
    // HSL and HSV multiply two channels before decoding sRGB. Hue is
    // reduced modulo one before interpolation.
    let space = mesh.color_space();
    let limits = match space {
        LinearRgba => [LIMIT; 3],
        Srgba => [1e14; 3],
        Oklaba => [1e11; 3],
        Oklcha | OklchaLong => [1e11, 1e11, f32::MAX],
        Hsla | HslaLong | Hsva | HsvaLong => [f32::MAX, 1e6, 1e6],
        Okhsla | OkhslaLong => [f32::MAX, LIMIT, LIMIT],
    };
    mesh.points().iter().all(|point| {
        if !point
            .position
            .abs()
            .cmple(Vec2::splat(position_limit))
            .all()
        {
            return false;
        }
        // Conversion can hide non-finite inputs, such as a NaN hue at black.
        if !read_color_components(point.color)
            .into_iter()
            .all(f32::is_finite)
        {
            return false;
        }
        let [a, b, c, alpha] = space.to_components(point.color);
        if !(a.abs() <= limits[0]
            && b.abs() <= limits[1]
            && c.abs() <= limits[2]
            && (0.0..=1.0).contains(&alpha))
        {
            return false;
        }
        if matches!(space, Okhsla | OkhslaLong) {
            // The shader also samples a lightness/chroma fallback for saturated blues.
            let lab = bevy_color::Oklaba::from(point.color);
            return [lab.lightness, lab.a, lab.b]
                .iter()
                .all(|v| v.abs() <= 1e11 / 16.);
        }
        true
    })
}

impl ResolvedGradient {
    fn is_mesh(&self) -> bool {
        matches!(self, Self::Mesh(_))
    }
}

pub struct ExtractedGradient {
    pub stack_index: u32,
    pub transform: Affine2,
    pub rect: Rect,
    pub clip: Option<CalculatedClip>,
    pub stops: Vec<(LinearRgba, f32, f32)>,
    pub node_type: NodeType,
    /// Border radius of the UI node.
    /// Ordering: top left, top right, bottom right, bottom left.
    pub border_radius: ResolvedBorderRadius,
    /// Border thickness of the UI node.
    /// Ordering: left, top, right, bottom.
    pub border: BorderRect,
    pub resolved_gradient: ResolvedGradient,
    pub color_space: InterpolationColorSpace,
}

/// A render-world resource that stores all gradients in the scene.
#[derive(Resource, Default)]
pub struct ExtractedGradients {
    /// The list of gradients grouped by their main-world entity, along with each group's target camera entity.
    ///
    /// This is a two-level data structure so that we can quickly remove all
    /// gradients associated with a main-world entity when it changes.
    pub items: MainEntityHashMap<(Entity, EntityIndexMap<ExtractedGradient>)>,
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
    gradients_query: Extract<
        Query<
            (
                Entity,
                &ComputedNode,
                &ComputedStackIndex,
                &ComputedUiTargetCamera,
                &ComputedUiRenderTargetInfo,
                &UiGlobalTransform,
                &InheritedVisibility,
                Option<&CalculatedClip>,
                AnyOf<(&BackgroundGradient, &BorderGradient)>,
            ),
            Or<(
                Changed<ComputedNode>,
                Changed<ComputedStackIndex>,
                Changed<ComputedUiTargetCamera>,
                Changed<ComputedUiRenderTargetInfo>,
                Changed<UiGlobalTransform>,
                Changed<InheritedVisibility>,
                Changed<CalculatedClip>,
                Changed<BackgroundGradient>,
                Changed<BorderGradient>,
            )>,
        >,
    >,
    unfilitered_gradients_query: Extract<
        Query<(
            Entity,
            &ComputedNode,
            &ComputedStackIndex,
            &ComputedUiTargetCamera,
            &ComputedUiRenderTargetInfo,
            &UiGlobalTransform,
            &InheritedVisibility,
            Option<&CalculatedClip>,
            AnyOf<(&BackgroundGradient, &BorderGradient)>,
        )>,
    >,
    (
        mut removed_computed_node_query,
        mut removed_computed_stack_index_query,
        mut removed_computed_ui_target_camera_query,
        mut removed_computed_ui_render_target_info_query,
        mut removed_ui_global_transform_query,
        mut removed_inherited_visibility_query,
        mut removed_calculated_clip_query,
        mut removed_background_gradient_query,
        mut removed_border_gradient_query,
    ): (
        Extract<RemovedComponents<ComputedNode>>,
        Extract<RemovedComponents<ComputedStackIndex>>,
        Extract<RemovedComponents<ComputedUiTargetCamera>>,
        Extract<RemovedComponents<ComputedUiRenderTargetInfo>>,
        Extract<RemovedComponents<UiGlobalTransform>>,
        Extract<RemovedComponents<InheritedVisibility>>,
        Extract<RemovedComponents<CalculatedClip>>,
        Extract<RemovedComponents<BackgroundGradient>>,
        Extract<RemovedComponents<BorderGradient>>,
    ),
    camera_map: Extract<UiCameraMap>,
    mut nodes_processed_this_frame: Local<MainEntityHashSet>,
    mut warned_invalid_mesh: Local<bool>,
) {
    nodes_processed_this_frame.clear();
    let mut camera_mapper = camera_map.get_mapper();
    let mut sorted_stops = vec![];

    for (
        entity,
        uinode,
        stack_index,
        camera,
        target,
        transform,
        inherited_visibility,
        clip,
        (gradient, gradient_border),
    ) in gradients_query.iter().chain(
        removed_calculated_clip_query
            .read()
            .filter_map(|entity| unfilitered_gradients_query.get(entity).ok()),
    ) {
        let main_entity = MainEntity::from(entity);

        // If there were any previous gradients for this entity, despawn them.
        for (render_entity, _) in extracted_gradients
            .items
            .get_mut(&main_entity)
            .iter_mut()
            .flat_map(|(_, gradients)| gradients.drain(..))
        {
            commands.entity(render_entity).despawn();
        }

        let Some(stack_index) = stack_index.get() else {
            continue;
        };

        // Skip invisible images
        if !inherited_visibility.get() {
            continue;
        }

        let Some(extracted_camera_entity) = camera_mapper.map(camera) else {
            continue;
        };
        if let Some((camera_entity, _)) = extracted_gradients.items.get_mut(&main_entity) {
            *camera_entity = extracted_camera_entity;
        }

        let context = ValContext::new(
            target.scale_factor(),
            target.physical_size().as_vec2(),
            uinode.em_size,
            uinode.rem_size,
        );
        for (gradients, node_type, border_layer) in [
            (gradient.map(|g| &g.0), NodeType::Rect, false),
            (
                gradient_border.map(|g| &g.0),
                NodeType::Border(BORDER_ALL),
                true,
            ),
        ]
        .into_iter()
        .filter_map(|(g, n, border_layer)| g.map(|g| (g, n, border_layer)))
        {
            for (layer, gradient) in gradients.iter().enumerate() {
                if gradient.is_empty() {
                    continue;
                }

                nodes_processed_this_frame.insert(main_entity);

                let (stops, resolved_gradient) = if let Some(color) = gradient.get_single() {
                    // With a single color stop there's no gradient, fill the node with the color
                    let length = compute_gradient_line_length(0.0, uinode.size);
                    let stops = compute_color_stops(
                        &[
                            ColorStop::new(color, Val::Percent(0.0)),
                            ColorStop::new(color, Val::Percent(100.0)),
                        ],
                        &context,
                        length,
                        &mut sorted_stops,
                    );
                    (stops, ResolvedGradient::Linear { angle: 0.0 })
                } else {
                    match gradient {
                        Gradient::Linear(LinearGradient { angle, stops, .. }) => {
                            let length = compute_gradient_line_length(*angle, uinode.size);
                            let stops =
                                compute_color_stops(stops, &context, length, &mut sorted_stops);
                            (stops, ResolvedGradient::Linear { angle: *angle })
                        }
                        Gradient::Radial(RadialGradient {
                            position: center,
                            shape,
                            stops,
                            ..
                        }) => {
                            let center = center.resolve(&context, uinode.size);
                            let size = shape.resolve(&context, uinode.size, center);
                            let stops =
                                compute_color_stops(stops, &context, size.x, &mut sorted_stops);
                            (stops, ResolvedGradient::Radial { center, size })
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
                            let mut stops: Vec<_> = stops
                                .iter()
                                .map(|stop| {
                                    if stop.angle.is_none() {
                                        (stop.color.to_linear(), f32::NAN, stop.hint)
                                    } else {
                                        sorted_stops_drain.next().unwrap()
                                    }
                                })
                                .collect();
                            interpolate_color_stops(&mut stops, 0., TAU);
                            (
                                stops,
                                ResolvedGradient::Conic {
                                    start: *start,
                                    center,
                                },
                            )
                        }
                        Gradient::Mesh(mesh) => {
                            if !can_render_mesh(mesh, uinode.size, transform.into()) {
                                if !*warned_invalid_mesh {
                                    warn!("Skipping mesh gradient with invalid numeric values on {main_entity:?}, layer {layer}. Further warnings are suppressed.");
                                    *warned_invalid_mesh = true;
                                }
                                continue;
                            }
                            let id = MeshGradientId {
                                main_entity,
                                layer: layer as u32,
                                border: border_layer,
                            };
                            (
                                Vec::new(),
                                ResolvedGradient::Mesh(surface_cache.resolve(id, mesh)),
                            )
                        }
                    }
                };
                extracted_gradients
                    .items
                    .entry(main_entity)
                    .or_insert_with(|| (extracted_camera_entity, Default::default()))
                    .1
                    .insert(
                        commands.spawn_empty().id(),
                        ExtractedGradient {
                            stack_index,
                            transform: transform.into(),
                            stops,
                            rect: Rect {
                                min: Vec2::ZERO,
                                max: uinode.size,
                            },
                            clip: clip.cloned(),
                            node_type,
                            border_radius: uinode.border_radius,
                            border: uinode.border,
                            resolved_gradient,
                            color_space: gradient.get_color_space(),
                        },
                    );
            }
        }
    }

    // Only remove the render-world data if we didn't handle the node above.
    // It's possible that a relevant component was removed and added in the same
    // frame.
    for main_entity in removed_computed_node_query
        .read()
        .chain(removed_computed_stack_index_query.read())
        .chain(removed_computed_ui_target_camera_query.read())
        .chain(removed_computed_ui_render_target_info_query.read())
        .chain(removed_ui_global_transform_query.read())
        .chain(removed_inherited_visibility_query.read())
        .chain(removed_background_gradient_query.read())
        .chain(removed_border_gradient_query.read())
    {
        let main_entity = MainEntity::from(main_entity);
        if nodes_processed_this_frame.contains(&main_entity) {
            continue;
        }
        let Some((_, mut extracted_nodes)) = extracted_gradients.items.remove(&main_entity) else {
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
    extracted_gradients: ResMut<ExtractedGradients>,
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

    for (main_entity, (extracted_camera_entity, sub_gradients)) in extracted_gradients.items.iter()
    {
        if current_camera_entity != *extracted_camera_entity {
            current_phase = render_views.get(*extracted_camera_entity).ok().and_then(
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
            current_camera_entity = *extracted_camera_entity;
        }

        let Some((target_format, ui_anti_alias, transparent_phase)) = current_phase.as_mut() else {
            continue;
        };
        for (render_entity, gradient) in sub_gradients.iter() {
            let (is_mesh, mesh_color_interpolation) = match &gradient.resolved_gradient {
                ResolvedGradient::Mesh(mesh) => (true, mesh.color_interpolation),
                _ => (false, MeshGradientColorInterpolation::Vertex),
            };
            let pipeline = pipelines.specialize(
                &pipeline_cache,
                &gradients_pipeline,
                UiGradientPipelineKey {
                    anti_alias: matches!(ui_anti_alias, None | Some(UiAntiAlias::On)),
                    color_space: gradient.color_space,
                    mesh: is_mesh,
                    mesh_color_interpolation,
                    mesh_border: is_mesh && matches!(gradient.node_type, NodeType::Border(_)),
                    mesh_clipped: is_mesh && gradient_has_clip_rects(gradient),
                    mesh_flipped: is_mesh
                        && gradient.transform.matrix2.determinant().is_sign_negative(),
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
                    gradient.stack_index as f32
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
    view_uniforms: Res<ViewUniforms>,
    gradients_pipeline: Res<GradientPipeline>,
    mut phases: ResMut<ViewSortedRenderPhases<TransparentUi>>,
    mut previous_len: Local<usize>,
) {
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

        for ui_phase in phases.values_mut() {
            for item_index in 0..ui_phase.items.len() {
                let item = &mut ui_phase.items[item_index];
                if let Some(gradient) = extracted_gradients
                    .items
                    .get(&item.main_entity())
                    .and_then(|(_, subgradients)| subgradients.get(&item.entity()))
                {
                    *item.batch_range_mut() = item_index as u32..item_index as u32 + 1;
                    if gradient.resolved_gradient.is_mesh() {
                        continue;
                    }
                    let uinode_rect = gradient.rect;

                    let rect_size = uinode_rect.size();

                    // Specify the corners of the node
                    let corner_points = QUAD_VERTEX_POSITIONS.map(|pos| pos * rect_size);
                    let positions =
                        corner_points.map(|pos| gradient.transform.transform_point2(pos));

                    let uvs = { [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y] };

                    let mut flags = if let NodeType::Border(borders) = gradient.node_type {
                        borders
                    } else {
                        0
                    };

                    let (g_start, g_dir, g_flags) = match gradient.resolved_gradient {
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
                        ResolvedGradient::Mesh(_) => unreachable!(),
                    };

                    flags |= g_flags;

                    let vertices = clip_polygon(
                        gradient.clip.as_ref(),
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

                    let range = 0..gradient.stops.len() - 1;
                    let mut segment_count = 0;

                    for stop_index in range {
                        let mut start_stop = gradient.stops[stop_index];
                        let end_stop = gradient.stops[stop_index + 1];
                        if start_stop.1 == end_stop.1 {
                            if stop_index == gradient.stops.len() - 2 {
                                if 0 < segment_count {
                                    start_stop.0 = LinearRgba::NONE;
                                }
                            } else {
                                continue;
                            }
                        }
                        let start_color = gradient.color_space.to_components(start_stop.0);
                        let end_color = gradient.color_space.to_components(end_stop.0);
                        let mut stop_flags = flags;
                        if 0. < start_stop.1 && (stop_index == 0 || segment_count == 0) {
                            stop_flags |= shader_flags::FILL_START;
                        }
                        if stop_index == gradient.stops.len() - 2 {
                            stop_flags |= shader_flags::FILL_END;
                        }

                        for &(position, (uv, point)) in &vertices {
                            ui_meta.vertices.push(UiGradientVertex {
                                position: position.extend(0.).into(),
                                uv: uv.into(),
                                flags: stop_flags,
                                radius: gradient.border_radius.into(),
                                border: [
                                    gradient.border.min_inset.x,
                                    gradient.border.min_inset.y,
                                    gradient.border.max_inset.x,
                                    gradient.border.max_inset.y,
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
// A clip entry occupies three vec4 values. The fixed bound keeps the style
// block finite while supporting deeply nested UI clipping on WebGL2.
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
    // Both uniform arrays are tightly packed vec4s. Include the old extent on
    // shrink so inactive slots stay zero even if a later grid grows again.
    fn write_changes(&self, old: &Self, len: usize, mut write: impl FnMut(u64, &[u8])) {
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

// Retained entities can outlive the device. Force preparation to acquire
// fresh bindings and topology even when the mesh itself has not changed.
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
            let len = entry
                .style
                .get()
                .point_count()
                .max(style_value.point_count());
            let buffer = entry
                .points
                .buffer()
                .expect("cached point buffer was initialized");
            points_value.write_changes(entry.points.get(), len, |offset, bytes| {
                render_queue.write_buffer(buffer, offset, bytes);
            });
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

fn gradient_has_clip_rects(gradient: &ExtractedGradient) -> bool {
    gradient
        .clip
        .as_ref()
        .and_then(CalculatedClip::rects)
        .is_some_and(|rects| !rects.is_empty())
}

fn build_mesh_gradient_points_uniform(mesh: &MeshGradient) -> MeshGradientPointsUniform {
    let mut positions = [Vec4::ZERO; MAX_MESH_GRADIENT_POINTS];
    let mut colors = [Vec4::ZERO; MAX_MESH_GRADIENT_POINTS];
    let uses_okhsl = matches!(
        mesh.color_space(),
        InterpolationColorSpace::Okhsla | InterpolationColorSpace::OkhslaLong
    );
    for (index, point) in mesh.points().iter().enumerate() {
        positions[index] = point.position.extend(0.0).extend(0.0);
        colors[index] = Vec4::from_array(mesh.color_space().to_components(point.color));
        if uses_okhsl {
            let lab = Oklaba::from(point.color);
            positions[index].z = lab.lightness;
            positions[index].w = hypot(lab.a, lab.b);
        }
    }
    if mesh.color_space().is_hue_based() {
        unwrap_mesh_hues(
            &mut colors[..mesh.points().len()],
            mesh.width(),
            mesh.color_space(),
        );
    }
    MeshGradientPointsUniform { positions, colors }
}

/// Choose one continuous hue field before uploading the control points. A grid
/// can contain hue cycles, so independently choosing paths on all four edges of
/// a cell is not always possible. Use a fixed spanning tree: the first column,
/// followed by each row. Every patch then reads the same lifted control hues.
fn unwrap_mesh_hues(colors: &mut [Vec4], width: usize, space: InterpolationColorSpace) {
    let hue_channel = if matches!(
        space,
        InterpolationColorSpace::Oklcha | InterpolationColorSpace::OklchaLong
    ) {
        2
    } else {
        0
    };
    // Match the shared shader's saturation/chroma guard. Resolve undefined hues
    // from the nearest chromatic grid point before choosing winding, so gray
    // points do not introduce arbitrary hue excursions.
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
    // Visit children first so each edge uses both original hues. Wrapping a
    // lifted hue can round it enough to reverse the long path for equal hues.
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

fn build_mesh_gradient_style_uniform(
    gradient: &ExtractedGradient,
    mesh: &MeshGradient,
) -> Result<(MeshGradientStyleUniform, Option<MeshGradientClipUniform>), MeshUniformError> {
    let size = gradient.rect.size();
    if !size.is_finite() || size.x <= 0.0 || size.y <= 0.0 || !gradient.transform.is_finite() {
        return Err(MeshUniformError::Invalid);
    }

    let clip_rects = match gradient.clip.as_ref() {
        Some(clip) => clip.rects().ok_or(MeshUniformError::FullyClipped)?,
        None => &[],
    };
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

    let clip_uniform = (!clip_rects.is_empty()).then(|| {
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
        MeshGradientClipUniform {
            metadata: UVec4::new(clip_rects.len() as u32, 0, 0, 0),
            clip_rects: uniform_clip_rects,
            clip_transform_x,
            clip_transform_y,
        }
    });

    let radius: [[f32; 4]; 2] = gradient.border_radius.into();
    let flags = match gradient.node_type {
        NodeType::Border(flags) => flags,
        NodeType::Rect | NodeType::Inverted => 0,
    };
    let transform = Mat3::from(gradient.transform);
    let style = MeshGradientStyleUniform {
        transform_x: transform.row(0).extend(0.0),
        transform_y: transform.row(1).extend(0.0),
        radius_x: Vec4::from_array(radius[0]),
        radius_y: Vec4::from_array(radius[1]),
        border: Vec4::from((gradient.border.min_inset, gradient.border.max_inset)),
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
    active.extend(
        extracted_gradients
            .items
            .values()
            .flat_map(|(_, gradients)| gradients.values())
            .filter_map(|gradient| match &gradient.resolved_gradient {
                ResolvedGradient::Mesh(mesh) => Some(mesh.id),
                _ => None,
            }),
    );

    for phase in phases.values() {
        for (_, item) in &phase.items {
            let Some(gradient) = extracted_gradients
                .items
                .get(&item.main_entity())
                .and_then(|(_, gradients)| gradients.get(&item.entity()))
            else {
                continue;
            };
            let ResolvedGradient::Mesh(mesh) = &gradient.resolved_gradient else {
                continue;
            };
            if gradient
                .clip
                .as_ref()
                .is_some_and(CalculatedClip::is_fully_clipped)
            {
                continue;
            }
            let (grid, bounds) = &surface_cache.entries[&mesh.id];
            let axes = compute_physical_axes(gradient.rect.size(), gradient.transform.matrix2);
            let selection = quality_states
                .entry(mesh.id)
                .or_default()
                .update(bounds, axes);
            if selection.report_cap {
                warn!(
                    "mesh gradient reached its adaptive tessellation cap: {} triangles, maximum axis subdivision {}, geometry error {:.3}px, color error {:.4}",
                    selection.key.count_triangles(),
                    selection.key.find_maximum_subdivisions(),
                    selection.error.geometry,
                    selection.error.color,
                );
            }

            if let Ok(mut gpu) = prepared.get_mut(item.entity()) {
                if gpu.topology.key != *selection.key {
                    gpu.topology = topology_cache.get(selection.key, &render_device);
                }
                invalid.remove(&mesh.id);
                continue;
            }

            let (style_value, clip_value) = match build_mesh_gradient_style_uniform(gradient, grid)
            {
                Ok(uniform) => uniform,
                Err(MeshUniformError::FullyClipped) => continue,
                Err(error) => {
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
                build_mesh_gradient_points_uniform(grid),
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

    // Extraction may have replaced every entity using a topology. Reacquire
    // current-frame owners before releasing entries with no remaining users.
    // Deferred component insertions already hold their topology references.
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
mod tests {
    use super::*;
    use bevy_asset::{uuid::Uuid, AssetId};
    use bevy_color::{Color, ColorToComponents, Hsla, Hsva, Okhsla, Oklcha};
    use bevy_math::{Mat2, Vec4Swizzles};
    use bevy_shader::{ShaderCache, ShaderCacheSource};
    use bevy_ui::{CalculatedClipRect, InColorSpace, MeshGradientPoint};
    use smallvec::SmallVec;

    #[test]
    fn mesh_rendering_skips_invalid_values_and_recovers_after_edits() {
        let mut mesh = MeshGradient::from_colors([[Color::WHITE; 2]; 2]);
        let valid = |m: &MeshGradient| can_render_mesh(m, Vec2::splat(512.), Affine2::IDENTITY);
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
            &mesh,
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
    fn every_mesh_shader_permutation_compiles() {
        let mut cache = create_gradient_shader_cache();
        let mesh_shader_id = create_shader_id(1);
        let mut permutation = 0;

        for anti_alias in [false, true] {
            for color_space in [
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
            ] {
                for mesh_color_interpolation in [
                    MeshGradientColorInterpolation::Vertex,
                    MeshGradientColorInterpolation::Bicubic,
                ] {
                    for mesh_border in [false, true] {
                        for mesh_clipped in [false, true] {
                            let key = UiGradientPipelineKey {
                                anti_alias,
                                color_space,
                                mesh: true,
                                mesh_color_interpolation,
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
        for (index, color_space) in [
            InterpolationColorSpace::Oklaba,
            InterpolationColorSpace::Oklcha,
            InterpolationColorSpace::OklchaLong,
            InterpolationColorSpace::Okhsla,
            InterpolationColorSpace::OkhslaLong,
            InterpolationColorSpace::Srgba,
            InterpolationColorSpace::LinearRgba,
            InterpolationColorSpace::Hsla,
            InterpolationColorSpace::HslaLong,
            InterpolationColorSpace::Hsva,
            InterpolationColorSpace::HsvaLong,
        ]
        .into_iter()
        .enumerate()
        {
            let key = UiGradientPipelineKey {
                anti_alias: true,
                color_space,
                mesh: false,
                mesh_color_interpolation: MeshGradientColorInterpolation::Vertex,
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
    fn cached_mesh_refreshes_colors_even_when_bounds_are_reused() {
        let mut cache = MeshGradientSurfaceCache::default();
        let id = MeshGradientId {
            main_entity: Entity::PLACEHOLDER.into(),
            layer: 0,
            border: false,
        };
        let mut mesh = create_full_capacity_mesh()
            .with_color_interpolation(MeshGradientColorInterpolation::Bicubic);
        cache.resolve(id, &mesh);
        let bounds = Arc::clone(&cache.entries[&id].1);

        mesh.points_mut()[0].color = Color::linear_rgba(0.5, 0.1, 0.2, 0.3);
        cache.resolve(id, &mesh);
        let (cached, current) = &cache.entries[&id];
        assert_eq!(cached, &mesh);
        assert!(Arc::ptr_eq(current, &bounds));

        mesh.set_color_interpolation(MeshGradientColorInterpolation::Vertex);
        cache.resolve(id, &mesh);
        assert!(!Arc::ptr_eq(&cache.entries[&id].1, &bounds));
    }

    #[test]
    fn surface_bounds_cache_uses_only_inputs_that_affect_bounds() {
        let mut left = create_full_capacity_mesh();
        let mut right = left.clone();
        right.points_mut()[0].color = Color::linear_rgba(8.0, -2.0, 1.0, 0.5);
        assert!(!have_matching_surface_bounds_inputs(&left, &right));

        left.set_color_interpolation(MeshGradientColorInterpolation::Bicubic);
        right.set_color_interpolation(MeshGradientColorInterpolation::Bicubic);
        assert!(have_matching_surface_bounds_inputs(&left, &right));

        left.set_color_interpolation(MeshGradientColorInterpolation::Vertex);
        left.set_color_space(InterpolationColorSpace::Hsva);
        assert!(have_matching_surface_bounds_inputs(&left, &right));

        right.set_color_interpolation(MeshGradientColorInterpolation::Vertex);
        assert!(!have_matching_surface_bounds_inputs(&left, &right));
        right.set_color_space(InterpolationColorSpace::HsvaLong);
        assert!(have_matching_surface_bounds_inputs(&left, &right));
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

    fn create_extracted_gradient(clip: Option<CalculatedClip>) -> ExtractedGradient {
        ExtractedGradient {
            stack_index: 0,
            transform: Affine2::IDENTITY,
            rect: Rect::from_corners(Vec2::ZERO, Vec2::new(320.0, 180.0)),
            clip,
            stops: Vec::new(),
            node_type: NodeType::Rect,
            border_radius: ResolvedBorderRadius::default(),
            border: BorderRect::default(),
            resolved_gradient: ResolvedGradient::Linear { angle: 0.0 },
            color_space: InterpolationColorSpace::LinearRgba,
        }
    }

    #[test]
    fn empty_clipping_uses_the_unclipped_mesh_resources() {
        let mesh = create_full_capacity_mesh();
        for clip in [None, Some(CalculatedClip::Rects(SmallVec::new()))] {
            let gradient = create_extracted_gradient(clip);
            assert!(!gradient_has_clip_rects(&gradient));
            let (_, clip_uniform) = build_mesh_gradient_style_uniform(&gradient, &mesh).unwrap();
            assert!(clip_uniform.is_none());
        }
        let fully_clipped = create_extracted_gradient(Some(CalculatedClip::FullyClipped));
        assert!(matches!(
            build_mesh_gradient_style_uniform(&fully_clipped, &mesh),
            Err(MeshUniformError::FullyClipped)
        ));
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

        // Preparation reacquires the cached buffer before it sweeps unused
        // entries. The pending insertion owns it before commands are applied.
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
                    mesh: true,
                    mesh_color_interpolation: interpolation,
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
                    mesh: false,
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
                // WESL may emit independent declarations in a different
                // order. Compare complete declarations, preserving every
                // function's statement order and expression text.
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
                let short_points = build_mesh_gradient_points_uniform(&make_mesh(short));
                let long_points = build_mesh_gradient_points_uniform(&make_mesh(long));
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
        let mut old = build_mesh_gradient_points_uniform(&mesh);
        let mut bytes = encode(&old);
        let mut old_len = mesh.points().len();
        let mut upload = |mesh: &MeshGradient| {
            let new = build_mesh_gradient_points_uniform(mesh);
            let mut written = 0;
            let len = mesh.points().len();
            new.write_changes(&old, old_len.max(len), |offset, data| {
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
        upload(&create_full_capacity_mesh());
    }

    #[test]
    fn full_capacity_uniform_is_webgl2_safe_and_preserves_control_data() {
        assert!(MeshGradientPointsUniform::SHADER_SIZE.get() <= 16 * 1024);
        assert!(MeshGradientStyleUniform::SHADER_SIZE.get() <= 16 * 1024);
        assert!(MeshGradientClipUniform::SHADER_SIZE.get() <= 16 * 1024);
        let mesh = create_full_capacity_mesh();
        let points = build_mesh_gradient_points_uniform(&mesh);
        let (style, clip) =
            build_mesh_gradient_style_uniform(&create_extracted_gradient(None), &mesh).unwrap();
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
            let points = build_mesh_gradient_points_uniform(&mesh);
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
            let points = build_mesh_gradient_points_uniform(&mesh);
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
            // A subpixel move must not switch hue paths or produce a visible
            // color jump, including at the saturated-blue gamut cusp.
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
            let mut gradient = create_extracted_gradient(Some(clip));
            for kind in [NodeType::Rect, NodeType::Border(BORDER_ALL)] {
                gradient.node_type = kind;
                let (_, clip) = build_mesh_gradient_style_uniform(&gradient, &mesh).unwrap();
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
        let mut gradient =
            create_extracted_gradient(Some(CalculatedClip::Rects(SmallVec::from_iter([
                clip_rect,
            ]))));
        gradient.transform = Affine2::from_mat2_translation(
            Mat2::from_cols(Vec2::new(-2.0, 3.0), Vec2::new(5.0, 7.0)),
            Vec2::new(11.0, 13.0),
        );
        gradient.border = BorderRect {
            min_inset: Vec2::new(2.0, 3.0),
            max_inset: Vec2::new(5.0, 7.0),
        };
        let (style, clip) =
            build_mesh_gradient_style_uniform(&gradient, &create_full_capacity_mesh()).unwrap();
        let clip = clip.unwrap();

        assert_eq!(style.metadata.z, 0);
        assert_eq!(style.border, Vec4::new(2.0, 3.0, 5.0, 7.0));
        assert_eq!(clip.metadata.x, 1);
        assert_eq!(clip.clip_rects[0], Vec4::new(2.0, 3.0, 17.0, 19.0));
        // A non-axis-aligned transform must preserve row/column ordering in
        // both uniforms, including a mirrored node and each translation.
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
                &create_extracted_gradient(Some(CalculatedClip::Rects(clips))),
                &create_full_capacity_mesh(),
            ),
            Err(MeshUniformError::TooManyClips(count)) if count == MAX_MESH_GRADIENT_CLIPS + 1
        ));
    }
}
