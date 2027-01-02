use std::{fs, path::Path};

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

    #[cfg(all(target_arch = "wasm32", has_bundled_config))]
    const BUNDLED_TOML: Option<&'static str> = Some(include_str!(concat!(
        std::env!("CARGO_MANIFEST_DIR"),
        "/config-wasm32.toml"
    )));

    #[cfg(all(target_arch = "wasm32", not(has_bundled_config)))]
    const BUNDLED_TOML: Option<&'static str> = None;

    fn from_toml_str(raw: &str) -> Option<Self> {
        toml::from_str::<AnyConfig>(raw).map(Into::into).ok()
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn candidate_paths() -> Vec<std::path::PathBuf> {
        use crate::app::Game;

        let mut paths = Vec::new();

        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                paths.push(dir.join(Self::FILE_NAME));
            }
        }

        if let Ok(current_dir) = std::env::current_dir() {
            paths.push(current_dir.join(Self::FILE_NAME));
        }

        if let Some(proj_dirs) = Game::get_project_dirs() {
            paths.push(proj_dirs.config_dir().join(Self::FILE_NAME));
        }

        paths
    }

    pub fn autoload() -> Option<Self> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            for path in Self::candidate_paths() {
                if let Some(config) = Self::load(&path) {
                    return Some(config);
                }
            }
            None
        }

        #[cfg(target_arch = "wasm32")]
        {
            Self::BUNDLED_TOML
                .and_then(Self::from_toml_str)
                .or_else(|| Some(Self::default()))
        }
    }

    pub fn load(path: impl AsRef<Path>) -> Option<Self> {
        let raw = fs::read_to_string(path).ok()?;
        Self::from_toml_str(&raw)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> std::io::Result<()> {
        let toml_string = toml::to_string_pretty(self).expect("Failed to serialize config");
        fs::write(path, toml_string)
    }

    pub fn save_in_project_dir(&self) -> std::io::Result<()> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            use crate::app::Game;

            if let Some(proj_dirs) = Game::get_project_dirs() {
                let config_path = proj_dirs.config_dir().join(Self::FILE_NAME);
                return self.save(config_path);
            }
        }

        Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Project directory not found",
        ))
    }
}

pub struct ConfigPlugin(pub AppConfig);
impl Plugin for ConfigPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(self.0.clone());
    }
}
