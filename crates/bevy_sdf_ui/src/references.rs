//! Shared geometry retains its actual layout parent.
use crate::{CompositionError, SdfNode};
use bevy_ecs::prelude::*;

/// A single occurrence of a live shape or compound in another hierarchy.
#[derive(Component)]
#[require(SdfNode)]
#[relationship(relationship_target=Uses)]
pub(crate) struct SourceLink(pub(crate) Entity);
#[derive(Component)]
#[relationship_target(relationship=SourceLink,linked_spawn)]
pub(crate) struct Uses(Vec<Entity>);

/// Checked edits to shared operands.
pub struct SdfUse;
impl SdfUse {
    /// Replace a single occurrence, keeping its hierarchy position.
    pub fn retarget(
        w: &mut World,
        occurrence: Entity,
        source: Entity,
    ) -> Result<(), CompositionError> {
        let group = w
            .get::<ChildOf>(occurrence)
            .filter(|_| w.get::<SourceLink>(occurrence).is_some())
            .ok_or(CompositionError::Missing(occurrence))?
            .parent();
        validate(w, group, source)?;
        w.entity_mut(occurrence).insert(SourceLink(source));
        Ok(())
    }

    /// Append one occurrence without reparenting the source.
    pub fn attach(
        w: &mut World,
        group: Entity,
        source: Entity,
    ) -> Result<Entity, CompositionError> {
        validate(w, group, source)?;
        Ok(w.spawn((SourceLink(source), ChildOf(group))).id())
    }
}
impl crate::CompositionGraph {
    /// Evaluation sequence. The current base is evaluated before its cutters.
    pub fn sequence(&self, group: Entity) -> Result<Vec<Entity>, CompositionError> {
        let mut order = self.operands(group)?.to_vec();
        if self.operations[&group] == bevy_sdf::composition::Boolean::Subtract && !order.is_empty()
        {
            order.rotate_right(1);
        }
        Ok(order)
    }
}

/// One step of an ordered compound. Leaf placement always comes from the source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Read complete geometry without clipping.
    Shape(Entity),
    /// Reduce the previous two fields with this group's operation.
    Combine(Entity),
    /// Empty geometry.
    Empty,
    /// Apply a group paint override.
    Finish(Entity),
}
impl crate::CompositionGraph {
    /// Ordered geometry for one result. Only the result entity supplies final clipping.
    pub fn program(&self, root: Entity) -> Result<Vec<Step>, CompositionError> {
        let mut active = bevy_ecs::entity::EntityHashSet::default();
        let mut pending = vec![Step::Shape(root)];
        let mut steps = Vec::new();
        while let Some(step) = pending.pop() {
            match step {
                Step::Shape(id) if self.operations.contains_key(&id) => {
                    if !active.insert(id) {
                        return Err(CompositionError::Cycle(id));
                    }
                    pending.push(Step::Finish(id));
                    let order = self.sequence(id)?;
                    if order.is_empty() {
                        pending.push(Step::Empty);
                    }
                    for (i, operand) in order.into_iter().enumerate().rev() {
                        if i > 0 {
                            pending.push(Step::Combine(id));
                        }
                        pending.push(Step::Shape(operand));
                    }
                }
                Step::Finish(id) => {
                    active.remove(&id);
                    steps.push(step);
                }
                _ => steps.push(step),
            }
        }
        Ok(steps)
    }
}

fn camera(w: &World, mut node: Entity) -> Option<Entity> {
    while let Some(parent) = w.get::<ChildOf>(node) {
        node = parent.parent();
    }
    w.get::<bevy_ui::UiTargetCamera>(node)
        .map(bevy_ui::UiTargetCamera::entity)
        .or_else(|| w.get::<bevy_ui::ComputedUiTargetCamera>(node)?.get())
}
fn validate(w: &World, group: Entity, source: Entity) -> Result<(), CompositionError> {
    if w.get::<crate::SdfComposition>(group).is_none() {
        return Err(CompositionError::Missing(group));
    }
    if w.get::<crate::SdfComposition>(source).is_none()
        && w.get::<crate::SdfShape>(source).is_none()
    {
        return Err(CompositionError::Missing(source));
    }
    let mut pending = vec![source];
    let mut seen = bevy_ecs::entity::EntityHashSet::default();
    while let Some(node) = pending.pop() {
        if node == group {
            return Err(CompositionError::Cycle(group));
        }
        if !seen.insert(node) {
            continue;
        }
        if let Some(link) = w.get::<SourceLink>(node) {
            pending.push(link.0);
        }
        if let Some(children) = w.get::<Children>(node) {
            pending.extend(children.iter());
        }
    }
    if camera(w, group) != camera(w, source) {
        return Err(CompositionError::CameraMismatch);
    }
    Ok(())
}
