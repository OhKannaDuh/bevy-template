use dawns_states::{StateTransition, TransitionableState, state};

use bevy::{
    app::App,
    camera::Camera2d,
    color::Color,
    ecs::{
        hierarchy::Children,
        resource::Resource,
        system::{Commands, Res},
    },
    scene::{CommandsSceneExt, SceneList, bsn, bsn_list},
    state::app::AppExtStates,
    text::{FontSize, TextColor, TextFont},
    ui::{AlignItems, BackgroundColor, JustifyContent, Node, percent, widget::Text},
};

use crate::app::scene::StateSceneEntitySpawner;

state! {
    App => {
        Loading,
        MainMenu,
        InGame,
        Error,
    }

    transitions {
        Loading => MainMenu
    }

    fallback => Error
}

#[derive(Debug, Clone, Resource)]
pub struct AppStateErrorScreenContext {
    message: String,
}

pub struct AppStateErrorScreen;
impl StateSceneEntitySpawner for AppStateErrorScreen {
    type State = AppState;
    fn state() -> Self::State {
        AppState::Error
    }
}

impl AppStateErrorScreen {
    pub fn on_enter(mut commands: Commands, context: Option<Res<AppStateErrorScreenContext>>) {
        let message = context
            .as_deref()
            .map(|ctx| ctx.message.as_str())
            .unwrap_or("An error occurred in the application.");

        commands.spawn_scene_list(Self::scene(message));
    }

    fn scene(message: &str) -> impl SceneList {
        bsn_list! {
            @Self::spawn("Camera", bsn! {
                Camera2d
            })
            --
            @Self::spawn("UI", bsn! {
                Node {
                    width: percent(100.0),
                    height: percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                }
                BackgroundColor(Color::srgb(0.8, 0.1, 0.1))
                Children [
                    Text(message)
                    TextFont {
                        font_size: FontSize::Px(40.0),
                    }
                    TextColor(Color::WHITE)
                ]
            })
        }
    }
}

impl AppStatePluginExt for AppStatePlugin {
    fn configure(&self, app: &mut App) {
        // Skip loading in template, just go straight to main menu for prototyping
        app.on_enter_app_loading(AppState::advance);
        // Skip main menu in template, just go straight to in-game for prototyping
        app.on_enter_app_main_menu(|mut state: StateTransition<AppState>| {
            state.set(AppState::InGame);
        });

        // Show error screen if an error occurs in the application
        app.on_enter_app_error(AppStateErrorScreen::on_enter);
    }
}
