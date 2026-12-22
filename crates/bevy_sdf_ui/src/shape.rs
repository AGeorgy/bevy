use crate::{SdfFill, SdfNode};
use bevy_ecs::prelude::*;
use bevy_sdf::Shape;

/// Local geometry. The node's entity supplies identity and its layout supplies placement.
#[derive(Component, Clone, Debug, PartialEq)]
#[require(SdfNode, SdfFill)]
pub struct SdfShape(pub Shape);

/// Geometry transformations, in the order they apply to the shape.
#[derive(Component, Default, Debug, Clone, PartialEq)]
pub struct SdfModifiers(pub Vec<bevy_sdf::modifiers::Modifier>);
