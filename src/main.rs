#[cfg(all(not(debug_assertions), feature = "debug"))]
compile_error!("Do not enable the `debug` feature in release builds.");

use bevy::app::AppExit;

use crate::app::{
    Game,
    config::AppConfig,
    error_handler::{AppError, ErrorHandler, ExitHandler},
};

mod app;

pub const SAVE_DEFAULT_CONFIG_WHEN_MISSING: bool = false;

fn main() -> AppExit {
    #[cfg(not(target_arch = "wasm32"))]
    if let Err(e) = Game::create_project_dirs_if_missing() {
        ErrorHandler::handle_error(AppError::CouldNotCreateProjectDirs(e));

        return AppExit::error();
    }

    #[cfg(not(target_arch = "wasm32"))]
    let config = AppConfig::autoload().unwrap_or_else(|| {
        let default_config = AppConfig::default();

        if SAVE_DEFAULT_CONFIG_WHEN_MISSING {
            eprintln!(
                "No configuration file found. Using default configuration and saving it to the project directory."
            );
            if let Err(e) = default_config.save_in_project_dir() {
                ErrorHandler::handle_error(AppError::CouldNotSaveDefaultConfig(e));
            }
        } else {
            eprintln!("No configuration file found. Using default configuration.");
        }

        default_config
    });

    #[cfg(target_arch = "wasm32")]
    let config = AppConfig::default();

    let exit_code = Game::run(config);

    ExitHandler::handle_exit_code(exit_code)
}
