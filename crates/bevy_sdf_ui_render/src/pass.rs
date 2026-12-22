use crate::{prepare::Draws, SdfViewState};
use bevy_ecs::prelude::*;
use bevy_render::{
    camera::ExtractedCamera,
    render_resource::{PipelineCache, RenderPassDescriptor},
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
    // Even an empty or pending scene must honor this camera's clear operation.
    let mut pass = context.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("fullscreen SDF UI"),
        color_attachments: &[Some(target.get_unsampled_color_attachment())],
        ..Default::default()
    });
    let Some((id, group)) = scene else { return };
    if SdfViewState::from_pipeline(cache.get_render_pipeline_state(*id)) != SdfViewState::Ready {
        return;
    }
    let Some(pipeline) = cache.get_render_pipeline(*id) else {
        return;
    };
    if let Some(viewport) = &camera.viewport {
        pass.set_camera_viewport(viewport);
    }
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, group, &[]);
    pass.draw(0..3, 0..1);
}
