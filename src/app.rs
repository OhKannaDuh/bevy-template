use bevy::{
    DefaultPlugins,
    app::{App, AppExit, PluginGroup},
};

use crate::app::config::{AppConfig, ConfigPlugin};

pub mod config;
pub mod scene;
pub mod states;

pub mod error_handler;

#[cfg(debug_assertions)]
mod prototyping;

pub struct Game;
impl Game {
    pub const APP_QUALIFIER: &'static str = "com";
    pub const APP_ORGANIZATION: &'static str = "ohkannaduh";
    pub const APP_NAME: &'static str = env!("CARGO_PKG_NAME");

    /// Get the project directories for the application.
    pub fn get_project_dirs() -> Option<directories::ProjectDirs> {
        directories::ProjectDirs::from(Self::APP_QUALIFIER, Self::APP_ORGANIZATION, Self::APP_NAME)
    }

    pub fn create_project_dirs_if_missing() -> Result<(), std::io::Error> {
        let Some(dirs) = Self::get_project_dirs() else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Could not determine project directories.",
            ));
        };

        if !dirs.config_dir().exists() {
            if let Err(e) = std::fs::create_dir_all(dirs.config_dir()) {
                eprintln!("Failed to create config directory: {}", e);
                return Err(e);
            }
        }

        if !dirs.data_dir().exists() {
            if let Err(e) = std::fs::create_dir_all(dirs.data_dir()) {
                eprintln!("Failed to create data directory: {}", e);
                return Err(e);
            }
        }

        Ok(())
    }

    pub fn run(config: AppConfig) -> AppExit {
        App::new().add_plugins(Plugins(config)).run()
    }
}

pub struct Plugins(AppConfig);
impl PluginGroup for Plugins {
    fn build(self) -> bevy::app::PluginGroupBuilder {
        let builder = bevy::app::PluginGroupBuilder::start::<Self>()
            .add(ConfigPlugin(self.0))
            .add_group(DefaultPlugins)
            .add_group(states::StatePlugins);

        #[cfg(debug_assertions)]
        let builder = builder.add(prototyping::PrototypingPlugin);

        builder
    }
}
