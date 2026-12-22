// Isolated consumer for normal dependency graph checks.

#[cfg(all(test, feature = "drawing"))]
mod tests {
    use bevy::{
        app::PluginGroup, sdf_ui::SdfUiPlugin, sdf_ui_render::SdfUiRenderPlugin, DefaultPlugins,
    };

    #[test]
    fn default_group_already_provides_both_plugins() {
        let group = DefaultPlugins.build();
        assert!(group.contains::<SdfUiPlugin>());
        assert!(group.contains::<SdfUiRenderPlugin>());
        assert!(DefaultPlugins.build().try_add(SdfUiPlugin).is_err());
        assert!(group.try_add(SdfUiRenderPlugin).is_err());
    }
}
