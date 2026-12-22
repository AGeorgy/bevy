use crate::SdfUiCamera;
use bevy_camera::Camera;
use bevy_color::Alpha;
use bevy_ecs::{entity::EntityHashMap, prelude::*};
use bevy_math::{Affine2, Vec2};
use bevy_render::{sync_world::RenderEntity, Extract};
use bevy_sdf::Shape;
use bevy_sdf_ui::{LayoutNode, SdfFill, SdfShape};
use bevy_ui::{
    widget::{ImageNode, Text},
    BackgroundColor, BackgroundGradient, BorderColor, BorderGradient, CalculatedClip,
};

#[derive(Resource, Default)]
pub(crate) struct Scenes(pub EntityHashMap<Vec<Leaf>>);

pub(crate) struct Leaf {
    pub stack: u32,
    pub inverse: Affine2,
    pub origin: Vec2,
    pub geometry: Shape,
    pub fill: SdfFill,
    pub clips: CalculatedClip,
}

pub(crate) fn extract(
    mut commands: Commands,
    cameras: Extract<Query<(RenderEntity, &Camera), With<SdfUiCamera>>>,
    nodes: Extract<
        Query<(
            LayoutNode,
            Option<(&SdfShape, &SdfFill)>,
            Option<&BackgroundColor>,
            Option<&BorderColor>,
            Option<&BackgroundGradient>,
            Option<&BorderGradient>,
            Has<ImageNode>,
            Has<Text>,
        )>,
    >,
) {
    let mut scenes = Scenes::default();
    for (layout, shape, background, border, gradient, border_gradient, image, text) in &nodes {
        let Some(camera) = layout.camera.get() else {
            continue;
        };
        let Ok((view, camera)) = cameras.get(camera) else {
            if shape.is_some() {
                bevy_log::warn_once!(
                    "Ignoring SDF visual {:?} without an SDF camera",
                    layout.entity
                );
            }
            continue;
        };
        if background.is_some_and(|c| !c.0.is_fully_transparent())
            || border.is_some_and(|c| !c.is_fully_transparent())
            || gradient.is_some_and(|g| !g.0.is_empty())
            || border_gradient.is_some_and(|g| !g.0.is_empty())
            || image
            || text
        {
            bevy_log::warn_once!(
                "Ignoring ordinary UI visual {:?} on an SDF camera",
                layout.entity
            );
        }
        let Some((shape, fill)) = shape else { continue };
        let Some(viewport) = SdfUiCamera::viewport(camera) else {
            continue;
        };
        let Some(stack) = layout.stack.get() else {
            continue;
        };
        if !layout.visibility.get() || layout.clip.is_some_and(CalculatedClip::is_fully_clipped) {
            continue;
        }
        let Some(inverse) = layout.transform.try_inverse() else {
            continue;
        };
        scenes.0.entry(view).or_default().push(Leaf {
            stack,
            origin: viewport.min.as_vec2(),
            inverse: Affine2::from_scale(Vec2::splat(layout.node.inverse_scale_factor())) * inverse,
            geometry: shape.0,
            fill: *fill,
            clips: layout.clip.cloned().unwrap_or_default(),
        });
    }
    for leaves in scenes.0.values_mut() {
        leaves.sort_by_key(|leaf| leaf.stack);
    }
    commands.insert_resource(scenes);
}
