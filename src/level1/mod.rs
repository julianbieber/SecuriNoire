use bevy::prelude::*;

use crate::screens::Screen;

pub struct Level1Plugin;

impl Plugin for Level1Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Level1), start);
    }
}

fn start(mut commands: Commands) {
    commands.spawn((Camera2d::default(), DespawnOnExit(Screen::Level1)));
    commands.spawn_scene(bsn! {
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(12),
        }
        Children [
            Text("Lorem Ipsum")
        ]
    });
}
