use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
};

use crate::{level_spectre::dialogue::DialoguePlugin, screens::Screen};
mod dialogue;

pub struct LevelSpectrePlugin;

impl Plugin for LevelSpectrePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<SpectreStates>()
            .add_plugins(MaterialPlugin::<
                ExtendedMaterial<StandardMaterial, WindowMaterial>,
            >::default())
            .add_plugins(DialoguePlugin)
            .add_systems(OnEnter(Screen::LevelSpectre), init_state)
            .add_systems(OnEnter(SpectreStates::Story), setup_story)
            .add_systems(Update, update_time.run_if(in_state(SpectreStates::Story)))
            .add_systems(OnExit(Screen::LevelSpectre), leave_level);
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
    _Puzzle,
}

fn init_state(mut next: ResMut<NextState<SpectreStates>>) {
    next.set(SpectreStates::Story);
}

fn update_time(
    time: Res<Time>,
    handles: Query<&MeshMaterial3d<ExtendedMaterial<StandardMaterial, WindowMaterial>>>,
    mut materials: ResMut<Assets<ExtendedMaterial<StandardMaterial, WindowMaterial>>>,
) {
    for h in &handles {
        if let Some(mut m) = materials.get_mut(h.id()) {
            m.extension.time = time.elapsed_secs();
        }
    }
}

fn setup_story(mut commands: Commands, time: Res<Time>) {
    commands.spawn((Camera3d::default(), DespawnOnExit(SpectreStates::Story)));
    commands.spawn_scene_list(bsn_list! {
        Mesh3d(asset_value(Cuboid::new(10.0, 1.0, 10.0)))
        MeshMaterial3d<StandardMaterial>(asset_value(Color::BLACK))
        Transform::from_translation(Vec3::Y * -5.0)
        DespawnOnExit::<SpectreStates>(SpectreStates::Story)
        --
        Mesh3d(asset_value(Cuboid::new(10.0, 1.0, 10.0)))
        MeshMaterial3d<StandardMaterial>(asset_value(Color::BLACK))
        Transform::from_translation(Vec3::Y * 5.0)
        DespawnOnExit::<SpectreStates>(SpectreStates::Story)
        --
        Mesh3d(asset_value(Cuboid::new(1.0, 10.0, 10.0)))
        MeshMaterial3d<StandardMaterial>(asset_value(Color::BLACK))
        Transform::from_translation(Vec3::X * 5.0)
        DespawnOnExit::<SpectreStates>(SpectreStates::Story)
        --
        Mesh3d(asset_value(Cuboid::new(1.0, 10.0, 10.0)))
        MeshMaterial3d<StandardMaterial>(asset_value(Color::BLACK))
        Transform::from_translation(Vec3::X * -5.0)
        DespawnOnExit::<SpectreStates>(SpectreStates::Story)
        --
        Mesh3d(asset_value(Cuboid::new(10.0, 10.0, 1.0)))
        MeshMaterial3d<StandardMaterial>(asset_value(Color::BLACK))
        Transform::from_translation(Vec3::Z * 5.0)
        DespawnOnExit::<SpectreStates>(SpectreStates::Story)
        --
        Mesh3d(asset_value(Cuboid::new(10.0, 10.0, 1.0)))
        MeshMaterial3d<ExtendedMaterial<StandardMaterial, WindowMaterial>>(asset_value(ExtendedMaterial{
            base: Color::BLACK.into(),
            extension: WindowMaterial::new(&time)
        }))
        Transform::from_translation(Vec3::Z * -5.0)
        DespawnOnExit::<SpectreStates>(SpectreStates::Story)
        --
        Mesh3d(asset_value(Cuboid::new(10.0, 10.0, 1.0)))
        MeshMaterial3d<StandardMaterial>(asset_value(Color::WHITE))
        Transform::from_translation(Vec3::Z * -9.0)
        DespawnOnExit::<SpectreStates>(SpectreStates::Story)
        --
        PointLight{
            radius: 2.0,
            color: Color::srgb(0.4, 0.2, 0.2)
        }
        Transform::from_translation(Vec3::new(2.0, 2.0, -8.0))
        DespawnOnExit::<SpectreStates>(SpectreStates::Story)
    });
}

#[derive(Asset, AsBindGroup, Reflect, Clone, Default)]
struct WindowMaterial {
    #[uniform(100)]
    time: f32,
    // Web examples WebGL2 support: structs must be 16 byte aligned.
    #[uniform(100)]
    _webgl2_padding_8b: u32,
    #[uniform(100)]
    _webgl2_padding_12b: u32,
    #[uniform(100)]
    _webgl2_padding_16b: u32,
}

impl WindowMaterial {
    fn new(time: &Time) -> Self {
        Self {
            time: time.elapsed_secs(),
            ..default()
        }
    }
}

const SHADER_ASSET_PATH: &str = "spectre/shaders/window.wesl";

impl MaterialExtension for WindowMaterial {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        SHADER_ASSET_PATH.into()
    }

    fn alpha_mode() -> Option<AlphaMode> {
        Some(AlphaMode::Blend)
    }

    fn prepass_fragment_shader() -> bevy::shader::ShaderRef {
        SHADER_ASSET_PATH.into()
    }

    fn deferred_fragment_shader() -> bevy::shader::ShaderRef {
        SHADER_ASSET_PATH.into()
    }
}
