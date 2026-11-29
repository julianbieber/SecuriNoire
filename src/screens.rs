use bevy::{
    app::{App, Plugin},
    state::{app::AppExtStates, state::States},
};

use crate::{
    level_spectre::LevelSpectrePlugin, level1::Level1Plugin, main_screen::MainScreenPlugin,
};

pub struct ScreenPlugin;

impl Plugin for ScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<Screen>();
        app.add_plugins((MainScreenPlugin, Level1Plugin, LevelSpectrePlugin));
    }
}

#[derive(States, Clone, Copy, Eq, PartialEq, Hash, Debug, Default)]
pub enum Screen {
    #[default]
    LevelSelect,
    Level1,
    LevelSpectre,
}
