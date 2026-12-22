//! UI authoring for signed distance shapes.

use bevy_app::{App, Plugin};

/// Layout and authoring for signed distance UI.
#[derive(Default)]
pub struct SdfUiPlugin;

impl Plugin for SdfUiPlugin {
    fn build(&self, app: &mut App) {
        app.register_required_components::<SdfNode, bevy_ui::Node>();
    }
}

mod validation;
pub use validation::replace_ring_sizes;

mod layout;
pub use layout::{LayoutNode, SdfNode};

mod paint;
mod shape;
pub use paint::{SdfAntialias, SdfFill, SdfStroke, StrokeAlignment, StrokeWidth};
pub use shape::{SdfCopies, SdfInspection, SdfModifiers, SdfProbe, SdfShape};

mod container;
pub use container::*;
mod references;
pub use references::{SdfUse, Step};

mod lights;
pub use lights::*;

mod gradients;
pub use gradients::*;

mod effects;
pub use effects::*;

mod influence;
pub use influence::Influence;
