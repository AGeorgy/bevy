extern crate alloc;
use crate::{prepare::Draws, SdfViewState};
use bevy_ecs::prelude::*;
use bevy_render::{
    camera::ExtractedCamera,
    render_resource::{
        LoadOp, Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, StoreOp,
    },
    renderer::{RenderContext, ViewQuery},
    view::ViewTarget,
};

/// Optional render-world receipt for a single SDF view. The number counts
/// top-level entries encoded in the last draw, before fragment coverage.
/// A zero means the view had no drawable content or was still pending.
#[derive(Resource, Default, Clone)]
pub struct SdfSubmission(alloc::sync::Arc<core::sync::atomic::AtomicUsize>);
impl SdfSubmission {
    /// Count submitted entries plus proven rejections for a single-view trial.
    pub fn accounted(&self, experiment: Option<&crate::diagnostics::Experiment>) -> usize {
        self.entries() + experiment.map_or(0, crate::variants::Experiment::rejected)
    }
    /// Number of complete entries submitted by the last SDF camera.
    pub fn entries(&self) -> usize {
        self.0.load(core::sync::atomic::Ordering::Acquire)
    }
}

pub(crate) fn draw(
    profile: Option<Res<crate::diagnostics::FrameProfile>>,
    trial: Option<Res<crate::diagnostics::IsolatedTrial>>,
    device: Res<bevy_render::renderer::RenderDevice>,
    queue: Res<bevy_render::renderer::RenderQueue>,
    receipt: Option<Res<SdfSubmission>>,
    view: ViewQuery<(&ViewTarget, &ExtractedCamera)>,
    draws: Res<Draws>,
    cache: Res<PipelineCache>,
    mut context: RenderContext,
) {
    let started = profile.as_ref().map(|_| std::time::Instant::now());
    let scene = draws.0.get(&view.entity());
    let (target, camera) = view.into_inner();
    let ready = scene.filter(|draw| {
        SdfViewState::from_pipeline(cache.get_render_pipeline_state(draw.id)) == SdfViewState::Ready
            && draw.layer.as_ref().is_none_or(|l| {
                cache.get_render_pipeline(l.present).is_some()
                    && l.warp
                        .as_ref()
                        .is_none_or(|(id, _)| cache.get_render_pipeline(*id).is_some())
            })
            && draw
                .passes
                .iter()
                .all(|surface| cache.get_render_pipeline(surface.id).is_some())
    });
    if let Some(draw) = ready {
        for surface in &draw.passes {
            let mut pass = context.begin_tracked_render_pass(RenderPassDescriptor {
                label: Some("SDF isolated source"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &surface.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Default::default()),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_render_pipeline(cache.get_render_pipeline(surface.id).unwrap());
            pass.set_bind_group(0, &surface.group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
    if let Some(draw) = ready
        && let Some(layer) = &draw.layer
    {
        if !layer.regions.is_empty() || layer.warp.is_some() {
            // Replacement writes transparent pixels too, clearing vacated
            // shapes. The first update covers the complete layer.
            let mut update = context.begin_tracked_render_pass(RenderPassDescriptor {
                label: Some("refresh SDF layer"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &layer.image.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Load,
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            if let Some((id, group)) = &layer.warp {
                update.set_render_pipeline(cache.get_render_pipeline(*id).unwrap());
                update.set_bind_group(0, group, &[]);
                update.draw(0..3, 0..1);
            }
            update.set_render_pipeline(cache.get_render_pipeline(draw.id).unwrap());
            update.set_bind_group(0, &draw.groups[0], &[]);
            for r in &layer.regions {
                update.set_scissor_rect(r.min.x, r.min.y, r.width(), r.height());
                update.draw(0..3, 0..1);
            }
        }
        let mut present = context.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("composite retained SDF layer"),
            color_attachments: &[Some(target.get_unsampled_color_attachment())],
            ..Default::default()
        });
        present.set_render_pipeline(cache.get_render_pipeline(layer.present).unwrap());
        present.set_bind_group(0, &layer.image.group, &[]);
        present.draw(0..3, 0..1);
        layer
            .valid
            .store(true, core::sync::atomic::Ordering::Release);
        if let (Some(profile), Some(t)) = (profile, started) {
            profile.update(|s| {
                s.encode_ns = t.elapsed().as_nanos() as u64;
                s.passes = 1 + usize::from(!layer.regions.is_empty() || layer.warp.is_some());
                s.draws = 1 + layer.regions.len() + usize::from(layer.warp.is_some());
                s.entries = draw.entries;
            });
        }
        if let Some(stats) = receipt {
            stats
                .0
                .store(draw.entries, core::sync::atomic::Ordering::Release);
        }
        return;
    }
    // Only the standalone benchmark owns an unshared target. Queue its
    // bands before Bevy submits the final copy. Poll between submissions
    // so cancellation cannot leave the entire workload queued on Metal.
    if trial.is_some()
        && let Some(draw) = ready
        && draw.passes.is_empty()
        && camera.viewport.is_none()
    {
        let size = target.main_texture().size();
        let rows = (300_000_000 / (size.width as usize * draw.entries.max(1))).max(1) as u32;
        if rows < size.height {
            use bevy_render::render_resource::{CommandEncoderDescriptor, PollType};
            let mut waited = std::time::Duration::ZERO;
            for y in (0..size.height).step_by(rows as usize) {
                let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor {
                    label: Some("isolated trial"),
                });
                {
                    let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                        label: Some("bounded fullscreen scan"),
                        color_attachments: &[Some(target.get_unsampled_color_attachment())],
                        ..Default::default()
                    });
                    pass.set_scissor_rect(0, y, size.width, rows.min(size.height - y));
                    pass.set_pipeline(cache.get_render_pipeline(draw.id).unwrap());
                    if let Some(inputs) = &draw.inputs {
                        pass.set_bind_group(1, &**inputs, &[]);
                    }
                    for group in &draw.groups {
                        pass.set_bind_group(0, &**group, &[]);
                        pass.draw(0..3, 0..1);
                    }
                }
                let index = queue.submit([encoder.finish()]);
                let before = std::time::Instant::now();
                device
                    .wgpu_device()
                    .poll(PollType::Wait {
                        submission_index: Some(index.expect("Metal trial submission failed")),
                        timeout: None,
                    })
                    .expect("trial submission failed");
                waited += before.elapsed();
            }
            if let (Some(profile), Some(t)) = (profile, started) {
                profile.update(|s| {
                    s.encode_ns = t.elapsed().saturating_sub(waited).as_nanos() as u64;
                    s.band_wait_ns = waited.as_nanos() as u64;
                    s.passes = size.height.div_ceil(rows) as usize;
                    s.draws = s.passes * draw.groups.len();
                    s.entries = draw.entries;
                });
            }
            if let Some(stats) = receipt {
                stats
                    .0
                    .store(draw.entries, core::sync::atomic::Ordering::Release);
            }
            return;
        }
    }
    // Even an empty or pending scene must honor this camera's clear operation.
    let mut pass = context.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("fullscreen SDF UI"),
        color_attachments: &[Some(target.get_unsampled_color_attachment())],
        ..Default::default()
    });
    let Some((draw, pipeline)) =
        ready.and_then(|draw| cache.get_render_pipeline(draw.id).map(|p| (draw, p)))
    else {
        if let Some(stats) = receipt {
            stats.0.store(0, core::sync::atomic::Ordering::Release);
        }
        return;
    };
    if let Some(viewport) = &camera.viewport {
        pass.set_camera_viewport(viewport);
    }
    pass.set_render_pipeline(pipeline);

    if let Some(inputs) = &draw.inputs {
        pass.set_bind_group(1, inputs, &[]);
    }
    for group in &draw.groups {
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
    }
    if let (Some(profile), Some(t)) = (profile, started) {
        profile.update(|s| {
            s.encode_ns = t.elapsed().as_nanos() as u64;
            s.passes = 1 + draw.passes.len();
            s.draws = draw.groups.len() + draw.passes.len();
            s.entries = draw.entries;
        });
    }
    if let Some(stats) = receipt {
        stats
            .0
            .store(draw.entries, core::sync::atomic::Ordering::Release);
    }
}
