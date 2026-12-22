use bevy_camera::{Camera, OrthographicProjection, Projection};
use bevy_ecs::{component::Component, schedule::ScheduleLabel};
use bevy_math::URect;
use bevy_render::render_resource::CachedPipelineState;

/// A dedicated camera for fullscreen signed distance UI.
#[derive(Component, Default)]
#[require(Camera, Projection::Orthographic(OrthographicProjection::default_2d()))]
pub struct SdfUiCamera;

/// View schedule for the SDF renderer.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SdfUiSchedule;

impl SdfUiCamera {
    /// Physical viewport for a drawable camera.
    pub fn viewport(camera: &Camera) -> Option<URect> {
        if !camera.is_active {
            return None;
        }
        let target = camera.physical_target_size()?;
        let rect = camera.physical_viewport_rect()?;
        (!rect.is_empty() && rect.max.cmple(target).all()).then_some(rect)
    }
}

/// Whether the current view can draw its current scene.
#[derive(Debug, PartialEq, Eq)]
pub enum SdfViewState {
    /// Pipeline creation is incomplete.
    Pending,
    /// This pipeline cannot run.
    Unsupported,
    /// The current pipeline is usable.
    Ready,
}
impl SdfViewState {
    /// Classifies a pipeline without blocking the render thread.
    pub fn from_pipeline(state: &CachedPipelineState) -> Self {
        match state {
            CachedPipelineState::Queued | CachedPipelineState::Creating(_) => Self::Pending,
            CachedPipelineState::Err(_) => Self::Unsupported,
            CachedPipelineState::Ok(_) => Self::Ready,
        }
    }
}
