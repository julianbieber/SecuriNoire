use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::level_spectre::SpectreStates;

pub struct PuzzlePlugin;

impl Plugin for PuzzlePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(SpectreStates::Puzzle), setup_puzzle);
    }
}

fn setup_puzzle(mut commands: Commands) {
    commands.spawn((Camera2d::default(), DespawnOnExit(SpectreStates::Puzzle)));
    commands.spawn_scene(predictor_marble_input());
    commands.spawn_scene(predictor_marble_track());
    commands.spawn_scene(probe_marble_track());
    commands.spawn_scene(secret_submit_input());
}

#[derive(Component, FromTemplate)]
struct PredictorMarbleInput {
    value: u8,
}
#[derive(Component, FromTemplate)]
struct PredictorMarbleText;

fn predictor_marble_input() -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            top: px(10),
            left: px(10),
            width: px(100),
            height: px(40),
        }
        PredictorMarbleInput
        Children[
            Button
            ImageNode{color: Color::BLACK}
            on(decrement_button)
            --
            PredictorMarbleText
            Text("0")
            --
            Button
            ImageNode{color: Color::BLACK}
            on(increment_button)
        ]
    }
}

fn decrement_button(
    _: On<Activate>,
    mut marble_state: Single<&mut PredictorMarbleInput>,
    mut text: Single<&mut Text, With<PredictorMarbleText>>,
) {
    if marble_state.value > 0 {
        marble_state.value -= 1;
        let v = marble_state.value;
        text.0 = format!("{v}");
    }
}
fn increment_button(
    _: On<Activate>,
    mut marble_state: Single<&mut PredictorMarbleInput>,
    mut text: Single<&mut Text, With<PredictorMarbleText>>,
) {
    if marble_state.value < 13 {
        marble_state.value += 1;
        let v = marble_state.value;
        text.0 = format!("{v}");
    }
}

fn predictor_marble_track() -> impl Scene {
    bsn! {
        Transform::from_scale(Vec3::ONE * 20.0)
        Visibility
        Children[
            Mesh2d(asset_value(predictor_marble_track_mesh()))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
            --
            Transform::from_translation(Vec3::new(-9.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::WHITE))
            --
            Transform::from_translation(Vec3::new(-8.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
            --
            Transform::from_translation(Vec3::new(-7.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::WHITE))
            --
            Transform::from_translation(Vec3::new(-6.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
            --
            Transform::from_translation(Vec3::new(-5.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::WHITE))
            --
            Transform::from_translation(Vec3::new(-4.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
            --
            Transform::from_translation(Vec3::new(-3.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::WHITE))
            --
            Transform::from_translation(Vec3::new(-2.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
        ]
    }
}

fn probe_marble_track() -> impl Scene {
    bsn! {}
}

fn secret_submit_input() -> impl Scene {
    bsn! {}
}

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

fn predictor_marble_track_mesh() -> Mesh {
    let mut points = Vec::new();
    // first section
    points.push(v(-10.0, 10.0));
    points.push(v(-2.0, 10.0));
    points.push(v(0.0, 5.0));
    points.push(v(0.0, 0.0));
    points.push(v(-2.0, -5.0));
    points.push(v(-10.0, -5.0));
    // second section
    points.push(v(4.0, 10.0));
    points.push(v(4.0, 5.0));
    points.push(v(4.0, -5.0));
    points.push(v(2.0, 0.0));
    points.push(v(2.0, 5.0));
    // third section
    points.push(v(1.0, -2.0));
    points.push(v(2.0, -5.0));
    points.push(v(4.0, -5.0));
    points.push(v(4.0, -10.0));
    points.push(v(-2.0, -10.0));
    points.push(v(-2.0, -9.0));

    let points: Vec<_> = points
        .into_iter()
        .map(|v| Vec3::new(v.x, v.y, 0.0))
        .collect();

    let mut uvs = Vec::new();
    // first section
    uvs.push(v(0.0, 1.0));
    uvs.push(v(0.53, 10.0));
    uvs.push(v(1.0, 0.66));
    uvs.push(v(1.0, 0.33));
    uvs.push(v(0.53, 0.0));
    uvs.push(v(0.0, 0.0));
    // second section
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    // third section
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));

    let normals = vec![Vec3::Z; 17];

    let mut indices: Vec<u16> = [0, 1, 2, 0, 2, 3, 0, 3, 4, 0, 4, 5].into();
    indices.extend_from_slice(&[6, 7, 10, 7, 9, 10, 7, 8, 9]);
    indices.extend_from_slice(&[11, 12, 16, 12, 13, 14, 15, 12, 14, 15, 16, 12]);

    let m = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        RenderAssetUsages::all(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(bevy::mesh::Indices::U16(indices.into()));
    m
}
