use crate::{SdfFill, SdfNode};
use bevy_ecs::prelude::*;
use bevy_sdf::Shape;

/// Local geometry. The node's entity supplies identity and its layout supplies placement.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(SdfNode, SdfFill)]
pub struct SdfShape(pub Shape);
