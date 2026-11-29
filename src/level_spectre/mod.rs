use bevy::prelude::*;

use crate::screens::Screen;

pub struct LevelSpectrePlugin;

impl Plugin for LevelSpectrePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<SpectreStates>()
            .add_systems(OnEnter(Screen::LevelSpectre), init_state)
            .add_systems(OnEnter(SpectreStates::Story), setup_story);
    }
}

#[derive(States, Clone, Copy, Eq, PartialEq, Hash, Debug, Default)]
pub enum SpectreStates {
    #[default]
    None,
    Story,
    _Discover,
    _Puzzle,
}

fn init_state(mut next: ResMut<NextState<SpectreStates>>) {
    next.set(SpectreStates::Story);
}

fn setup_story(mut commands: Commands) {
    commands.spawn((Camera3d::default(), DespawnOnExit(SpectreStates::Story)));
    commands.spawn_scene_list(bsn_list! {
        Mesh3d(asset_value(Cuboid::new(10.0, 1.0, 10.0)))
        MeshMaterial3d<StandardMaterial>(asset_value(Color::BLACK))
        Transform::from_translation(Vec3::Y * -5.0)
        --
        Mesh3d(asset_value(Cuboid::new(10.0, 1.0, 10.0)))
        MeshMaterial3d<StandardMaterial>(asset_value(Color::BLACK))
        Transform::from_translation(Vec3::Y * 5.0)
        --
        Mesh3d(asset_value(Cuboid::new(1.0, 10.0, 10.0)))
        MeshMaterial3d<StandardMaterial>(asset_value(Color::BLACK))
        Transform::from_translation(Vec3::X * 5.0)
        --
        Mesh3d(asset_value(Cuboid::new(1.0, 10.0, 10.0)))
        MeshMaterial3d<StandardMaterial>(asset_value(Color::BLACK))
        Transform::from_translation(Vec3::X * -5.0)
        --
        Mesh3d(asset_value(Cuboid::new(10.0, 10.0, 1.0)))
        MeshMaterial3d<StandardMaterial>(asset_value(Color::BLACK))
        Transform::from_translation(Vec3::Z * -5.0)
        --
        Mesh3d(asset_value(Cuboid::new(10.0, 10.0, 1.0)))
        MeshMaterial3d<StandardMaterial>(asset_value(Color::BLACK))
        Transform::from_translation(Vec3::Z * -5.0)

    });
}
