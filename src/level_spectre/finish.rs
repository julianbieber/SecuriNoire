use bevy::prelude::*;

use crate::level_spectre::SpectreStates;

pub struct FinishPlugin;

impl Plugin for FinishPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(SpectreStates::Finish), setup);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((Camera2d, DespawnOnExit(SpectreStates::Finish)));
    commands.spawn_scene(bsn! {
        DespawnOnExit<SpectreStates>(SpectreStates::Finish)
        Node{

        }
        Children[
            Text("Finished spectre")
        ]
    });
}
