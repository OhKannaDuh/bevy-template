use bevy::ecs::resource::Resource;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Resource)]
#[serde(deny_unknown_fields)]
pub struct Config;

impl Default for Config {
    fn default() -> Self {
        Self
    }
}
