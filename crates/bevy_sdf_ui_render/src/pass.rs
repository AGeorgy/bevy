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

pub(crate) fn draw(
    view: ViewQuery<(&ViewTarget, &ExtractedCamera)>,
    draws: Res<Draws>,
    cache: Res<PipelineCache>,
    mut context: RenderContext,
) {
    let scene = draws.0.get(&view.entity());
    let (target, camera) = view.into_inner();
    let ready = scene.filter(|draw| {
        SdfViewState::from_pipeline(cache.get_render_pipeline_state(draw.id)) == SdfViewState::Ready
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
    // Even an empty or pending scene must honor this camera's clear operation.
    let mut pass = context.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("fullscreen SDF UI"),
        color_attachments: &[Some(target.get_unsampled_color_attachment())],
        ..Default::default()
    });
    let Some(draw) = ready else { return };
    let Some(pipeline) = cache.get_render_pipeline(draw.id) else {
        return;
    };
    if let Some(viewport) = &camera.viewport {
        pass.set_camera_viewport(viewport);
    }
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, &draw.group, &[]);
    if let Some(inputs) = &draw.inputs {
        pass.set_bind_group(1, inputs, &[]);
    }
    pass.draw(0..3, 0..1);
}
