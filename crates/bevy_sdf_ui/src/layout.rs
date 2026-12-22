use bevy_camera::visibility::InheritedVisibility;
use bevy_ecs::{prelude::*, query::QueryData};
use bevy_ui::{
    CalculatedClip, ComputedNode, ComputedStackIndex, ComputedUiTargetCamera, UiGlobalTransform,
};

/// Marks a node that contributes signed distance content.
#[derive(Component, Default)]
pub struct SdfNode;

/// Reads resolved layout in the main world after UI propagation.
#[derive(QueryData)]
pub struct LayoutNode {
    /// Main world identity.
    pub entity: Entity,
    /// Actual layout parent.
    pub parent: Option<&'static ChildOf>,
    /// Children in authored order.
    pub children: Option<&'static Children>,
    /// Resolved camera for this node.
    pub camera: &'static ComputedUiTargetCamera,
    /// Physical size and pixel scale.
    pub node: &'static ComputedNode,
    /// Transform from node center to viewport coordinates.
    pub transform: &'static UiGlobalTransform,
    /// Inherited visibility.
    pub visibility: &'static InheritedVisibility,
    /// Ancestor clipping after overflow and overrides.
    pub clip: Option<&'static CalculatedClip>,
    /// Order for independently painted nodes.
    pub stack: &'static ComputedStackIndex,
}
