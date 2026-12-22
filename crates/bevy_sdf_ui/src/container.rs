//! Hierarchy-driven Boolean grouping.
use crate::{SdfNode, SdfShape};
use bevy_ecs::{
    entity::{EntityHashMap, EntityHashSet},
    prelude::*,
};
use bevy_sdf::composition::Join;

/// A node that produces one geometry result from its children.
#[derive(Component, Clone, Copy, Debug, Default)]
#[require(SdfNode)]
pub struct SdfComposition(pub Join);

/// Invalid authored relationships.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompositionError {
    /// A layout wrapper has multiple geometric children.
    Ambiguous(Entity),
    /// An operand depends on itself.
    Cycle(Entity),
    /// No shape or group exists at the requested identity.
    Missing(Entity),
    /// The two views differ.
    CameraMismatch,
}
/// Ordered operands for each group in a snapshot of the scene.
#[derive(Default)]
pub struct CompositionGraph {
    pub(crate) operations: EntityHashMap<bevy_sdf::composition::Boolean>,
    groups: EntityHashMap<Result<Vec<Entity>, CompositionError>>,
    consumed: EntityHashSet,
}
impl CompositionGraph {
    /// Read the current hierarchy.
    pub fn read(world: &World) -> Self {
        Self::from_nodes(world.iter_entities())
    }

    /// Snapshot authored edges independently of rendering stack indices.
    pub fn from_nodes<'a>(nodes: impl IntoIterator<Item = EntityRef<'a>>) -> Self {
        let nodes: EntityHashMap<_> = nodes.into_iter().map(|n| (n.id(), n)).collect();
        let mut graph = Self::default();
        for (&id, node) in &nodes {
            let Some(group) = node.get::<SdfComposition>() else {
                continue;
            };
            graph.operations.insert(id, group.0.operation);
            let mut children = Vec::new();
            let mut error = None;
            for child in node.get::<Children>().into_iter().flatten() {
                let before = children.len();
                let mut pending = vec![*child];
                while let Some(entity) = pending.pop() {
                    let Some(n) = nodes.get(&entity) else {
                        continue;
                    };
                    if let Some(link) = n.get::<crate::references::SourceLink>() {
                        children.push(link.0);
                        graph.consumed.insert(link.0);
                    } else if n.contains::<SdfShape>() || n.contains::<SdfComposition>() {
                        children.push(entity);
                        graph.consumed.insert(entity);
                    } else if let Some(descendants) = n.get::<Children>() {
                        pending.extend(descendants.iter().rev());
                    }
                }
                if children.len() - before > 1 {
                    error = Some(CompositionError::Ambiguous(*child));
                }
            }
            graph.groups.insert(id, error.map_or(Ok(children), Err));
        }
        graph
            .consumed
            .retain(|id| !nodes.get(id).is_some_and(EntityRef::contains::<DrawSource>));
        graph
    }
    /// Operand identities in hierarchy order.
    pub fn operands(&self, group: Entity) -> Result<&[Entity], CompositionError> {
        self.groups
            .get(&group)
            .ok_or(CompositionError::Missing(group))?
            .as_deref()
            .map_err(|e| *e)
    }
    /// Whether this entity paints independently.
    pub fn draws(&self, entity: Entity) -> bool {
        !self.consumed.contains(&entity)
    }
}

/// Also paint a consumed shape independently at its ordinary stack position.
#[derive(Component, Default)]
pub struct DrawSource;

/// Keep hard nearest-paint ownership even when geometry is smoothed.
#[derive(Component, Default)]
pub struct HardPaint;

/// Fade the finished composition, including its stroke, once.
#[derive(Component, Clone, Copy)]
pub struct SdfOpacity(pub bevy_sdf::Fraction);

/// Opt into approximate interior distances for local-width hard group strokes.
/// Fixed-width strokes always use the exposed contour.
#[derive(Component, Default)]
pub struct ApproximateInterior;

/// Replace the geometry rule at this composition. Fill ownership stays with
/// the parent operation. Decorative joins are intended for hard operations.
#[derive(Component, Clone, Copy, Debug)]
#[require(SdfComposition)]
pub struct SdfDecoration(pub bevy_sdf::composition::Decoration);
