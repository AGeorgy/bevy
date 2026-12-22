use crate::SdfUiCamera;
use bevy_camera::Camera;
use bevy_color::Alpha;
use bevy_ecs::{entity::EntityHashMap, prelude::*};
use bevy_math::{Affine2, Vec2};
use bevy_render::{sync_world::RenderEntity, Extract};
use bevy_sdf::Shape;
use bevy_sdf_ui::{LayoutNode, SdfAntialias, SdfFill, SdfShape, SdfStroke};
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
    pub stroke: Option<SdfStroke>,
    pub aa: SdfAntialias,
    pub clips: CalculatedClip,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Misplaced {
    Sdf,
    Ordinary,
}

pub(crate) fn extract(
    mut commands: Commands,
    mut previous_conflicts: Local<EntityHashMap<Misplaced>>,
    cameras: Extract<Query<(RenderEntity, &Camera), With<SdfUiCamera>>>,
    visuals: Extract<Res<StockUiVisuals>>,
    nodes: Extract<Query<(LayoutNode, EntityRef)>>,
) {
    let mut scenes = Scenes::default();
    let mut conflicts = EntityHashMap::default();
    let mut first_occurrence = |entity, kind| {
        conflicts.insert(entity, kind);
        previous_conflicts.get(&entity) != Some(&kind)
    };
    for (layout, node) in &nodes {
        let shape = node.get::<SdfShape>().zip(node.get::<SdfFill>());
        let Some(camera) = layout.camera.get() else {
            continue;
        };
        let Ok((view, camera)) = cameras.get(camera) else {
            if shape.is_some() && first_occurrence(layout.entity, Misplaced::Sdf) {
                bevy_log::warn!(
                    "Ignoring SDF visual {:?} without an SDF camera",
                    layout.entity
                );
            }
            continue;
        };
        if visuals.contains(node) && first_occurrence(layout.entity, Misplaced::Ordinary) {
            bevy_log::warn!(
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
            geometry: shape.0.clone(),
            fill: *fill,
            stroke: node.get::<SdfStroke>().copied().or_else(|| {
                shape.0.is_open().then_some(SdfStroke {
                    paint: SdfFill::default(),
                    ..Default::default()
                })
            }),
            aa: node.get::<SdfAntialias>().copied().unwrap_or_default(),
            clips: layout.clip.cloned().unwrap_or_default(),
        });
    }
    for leaves in scenes.0.values_mut() {
        leaves.sort_by_key(|leaf| leaf.stack);
    }
    *previous_conflicts = conflicts;
    commands.insert_resource(scenes);
}

/// Extra stock visual component types to diagnose on an SDF camera.
/// Register each extension's request component, e.g. `MaterialNode<MyMaterial>`,
/// on this main-world resource when installing its plugin.
#[derive(Resource, Default)]
pub struct StockUiVisuals(Vec<core::any::TypeId>);

impl StockUiVisuals {
    /// Include a request even while its asset is pending.
    pub fn register<T: Component>(&mut self) {
        let id = core::any::TypeId::of::<T>();
        if !self.0.contains(&id) {
            self.0.push(id);
        }
    }

    /// Does this node request ordinary UI drawing?
    pub fn contains(&self, node: EntityRef) -> bool {
        node.contains::<ImageNode>()
            || node.contains::<Text>()
            || node
                .get::<BackgroundColor>()
                .is_some_and(|c| !c.0.is_fully_transparent())
            || node
                .get::<BorderColor>()
                .is_some_and(|c| !c.is_fully_transparent())
            || node
                .get::<BackgroundGradient>()
                .is_some_and(|g| !g.0.is_empty())
            || node
                .get::<BorderGradient>()
                .is_some_and(|g| !g.0.is_empty())
            || node
                .get::<bevy_ui::Outline>()
                .is_some_and(|o| !o.color.is_fully_transparent())
            || node.get::<bevy_ui::BoxShadow>().is_some_and(|s| {
                s.0.iter()
                    .any(|shadow| !shadow.color.is_fully_transparent())
            })
            || self.0.iter().any(|id| node.contains_type_id(*id))
    }
}
