//! Builds the app: the engine, UI and game plugins, and the theme they share.

use avian2d::PhysicsPlugins;
use bevy::{
    feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme},
    prelude::*,
};
use bevy_rand::{plugin::EntropyPlugin, prelude::WyRand};
use clap::Parser;

use crate::screens::ScreenPlugin;

mod level1;
mod level_spectre;
mod main_screen;
mod screens;

#[derive(Parser)]
struct CliArgs {
    #[arg(long)]
    level: Option<u32>,
}

fn main() -> AppExit {
    let args = CliArgs::parse();
    App::new()
        .add_plugins((
            DefaultPlugins,
            FeathersPlugins,
            ScreenPlugin,
            EntropyPlugin::<WyRand>::default(),
            PhysicsPlugins::default(),
        ))
        .insert_resource(UiTheme(create_dark_theme()))
        .insert_resource(CliArgsResource { args })
        .run()
}

#[derive(Resource)]
pub struct CliArgsResource {
    args: CliArgs,
}
