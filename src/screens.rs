use bevy::{
    app::{App, Plugin},
    state::{app::AppExtStates, state::States},
};

use crate::{level1::Level1Plugin, main_screen::MainScreenPlugin};

pub struct ScreenPlugin;

impl Plugin for ScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<Screen>();
        app.add_plugins((MainScreenPlugin, Level1Plugin));
    }
}

#[derive(States, Clone, Copy, Eq, PartialEq, Hash, Debug, Default)]
pub enum Screen {
    #[default]
    LevelSelect,
    Level1,
}
