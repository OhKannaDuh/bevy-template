use bevy::{DefaultPlugins, app::PluginGroup};

pub mod scene;
pub mod states;

pub struct Plugins;
impl PluginGroup for Plugins {
    fn build(self) -> bevy::app::PluginGroupBuilder {
        bevy::app::PluginGroupBuilder::start::<Self>()
            .add_group(DefaultPlugins)
            .add_group(states::StatePlugins)
    }
}
