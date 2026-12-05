use std::time::Duration;

use bevy::{
    core_pipeline::fullscreen_material::FullscreenMaterialPlugin, pbr::ExtendedMaterial, prelude::*,
};

use crate::{
    level_spectre::{
        dialogue::DialoguePlugin,
        finish::FinishPlugin,
        puzzle::PuzzlePlugin,
        screenspace_blink::{
            BlinkEffect, BlinkTimer, blink_effect, blink_events, blink_regularily,
        },
        story_visuals::{WindowMaterial, setup_story, update_time},
    },
    screens::Screen,
};
mod dialogue;
mod finish;
mod puzzle;
mod screenspace_blink;
mod story_visuals;

pub struct LevelSpectrePlugin;

impl Plugin for LevelSpectrePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<SpectreStates>()
            .add_plugins(PuzzlePlugin)
            .add_plugins(FinishPlugin)
            .insert_resource(BlinkTimer(Timer::new(
                Duration::from_secs(5),
                TimerMode::Repeating,
            )))
            .add_plugins(MaterialPlugin::<
                ExtendedMaterial<StandardMaterial, WindowMaterial>,
            >::default())
            .add_plugins(FullscreenMaterialPlugin::<BlinkEffect>::default())
            .add_plugins(DialoguePlugin)
            .add_systems(OnEnter(Screen::LevelSpectre), init_state)
            .add_systems(OnEnter(SpectreStates::Story), setup_story)
            .add_systems(
                Update,
                (update_time, blink_effect, blink_regularily)
                    .run_if(in_state(SpectreStates::Story)),
            )
            .add_systems(OnExit(Screen::LevelSpectre), leave_level)
            .add_observer(blink_events);
    }
}

fn leave_level(mut next: ResMut<NextState<SpectreStates>>) {
    next.set(SpectreStates::None);
}

#[derive(States, Clone, Copy, Eq, PartialEq, Hash, Debug, Default)]
pub enum SpectreStates {
    #[default]
    None,
    Story,
    _Discover,
    Puzzle,
    Finish,
}

fn init_state(mut next: ResMut<NextState<SpectreStates>>) {
    next.set(SpectreStates::Story);
}
