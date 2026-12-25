use bevy::app::PluginGroup;

pub mod app;

pub struct StatePlugins;
impl PluginGroup for StatePlugins {
    fn build(self) -> bevy::app::PluginGroupBuilder {
        bevy::app::PluginGroupBuilder::start::<Self>().add(app::AppStatePlugin)
    }
}
