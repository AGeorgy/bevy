//! Observe pipeline readiness independently of the pixels under test.
use bevy::{
    prelude::*,
    render::{
        render_resource::{CachedPipelineState, PipelineCache, PipelineDescriptor},
        Render, RenderApp, RenderSystems,
    },
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

#[derive(Resource, Default, Clone)]
pub struct Ready(Arc<AtomicBool>);
impl Ready {
    pub fn get(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}
pub fn install(app: &mut App) {
    let signal = Ready::default();
    app.insert_resource(signal.clone());
    app.sub_app_mut(RenderApp)
        .insert_resource(signal)
        .add_systems(Render, observe.after(RenderSystems::Render));
}
fn observe(cache: Res<PipelineCache>, ready: Res<Ready>) {
    let mut found = false;
    for pipeline in cache.pipelines() {
        if let PipelineDescriptor::RenderPipelineDescriptor(desc) = &pipeline.descriptor
            && desc.label.as_deref() == Some("fullscreen SDF UI")
        {
            if !matches!(pipeline.state, CachedPipelineState::Ok(_)) {
                ready.0.store(false, Ordering::Release);
                return;
            }
            found = true;
        }
    }
    ready.0.store(found, Ordering::Release);
}
