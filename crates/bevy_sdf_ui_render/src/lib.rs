//! Fullscreen rendering for signed distance UI.

use bevy_app::{App, Plugin, PostUpdate};
use bevy_ecs::schedule::IntoScheduleConfigs;

/// Fullscreen rendering for signed distance UI.
#[derive(Default)]
pub struct SdfUiRenderPlugin;

impl Plugin for SdfUiRenderPlugin {
    fn build(&self, app: &mut App) {
        use bevy_render::{camera::CameraRenderGraph, RenderApp};
        app.init_resource::<StockUiVisuals>();
        app.register_required_components_with::<SdfUiCamera, CameraRenderGraph>(|| {
            CameraRenderGraph::new(SdfUiSchedule)
        });
        if app.get_sub_app(RenderApp).is_none() {
            return;
        }
        app.add_systems(
            PostUpdate,
            camera::refresh_target.before(bevy_camera::CameraUpdateSystems),
        );
        bevy_asset::embedded_asset!(app, "shaders/shape.wesl");
        bevy_asset::embedded_asset!(app, "shaders/variants/persistent.wesl");
        bevy_asset::embedded_asset!(app, "shaders/variants/pan_zoom.wesl");
        bevy_shader::load_shader_library!(app, "shaders/paint.wesl");
        bevy_shader::load_shader_library!(app, "shaders/variants/bounds.wesl");
        bevy_shader::load_shader_library!(app, "shaders/variants/grid.wesl");
        bevy_shader::load_shader_library!(app, "shaders/variants/patterns.wesl");
        bevy_shader::load_shader_library!(app, "shaders/variants/lod.wesl");
        bevy_shader::load_shader_library!(app, "shaders/variants/lists.wesl");
        bevy_shader::load_shader_library!(app, "shaders/variants/tiled.wesl");
        bevy_shader::load_shader_library!(app, "shaders/variants/empty.wesl");
        bevy_shader::load_shader_library!(app, "shaders/gradients.wesl");
        bevy_shader::load_shader_library!(app, "shaders/lights.wesl");
        bevy_shader::load_shader_library!(app, "shaders/effects.wesl");
        bevy_shader::load_shader_library!(app, "shaders/modifiers.wesl");
        bevy_shader::load_shader_library!(app, "shaders/fields.wesl");
        bevy_shader::load_shader_library!(app, "shaders/boxes.wesl");
        bevy_shader::load_shader_library!(app, "shaders/radial.wesl");
        bevy_shader::load_shader_library!(app, "shaders/curves.wesl");
        bevy_shader::load_shader_library!(app, "shaders/boundary.wesl");
        bevy_shader::load_shader_library!(app, "shaders/composition.wesl");
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            use bevy_render::{
                render_resource::SpecializedRenderPipelines, ExtractSchedule, Render,
                RenderStartup, RenderSystems,
            };
            render
                .init_resource::<prepare::Draws>()
                .init_resource::<SpecializedRenderPipelines<prepare::Pipeline>>()
                .add_systems(ExtractSchedule, extract::extract)
                .add_systems(RenderStartup, prepare::init)
                .add_systems(
                    Render,
                    prepare::prepare.in_set(RenderSystems::PrepareBindGroups),
                )
                .add_systems(
                    SdfUiSchedule,
                    (pass::draw, bevy_core_pipeline::upscaling::upscaling).chain(),
                );
        }
    }
}

mod camera;
use bevy_math::Vec2;
use bevy_ui::{CalculatedClip, UiGlobalTransform};
pub use camera::SdfViewState;
pub use camera::{SdfUiCamera, SdfUiSchedule};
/// Maps a physical target position to visible local coordinates.
pub fn local_sample(
    point: Vec2,
    origin: Vec2,
    transform: &UiGlobalTransform,
    inverse_scale: f32,
    clip: Option<&CalculatedClip>,
) -> Option<Vec2> {
    let viewport = point - origin;
    if clip.is_some_and(|clip| !clip.contains_point(viewport)) {
        return None;
    }
    Some(transform.try_inverse()?.transform_point2(viewport) * inverse_scale)
}

mod appearance;
mod extract;
mod pass;
pub use pass::SdfSubmission;
mod prepare;
pub use extract::StockUiVisuals;
pub mod capture;
pub mod diagnostics;
mod variants;
