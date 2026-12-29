use bevy::app::AppExit;

use crate::app::{
    Game,
    config::AppConfig,
    error_handler::{AppError, ErrorHandler, ExitHandler},
};

mod app;

fn main() -> AppExit {
    if let Err(e) = Game::create_project_dirs_if_missing() {
        ErrorHandler::handle_error(AppError::CouldNotCreateProjectDirs(e));

        return AppExit::error();
    }

    let config = AppConfig::autoload().unwrap_or_default();

    let exit_code = Game::run(config);

    ExitHandler::handle_exit_code(exit_code)
}
