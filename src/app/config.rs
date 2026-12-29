use std::{env, fs, path::Path};

use bevy::app::{App, Plugin};
use serde::Deserialize;

// Example of how to add new config version:
// v2.rs
// use bevy::ecs::resource::Resource;
// use serde::{Deserialize, Serialize};
//
// #[derive(Serialize, Deserialize, Debug, Clone, Resource)]
// #[serde(deny_unknown_fields)]
// pub struct Config {
//     pub title: String,
//     pub new_field: u32,
// }
//
// impl From<super::v1::Config> for Config {
//     fn from(config: super::v1::Config) -> Self {
//         Self {
//             title: config.title,
//             new_field: 0,
//         }
//     }
// }
//
// impl Default for Config {
//     fn default() -> Self {
//         super::v1::Config::default().into()
//     }
// }

mod v1;

pub use v1::Config as AppConfig;

use crate::app::Game;

#[derive(Deserialize)]
#[serde(untagged)]
enum AnyConfig {
    V1(v1::Config),
}

impl From<AnyConfig> for AppConfig {
    fn from(any: AnyConfig) -> Self {
        match any {
            AnyConfig::V1(c) => c.into(),
        }
    }
}

impl AppConfig {
    pub const FILE_NAME: &'static str = "config.toml";

    fn candidate_paths() -> Vec<std::path::PathBuf> {
        let mut paths = Vec::new();

        // Check the directory of the executable
        if let Ok(exe) = env::current_exe() {
            if let Some(dir) = exe.parent() {
                paths.push(dir.join(Self::FILE_NAME));
            }
        }

        // Check the current working directory
        if let Ok(current_dir) = env::current_dir() {
            paths.push(current_dir.join(Self::FILE_NAME));
        }

        // Check the project directory (platform-specific)
        if let Some(proj_dirs) = Game::get_project_dirs() {
            paths.push(proj_dirs.config_dir().join(Self::FILE_NAME));
        }

        paths
    }

    pub fn autoload() -> Option<Self> {
        let paths = Self::candidate_paths();

        for path in paths {
            if let Some(config) = Self::load(&path) {
                return Some(config);
            }
        }

        None
    }

    pub fn load(path: impl AsRef<Path>) -> Option<Self> {
        let Ok(raw) = fs::read_to_string(path) else {
            return None;
        };

        toml::from_str::<AnyConfig>(&raw).map(Into::into).ok()
    }
}

pub struct ConfigPlugin(pub AppConfig);
impl Plugin for ConfigPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.0.clone());
    }
}
