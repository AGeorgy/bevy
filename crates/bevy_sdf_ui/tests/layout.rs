//! Exercise Bevy's real propagation through ordinary layout parents.
use bevy_app::{App, HierarchyPropagatePlugin, PostUpdate, Update};
use bevy_camera::Camera;
use bevy_ecs::hierarchy::ChildOf;
use bevy_sdf_ui::{LayoutNode, SdfNode, SdfUiPlugin};
use bevy_ui::{
    update::propagate_ui_target_cameras, ComputedUiRenderTargetInfo, ComputedUiTargetCamera, Node,
    UiScale, UiTargetCamera,
};

#[test]
fn parent_retarget_reaches_leaf() {
    let mut app = App::new();
    app.init_resource::<UiScale>()
        .add_plugins((
            HierarchyPropagatePlugin::<ComputedUiTargetCamera>::new(PostUpdate),
            HierarchyPropagatePlugin::<ComputedUiRenderTargetInfo>::new(PostUpdate),
            SdfUiPlugin,
        ))
        .add_systems(Update, propagate_ui_target_cameras);
    let root = app.world_mut().spawn(Node::default()).id();
    let leaf = app.world_mut().spawn((SdfNode, ChildOf(root))).id();
    for _ in 0..2 {
        let camera = app.world_mut().spawn(Camera::default()).id();
        app.world_mut()
            .entity_mut(root)
            .insert(UiTargetCamera(camera));
        app.update();
        let world = app.world_mut();
        let mut query = world.query::<LayoutNode>();
        let layout = query
            .get(world, leaf)
            .expect("SDF node must participate in layout");
        assert_eq!(layout.camera.get(), Some(camera));
        assert_eq!(layout.parent.unwrap().parent(), root);
        assert!(world.get::<SdfNode>(root).is_none());
    }
}
