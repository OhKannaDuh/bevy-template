use bevy::app::AppExit;

use crate::app::{Game, config::AppConfig, error_handler::ExitHandler};

mod app;

fn main() -> AppExit {
    let config = AppConfig::autoload().unwrap_or_default();

    let exit_code = Game::run(config);

    ExitHandler::handle_exit_code(exit_code)
}
