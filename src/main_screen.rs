//! The screens outside gameplay, and the example tooltips they show.

use crate::screens::Screen;
use bevy::prelude::*;
use bevy_rand::prelude::{GlobalRng, WyRand};

pub struct MainScreenPlugin;

impl Plugin for MainScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_camera);
        app.add_systems(OnEnter(Screen::LevelSelect), level_select);
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn level_select(
    mut _rng: Single<&mut WyRand, With<GlobalRng>>,
    mut next: ResMut<NextState<Screen>>,
) {
    next.set(Screen::Level1);
}
