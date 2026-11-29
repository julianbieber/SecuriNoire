//! The screens outside gameplay, and the example tooltips they show.

use crate::{CliArgsResource, screens::Screen};
use bevy::prelude::*;
use bevy_rand::prelude::{GlobalRng, WyRand};
use rand_core::Rng;

pub struct MainScreenPlugin;

impl Plugin for MainScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::LevelSelect), level_select);
    }
}

fn level_select(
    mut _rng: Single<&mut WyRand, With<GlobalRng>>,
    mut next: ResMut<NextState<Screen>>,
    args: Res<CliArgsResource>,
) {
    let level = if let Some(level) = args.args.level {
        level
    } else {
        _rng.next_u32() % 2
    };
    match level {
        0 => next.set(Screen::Level1),
        1 => next.set(Screen::LevelSpectre),
        _ => (),
    };
}
