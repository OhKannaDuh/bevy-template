use bevy::app::{App, AppExit};

mod app;

fn main() -> AppExit {
    App::new().add_plugins(app::Plugins).run()
}
