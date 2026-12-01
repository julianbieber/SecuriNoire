use bevy::prelude::*;

use crate::level_spectre::SpectreStates;

pub struct PuzzlePlugin;

impl Plugin for PuzzlePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(SpectreStates::Puzzle), setup_puzzle);
    }
}

fn setup_puzzle(mut commands: Commands) {
    commands.spawn((Camera2d::default(), DespawnOnExit(SpectreStates::Puzzle)));
}
