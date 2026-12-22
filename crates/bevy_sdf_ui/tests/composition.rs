//! Hierarchy and live-use behavior.
use bevy_ecs::prelude::*;
use bevy_sdf::{
    composition::{Boolean, Join},
    Shape,
};
use bevy_sdf_ui::*;
use bevy_ui::Node;
fn group(w: &mut World, operation: Boolean) -> Entity {
    w.spawn(SdfComposition(Join {
        operation,
        ..Default::default()
    }))
    .id()
}
fn disk(w: &mut World, r: f32) -> Entity {
    w.spawn(SdfShape(Shape::circle(r).unwrap())).id()
}

#[test]
fn plain_layers_nested_and_empty_operands() {
    let mut w = World::new();
    let layer = w.spawn(Node::default()).id();
    let a = disk(&mut w, 5.);
    let b = disk(&mut w, 0.);
    w.entity_mut(layer).add_children(&[a, b]);
    let graph = CompositionGraph::read(&w);
    assert!(graph.draws(a) && graph.draws(b));
    let union = group(&mut w, Boolean::Union);
    w.entity_mut(union).add_children(&[b, a]);
    let parent = group(&mut w, Boolean::Subtract);
    let wrapper = w.spawn(Node::default()).id();
    let empty = w.spawn(Node::default()).id();
    w.entity_mut(wrapper).add_child(union);
    w.entity_mut(parent).add_children(&[empty, wrapper]);
    let graph = CompositionGraph::read(&w);
    assert_eq!(graph.operands(union).unwrap(), [b, a]);
    assert_eq!(graph.operands(parent).unwrap(), [union]);
    assert!(graph.draws(parent) && !graph.draws(union) && !graph.draws(a));
}

#[test]
fn wrapper_with_two_shapes_needs_an_operation() {
    let mut w = World::new();
    let parent = group(&mut w, Boolean::Union);
    let wrapper = w.spawn((Node::default(), ChildOf(parent))).id();
    let a = disk(&mut w, 1.);
    let b = disk(&mut w, 2.);
    w.entity_mut(wrapper).add_children(&[a, b]);
    assert_eq!(
        CompositionGraph::read(&w).operands(parent),
        Err(CompositionError::Ambiguous(wrapper))
    );
}

#[test]
fn shared_source() {
    let mut w = World::new();
    let source = disk(&mut w, 3.);
    let groups = [
        group(&mut w, Boolean::Subtract),
        group(&mut w, Boolean::Union),
    ];
    for g in groups {
        SdfUse::attach(&mut w, g, source).unwrap();
    }
    w.get_mut::<SdfShape>(source).unwrap().0 = Shape::circle(9.).unwrap();
    let graph = CompositionGraph::read(&w);
    for g in groups {
        assert_eq!(graph.operands(g).unwrap(), [source]);
        assert_eq!(
            w.get::<SdfShape>(graph.operands(g).unwrap()[0])
                .unwrap()
                .0
                .distance([0.; 2]),
            Some(-9.)
        );
    }
    assert!(w.get::<ChildOf>(source).is_none());
    assert!(!graph.draws(source));
}

#[test]
fn operand_order() {
    let mut w = World::new();
    let ring = w
        .spawn(SdfShape(
            Shape::ring(10., 3., 0., core::f32::consts::TAU).unwrap(),
        ))
        .id();
    let a = group(&mut w, Boolean::Subtract);
    let b = group(&mut w, Boolean::Subtract);
    let c = group(&mut w, Boolean::Xor);
    let rect = disk(&mut w, 15.);
    let star = disk(&mut w, 2.);
    SdfUse::attach(&mut w, a, ring).unwrap();
    w.entity_mut(a).add_child(rect);
    w.entity_mut(b).add_child(star);
    SdfUse::attach(&mut w, b, ring).unwrap();
    for _ in 0..2 {
        SdfUse::attach(&mut w, c, ring).unwrap();
    }
    let graph = CompositionGraph::read(&w);
    assert_eq!(graph.sequence(a).unwrap(), [rect, ring]);
    assert_eq!(graph.sequence(b).unwrap(), [ring, star]);
    assert_eq!(graph.sequence(c).unwrap(), [ring, ring]);
    w.get_mut::<Children>(a).unwrap().swap(0, 1);
    let graph = CompositionGraph::read(&w);
    assert_eq!(graph.sequence(a).unwrap(), [ring, rect]);
    assert_eq!(graph.sequence(b).unwrap(), [ring, star]);
}

