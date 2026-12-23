use crate::SdfUiCamera;
use bevy_camera::Camera;
use bevy_color::Alpha;
use bevy_ecs::{entity::EntityHashMap, prelude::*};
use bevy_math::{Affine2, Vec2};
use bevy_render::{sync_world::RenderEntity, Extract};
use bevy_sdf::{composition::Join, Shape};
use bevy_sdf_ui::{CompositionGraph, HardPaint, SdfComposition, SdfOpacity, Step};
use bevy_sdf_ui::{LayoutNode, SdfAntialias, SdfFill, SdfShape, SdfStroke};
use bevy_ui::{
    widget::{ImageNode, Text},
    BackgroundColor, BackgroundGradient, BorderColor, BorderGradient, CalculatedClip,
};

#[derive(Resource, Default)]
pub(crate) struct Scenes(pub EntityHashMap<Vec<Leaf>>);

pub(crate) enum Item {
    Shape(Shape),
    Empty,
    Combine(Join),
    Finish,
}

pub(crate) struct Leaf {
    pub source: Entity,
    pub stack: u32,
    pub decoration: Option<bevy_sdf_ui::SdfDecoration>,
    pub copies: Option<bevy_sdf_ui::SdfCopies>,
    pub probe: Option<bevy_sdf_ui::SdfProbe>,
    pub inspection: bevy_sdf_ui::SdfInspection,
    pub size: Vec2,
    pub mask: Option<bevy_sdf_ui::SdfMask>,
    pub edits: Option<bevy_sdf_ui::SdfModifiers>,
    pub gradients: Option<bevy_sdf_ui::SdfGradients>,
    pub occlusion: Option<bevy_sdf_ui::SdfOcclusion>,
    pub mode: bevy_sdf_ui::LightMode,
    pub lighting: Option<bevy_sdf_ui::SdfLighting>,
    pub effects: Option<bevy_sdf_ui::SdfEffects>,
    pub layers: Vec<(Entity, f32)>,
    pub inverse: Affine2,
    pub origin: Vec2,
    pub geometry: Item,
    pub operand: bool,
    pub hard_paint: bool,
    pub approximate: bool,
    pub opacity: f32,
    pub fill: Option<SdfFill>,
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
    experiment: Option<ResMut<crate::variants::Experiment>>,
    profile: Option<Res<crate::diagnostics::FrameProfile>>,
    mut commands: Commands,
    mut previous_conflicts: Local<EntityHashMap<Misplaced>>,
    cameras: Extract<Query<(RenderEntity, &Camera), With<SdfUiCamera>>>,
    visuals: Extract<Res<StockUiVisuals>>,
    nodes: Extract<Query<(LayoutNode, EntityRef)>>,
) {
    let started = profile.as_ref().map(|_| std::time::Instant::now());
    let mut scenes = Scenes::default();
    let mut conflicts = EntityHashMap::default();
    let mut first_occurrence = |entity, kind| {
        conflicts.insert(entity, kind);
        previous_conflicts.get(&entity) != Some(&kind)
    };
    let graph = CompositionGraph::from_nodes(nodes.iter().map(|(_, node)| node));
    for (layout, node) in &nodes {
        let shape = node.get::<SdfShape>().zip(node.get::<SdfFill>());
        let Some(camera) = layout.camera.get() else {
            continue;
        };
        let Ok((view, camera)) = cameras.get(camera) else {
            if (shape.is_some() || node.contains::<SdfComposition>())
                && first_occurrence(layout.entity, Misplaced::Sdf)
            {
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
        if !graph.draws(layout.entity) || (shape.is_none() && !node.contains::<SdfComposition>()) {
            continue;
        }
        let Some(viewport) = SdfUiCamera::viewport(camera) else {
            continue;
        };
        let Some(stack) = layout.stack.get() else {
            continue;
        };
        if !layout.visibility.get() || layout.clip.is_some_and(CalculatedClip::is_fully_clipped) {
            continue;
        }
        let steps = match graph.program(layout.entity) {
            Ok(steps) => steps,
            Err(error) => {
                bevy_log::warn_once!("Invalid SDF group: {error:?}");
                continue;
            }
        };
        let items = scenes.0.entry(view).or_default();
        let checkpoint = items.len();
        for step in steps {
            let id = match step {
                Step::Shape(id) | Step::Combine(id) | Step::Finish(id) => id,
                Step::Empty => layout.entity,
            };
            let Ok((source, entity)) = nodes.get(id) else {
                items.truncate(checkpoint);
                bevy_log::warn_once!("SDF operand {id:?} has no resolved layout");
                break;
            };
            if source.camera.get() != layout.camera.get() {
                items.truncate(checkpoint);
                bevy_log::warn_once!("SDF operand {id:?} belongs to another camera");
                break;
            }
            let operand = id != layout.entity || matches!(step, Step::Empty | Step::Combine(_));
            let inverse = source.transform.try_inverse();
            let geometry = match step {
                Step::Shape(_) => {
                    let Some(shape) = entity.get::<SdfShape>() else {
                        items.truncate(checkpoint);
                        break;
                    };
                    if !source.visibility.get()
                        || inverse.is_none()
                        || (operand && shape.0.is_open())
                    {
                        if !operand {
                            break;
                        }
                        Item::Empty
                    } else {
                        Item::Shape(shape.0.clone())
                    }
                }
                Step::Combine(_) => Item::Combine(entity.get::<SdfComposition>().unwrap().0),
                Step::Finish(_) => Item::Finish,
                Step::Empty => Item::Empty,
            };
            let edits = if matches!(geometry, Item::Shape(_)) {
                entity.get::<bevy_sdf_ui::SdfModifiers>().cloned()
            } else {
                None
            };
            let open = matches!(&geometry,Item::Shape(s) if s.is_open());
            let mut layers = Vec::new();
            if !operand {
                let mut ancestor = layout.parent;
                while let Some(parent) = ancestor {
                    let Ok((outer, n)) = nodes.get(parent.parent()) else {
                        break;
                    };
                    if !n.contains::<SdfComposition>()
                        && !n.contains::<SdfShape>()
                        && let Some(alpha) = n.get::<SdfOpacity>()
                    {
                        layers.push((outer.entity, alpha.0.get()));
                    }
                    ancestor = outer.parent;
                }
                layers.reverse();
            }
            let appearance = !matches!(geometry, Item::Combine(_) | Item::Empty);
            items.push(Leaf {
                source: id,
                decoration: entity.get::<bevy_sdf_ui::SdfDecoration>().copied(),
                copies: if matches!(geometry, Item::Shape(_)) {
                    entity.get::<bevy_sdf_ui::SdfCopies>().cloned()
                } else {
                    None
                },
                probe: entity.get::<bevy_sdf_ui::SdfProbe>().copied(),
                inspection: if operand {
                    Default::default()
                } else {
                    entity
                        .get::<bevy_sdf_ui::SdfInspection>()
                        .copied()
                        .unwrap_or_default()
                },
                edits,
                mask: if appearance {
                    entity.get::<bevy_sdf_ui::SdfMask>().cloned()
                } else {
                    None
                },
                size: source.node.size() * source.node.inverse_scale_factor(),
                gradients: if appearance {
                    entity.get::<bevy_sdf_ui::SdfGradients>().cloned()
                } else {
                    None
                },
                occlusion: if !operand {
                    entity.get::<bevy_sdf_ui::SdfOcclusion>().cloned()
                } else {
                    None
                },
                mode: entity
                    .get::<bevy_sdf_ui::LightMode>()
                    .copied()
                    .unwrap_or_default(),
                lighting: if !operand {
                    entity.get::<bevy_sdf_ui::SdfLighting>().cloned()
                } else {
                    None
                },
                effects: if !operand {
                    entity.get::<bevy_sdf_ui::SdfEffects>().copied()
                } else {
                    None
                },
                layers,
                stack,
                origin: viewport.min.as_vec2(),
                inverse: Affine2::from_scale(Vec2::splat(source.node.inverse_scale_factor()))
                    * inverse.unwrap_or(Affine2::IDENTITY),
                geometry,
                operand,
                fill: entity.get::<SdfFill>().copied(),
                hard_paint: entity.contains::<HardPaint>(),
                approximate: entity.contains::<bevy_sdf_ui::ApproximateInterior>(),
                opacity: entity.get::<SdfOpacity>().map_or(1., |o| o.0.get()),
                stroke: if operand {
                    None
                } else {
                    entity.get::<SdfStroke>().copied().or_else(|| {
                        open.then_some(SdfStroke {
                            paint: SdfFill::default(),
                            ..Default::default()
                        })
                    })
                },
                aa: entity.get::<SdfAntialias>().copied().unwrap_or_default(),
                clips: if operand {
                    CalculatedClip::default()
                } else {
                    layout.clip.cloned().unwrap_or_default()
                },
            });
        }
        check_patterns(items, checkpoint);
    }
    for leaves in scenes.0.values_mut() {
        leaves.sort_by_key(|leaf| leaf.stack);
    }
    if let Some(mut selection) = experiment {
        selection.begin();
        if let Ok((entity, camera)) = cameras.single()
            && let Some(viewport) = SdfUiCamera::viewport(camera)
            && let Some(leaves) = scenes.0.get_mut(&entity)
        {
            selection.filter(leaves, viewport.size().as_vec2());
        }
    }
    *previous_conflicts = conflicts;
    if let (Some(profile), Some(t)) = (profile, started) {
        profile.update(|s| {
            s.extract_ns = t.elapsed().as_nanos() as u64;
            s.candidates = scenes
                .0
                .values()
                .flatten()
                .filter(|l| matches!(l.geometry, Item::Shape(_)))
                .count();
        });
    }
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

// Reject only the affected top-level result, including a compound if
// one of its operands has no provable search region.
pub(crate) fn check_patterns(items: &mut Vec<Leaf>, checkpoint: usize) {
    for leaf in &items[checkpoint..] {
        if let (Item::Shape(shape), Some(copies)) = (&leaf.geometry, &leaf.copies)
            && copies.0.count().is_none()
            && crate::variants::patterns::descriptor(shape, &copies.0).is_none()
        {
            bevy_log::warn_once!("SDF operand {:?} in result {:?} requires finite Euclidean support and a representable search window for unlimited repetition",leaf.source,items.last().map(|l|l.source));
            items.truncate(checkpoint);
            break;
        }
    }
}
