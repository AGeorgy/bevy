use crate::extract::Scenes;
use bevy_asset::{load_embedded_asset, AssetServer, Handle};
use bevy_core_pipeline::FullscreenShader;
use bevy_ecs::{entity::EntityHashMap, prelude::*};
use bevy_math::{Affine2, UVec4, Vec4};
use bevy_render::{
    render_resource::{binding_types::storage_buffer_read_only_sized, *},
    renderer::{RenderDevice, RenderQueue},
    view::ViewTarget,
};
use bevy_sdf::Shape;
use bevy_shader::Shader;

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
            &BindGroupLayoutEntries::single(
                ShaderStages::FRAGMENT,
                storage_buffer_read_only_sized(false, None),
            ),
        ),
        vertex: vertex.clone(),
        fragment: load_embedded_asset!(assets.as_ref(), "shaders/shape.wesl"),
    });
}

impl SpecializedRenderPipeline for Pipeline {
    type Key = TextureFormat;
    fn specialize(&self, format: TextureFormat) -> RenderPipelineDescriptor {
        RenderPipelineDescriptor {
            label: Some("fullscreen SDF UI".into()),
            layout: vec![self.layout.clone()],
            vertex: self.vertex.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: self.fragment.clone(),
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
    color: Vec4,
    info: UVec4,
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
        let count = leaves.iter().try_fold(0usize, |n, leaf| {
            n.checked_add(1 + leaf.clips.rects()?.len())
        });
        let capacity = limits
            .max_storage_buffer_binding_size
            .min(limits.max_buffer_size)
            / Record::min_size();
        if limits.max_storage_buffers_per_shader_stage == 0
            || count.is_none_or(|n| n as u64 > capacity)
        {
            bevy_log::error_once!("SDF view exceeds device storage limits");
            continue;
        }
        let mut records = Vec::new();
        for leaf in leaves {
            let clips = leaf.clips.rects().unwrap_or_default();
            let offset = Affine2::from_translation(-leaf.origin);
            let mut record = Record::transform(leaf.inverse * offset);
            let (kind, w, h) = match leaf.geometry {
                Shape::Circle(r) => (0, r.get(), r.get()),
                Shape::Rectangle(w, h) => (1, w.get() * 0.5, h.get() * 0.5),
            };
            let c = leaf.fill.color();
            record.bounds = Vec4::new(w, h, 0., 0.);
            record.color = Vec4::new(c.red, c.green, c.blue, c.alpha);
            record.info = UVec4::new(kind, clips.len() as u32, 0, 0);
            records.push(record);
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
        let mut buffer = StorageBuffer::from(records);
        buffer.write_buffer(&device, &queue);
        let id = variants.specialize(&cache, &pipeline, target.main_texture_format());
        let group = device.create_bind_group(
            "sdf scene",
            &cache.get_bind_group_layout(&pipeline.layout),
            &BindGroupEntries::single(&buffer),
        );
        draws.0.insert(view, (id, group));
    }
}
