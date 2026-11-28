//! Builds the app: the engine, UI and game plugins, and the theme they share.

use bevy::{
    feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme},
    prelude::*,
};
use bevy_rand::{plugin::EntropyPlugin, prelude::WyRand};

use crate::screens::ScreenPlugin;

mod level1;
mod main_screen;
mod screens;

fn main() -> AppExit {
    App::new()
        .add_plugins((
            DefaultPlugins,
            FeathersPlugins,
            ScreenPlugin,
            EntropyPlugin::<WyRand>::default(),
        ))
        .insert_resource(UiTheme(create_dark_theme()))
        .run()
}
