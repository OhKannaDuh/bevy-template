use std::num::NonZero;

use bevy::app::AppExit;

pub struct ExitHandler;
impl ExitHandler {
    pub fn handle_exit_code(exit_code: AppExit) -> AppExit {
        if let AppExit::Error(code) = exit_code {
            ErrorHandler::handle_error(code);
        }

        exit_code
    }
}

pub struct ErrorHandler;
impl ErrorHandler {
    pub fn handle_error(code: NonZero<u8>) {
        eprintln!("Application exited with error code: {}", code);
    }
}