#[test]
fn base_promotion() {
    let mut w = World::new();
    let g = group(&mut w, Boolean::Subtract);
    let [a, b, c] = [2., 3., 5.].map(|r| disk(&mut w, r));
    let spacer = w.spawn(Node::default()).id();
    w.entity_mut(g).add_children(&[a, b, c, spacer]);
    let order = |w: &World| CompositionGraph::read(w).sequence(g).unwrap();
    assert_eq!(order(&w), [c, a, b]);
    w.entity_mut(b).despawn();
    assert_eq!(order(&w), [c, a]);
    w.get_mut::<Children>(g).unwrap().swap(1, 2);
    assert_eq!(order(&w), [c, a]);
    w.entity_mut(c).despawn();
    assert_eq!(order(&w), [a]);
    w.entity_mut(a).despawn();
    assert!(order(&w).is_empty());
}
#[test]
fn source_removal() {
    let mut w = World::new();
    let source = disk(&mut w, 2.);
    let a = group(&mut w, Boolean::Union);
    let b = group(&mut w, Boolean::Subtract);
    let first = SdfUse::attach(&mut w, a, source).unwrap();
    let other = SdfUse::attach(&mut w, b, source).unwrap();
    w.entity_mut(first).despawn();
    assert_eq!(CompositionGraph::read(&w).operands(b).unwrap(), [source]);
    w.entity_mut(source).despawn();
    assert!(CompositionGraph::read(&w).operands(b).unwrap().is_empty());
    assert!(w.get_entity(other).is_err());
}

#[test]
fn reparent() {
    use bevy_ui::{CalculatedClip, UiGlobalTransform};
    let mut w = World::new();
    let g = group(&mut w, Boolean::Subtract);
    let joined = group(&mut w, Boolean::Union);
    let source_panel = w.spawn(Node::default()).id();
    let ring = w
        .spawn((
            SdfShape(Shape::ring(10., 2., 0., core::f32::consts::TAU).unwrap()),
            ChildOf(source_panel),
            CalculatedClip::FullyClipped,
            UiGlobalTransform::from_xy(30., 20.),
        ))
        .id();
    let a = disk(&mut w, 8.);
    let b = disk(&mut w, 8.);
    w.entity_mut(joined).add_children(&[a, b]);
    SdfUse::attach(&mut w, g, ring).unwrap();
    w.entity_mut(g)
        .add_child(joined)
        .insert(CalculatedClip::default());
    let expected = [
        Step::Shape(a),
        Step::Shape(b),
        Step::Combine(joined),
        Step::Finish(joined),
        Step::Shape(ring),
        Step::Combine(g),
        Step::Finish(g),
    ];
    assert_eq!(CompositionGraph::read(&w).program(g).unwrap(), expected);
    let new_parent = w.spawn(Node::default()).id();
    w.entity_mut(ring)
        .insert((ChildOf(new_parent), UiGlobalTransform::from_xy(35., 20.)));
    assert_eq!(CompositionGraph::read(&w).program(g).unwrap(), expected);
    assert_eq!(w.get::<ChildOf>(ring).unwrap().parent(), new_parent);
    assert!(!w.get::<CalculatedClip>(g).unwrap().is_fully_clipped());
}

#[test]
fn camera_scope() {
    use bevy_ui::UiTargetCamera;
    let mut w = World::new();
    let left = w.spawn_empty().id();
    let right = w.spawn_empty().id();
    let g = group(&mut w, Boolean::Union);
    let a = disk(&mut w, 1.);
    let b = disk(&mut w, 2.);
    for entity in [g, a] {
        w.entity_mut(entity).insert(UiTargetCamera(left));
    }
    w.entity_mut(b).insert(UiTargetCamera(right));
    let link = SdfUse::attach(&mut w, g, a).unwrap();
    assert_eq!(
        SdfUse::retarget(&mut w, link, b),
        Err(CompositionError::CameraMismatch)
    );
    assert_eq!(CompositionGraph::read(&w).operands(g).unwrap(), [a]);
    assert_eq!(
        SdfUse::attach(&mut w, g, b),
        Err(CompositionError::CameraMismatch)
    );
    w.entity_mut(b).insert(UiTargetCamera(left));
    SdfUse::retarget(&mut w, link, b).unwrap();
    assert_eq!(CompositionGraph::read(&w).operands(g).unwrap(), [b]);
}

#[test]
fn cycle_guard() {
    let mut w = World::new();
    let a = group(&mut w, Boolean::Union);
    let b = group(&mut w, Boolean::Subtract);
    let c = group(&mut w, Boolean::Xor);
    let d = disk(&mut w, 5.);
    assert!(matches!(
        SdfUse::attach(&mut w, a, a),
        Err(CompositionError::Cycle(_))
    ));
    w.entity_mut(a).add_child(b);
    SdfUse::attach(&mut w, b, c).unwrap();
    let link = SdfUse::attach(&mut w, c, d).unwrap();
    let previous = CompositionGraph::read(&w).program(a).unwrap();
    assert!(matches!(
        SdfUse::retarget(&mut w, link, a),
        Err(CompositionError::Cycle(_))
    ));
    assert!(matches!(
        SdfUse::attach(&mut w, c, a),
        Err(CompositionError::Cycle(_))
    ));
    assert_eq!(CompositionGraph::read(&w).program(a).unwrap(), previous);
}
