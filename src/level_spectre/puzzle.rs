use std::f32::consts::PI;

use avian2d::prelude::*;
use bevy::mesh::Indices;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::level_spectre::SpectreStates;
use crate::level_spectre::puzzle_mesh::predictor_marble_track_mesh;

pub struct PuzzlePlugin;

impl Plugin for PuzzlePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(SpectreStates::Puzzle), setup_puzzle)
            .add_systems(OnExit(SpectreStates::Puzzle), leave_puzzle);
    }
}

fn setup_puzzle(mut commands: Commands, mut gravity: ResMut<Gravity>) {
    gravity.0 = Vec2::new(0.0, -100.0);
    commands.spawn((Camera2d::default(), DespawnOnExit(SpectreStates::Puzzle)));
    commands.spawn_scene(predictor_marble_input());
    commands.spawn_scene(predictor_marble_track());
    commands.spawn_scene(predictor_marble_track_mirror());
    commands.spawn_scene(probe_marble_track());
    commands.spawn_scene(secret_submit_input());
}
fn leave_puzzle(mut gravity: ResMut<Gravity>) {
    gravity.0 = Gravity::default().0;
}

#[derive(Component, FromTemplate)]
struct PredictorMarbleInput {
    value: u8,
}
#[derive(Component, FromTemplate)]
struct PredictorMarbleText;

fn predictor_marble_input() -> impl Scene {
    bsn! {
        DespawnOnExit<SpectreStates>(SpectreStates::Puzzle)
        Node {
            position_type: PositionType::Absolute,
            top: px(10),
            left: px(10),
            width: px(100),
            height: px(40),
            flex_direction: FlexDirection::Column
        }
        PredictorMarbleInput
        Children[
            Node {
                flex_direction: FlexDirection::Row
                height: px(20),
            }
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
            --
            Node{
                flex_direction: FlexDirection::Row
                height: px(20),
            }
            Children[
                Button
                ImageNode{color: Color::srgb(0.3, 0.2, 0.9)}
                on(spawn_marble)
            ]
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

fn spawn_marble(
    _: On<Activate>,
    mut commands: Commands,
    marble: Query<(), With<PredictorMarble>>,
    current_value: Single<&PredictorMarbleInput>,
) {
    if marble.is_empty() {
        commands.spawn_scene(bsn! {
            Mesh2d(asset_value(Circle::new(10.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.3, 0.2, 0.1)))
            Collider::circle(10.0)
            RigidBody::Dynamic
            Transform::from_translation(Vec3::new(40.0, 200.0, 0.0))
            PredictorMarble{value: {current_value.value}}
        });
    }
}

#[derive(Component, FromTemplate)]
struct PredictorTrackGate {
    open_on: bool,
}

#[derive(Component, FromTemplate)]
struct PredictorMarble {
    value: u8,
}

#[derive(Component, FromTemplate)]
struct MemorySlot {
    index: u8,
}

fn predictor_marble_track() -> impl Scene {
    let main_mesh = predictor_marble_track_mesh();
    let vertices = main_mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
    let idx = match main_mesh.indices().unwrap() {
        Indices::U16(idx) => idx
            .as_chunks::<3>()
            .0
            .iter()
            .map(|i| [i[0] as u32, i[1] as u32, i[2] as u32])
            .collect(),
        Indices::U32(idx) => idx.as_chunks::<3>().0.to_vec(),
    };
    let c = Collider::trimesh(
        vertices
            .as_float3()
            .unwrap()
            .into_iter()
            .map(|v| Vec2::new(v[0], v[1]))
            .collect(),
        idx,
    );
    bsn! {
        Transform::from_scale(Vec3::ONE * 20.0)
        Visibility
        DespawnOnExit<SpectreStates>(SpectreStates::Puzzle)
        Children[
            Mesh2d(asset_value(main_mesh))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
            c
            RigidBody::Static
            --
            Transform::from_translation(Vec3::new(-9.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::WHITE))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            MemorySlot{
                index: 0
            }
            CollisionEventsEnabled
            on(marble_reached_slot)
            --
            Transform::from_translation(Vec3::new(-8.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            MemorySlot{
                index: 1
            }
            CollisionEventsEnabled
            on(marble_reached_slot)
            --
            Transform::from_translation(Vec3::new(-7.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::WHITE))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            MemorySlot{
                index: 2
            }
            CollisionEventsEnabled
            on(marble_reached_slot)
            --
            Transform::from_translation(Vec3::new(-6.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            MemorySlot{
                index: 3
            }
            CollisionEventsEnabled
            on(marble_reached_slot)
            --
            Transform::from_translation(Vec3::new(-5.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::WHITE))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            MemorySlot{
                index: 4
            }
            CollisionEventsEnabled
            on(marble_reached_slot)
            --
            Transform::from_translation(Vec3::new(-4.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            MemorySlot{
                index: 5
            }
            CollisionEventsEnabled
            on(marble_reached_slot)
            --
            Transform::from_translation(Vec3::new(-3.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::WHITE))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            MemorySlot{
                index: 6
            }
            CollisionEventsEnabled
            on(marble_reached_slot)
            --
            Transform::from_translation(Vec3::new(-2.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            MemorySlot{
                index: 7
            }
            CollisionEventsEnabled
            on(marble_reached_slot)
            --
            Transform::from_translation(Vec3::new(0.5, -1.4, 0.0)).with_rotation(Quat::from_rotation_z(PI * -0.33))
            Mesh2d(asset_value(Rectangle::new(2.4, 0.1)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.1, 0.4, 0.7)))
            Collider::rectangle(2.4, 0.1)
            RigidBody::Static
            PredictorTrackGate {
                open_on: true
            }
            CollisionEventsEnabled
            on(marble_reached_slot)
            --
            Transform::from_translation(Vec3::new(1.5, -1.4, 0.0)).with_rotation(Quat::from_rotation_z(PI * 0.33))
            Mesh2d(asset_value(Rectangle::new(2.4, 0.1)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.1, 0.4, 0.7)))
            Collider::rectangle(2.4, 0.1)
            RigidBody::Static
            PredictorTrackGate {
                open_on: false
            }
            CollisionEventsEnabled
            on(marble_reached_slot)
            --
            Transform::from_translation(Vec3::new(1.0, -1.5, 0.0))
            // Mesh2d(asset_value(Rectangle::new(2.0, 2.0)))
            // MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.5, 0.4, 0.7)))
            Collider::rectangle(2.0, 2.0)
            RigidBody::Static
            Sensor
            CollisionEventsEnabled
            on(eval_if)
            --
            Transform::from_translation(Vec3::new(3.0, -5.99, 0.0))
            // Mesh2d(asset_value(Rectangle::new(2.0, 2.0)))
            // MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.5, 0.4, 0.7)))
            Collider::rectangle(2.0, 2.0)
            RigidBody::Static
            Sensor
            CollisionEventsEnabled
            on(eval_not_if_reached)
        ]
    }
}

/// we spawn the marble on the predicted side and once that one moved to the end of one side, we open the correct gate
fn eval_if(
    event: On<CollisionStart>,
    marble: Query<&PredictorMarble>,
    mut gates: Query<(Entity, &PredictorTrackGate, &mut Visibility), Without<MemorySlot>>,
    mut slots: Query<(Entity, &MemorySlot, &mut Visibility), Without<PredictorTrackGate>>,
    mut commands: Commands,
) {
    if let Ok(marble) = marble.get(event.collider2) {
        if marble.value < 8 {
            if let Some(mut gate) = gates.iter_mut().find(|v| v.1.open_on) {
                *gate.2 = Visibility::Hidden;
                let _ = commands
                    .get_entity(gate.0)
                    .map(|mut v| {
                        v.insert(Sensor);
                    })
                    .map_err(|e| warn!(error =? e, "Error"));
            }

            if let Some(mut matching_slot) = slots.iter_mut().find(|s| s.1.index == marble.value) {
                *matching_slot.2 = Visibility::Hidden;
            }
        } else {
            if let Some(mut gate) = gates.iter_mut().find(|v| !v.1.open_on) {
                *gate.2 = Visibility::Hidden;
                let _ = commands
                    .get_entity(gate.0)
                    .map(|mut v| {
                        v.insert(Sensor);
                    })
                    .map_err(|e| warn!(error =? e, "Error"));
            }
        }
    }
}

fn eval_not_if_reached(
    _: On<CollisionStart>,
    marble: Single<(Entity, &PredictorMarble)>,
    mut gates: Query<(Entity, &PredictorTrackGate, &mut Visibility), Without<MemorySlot>>,
    mut commands: Commands,
) {
    let _ = commands
        .get_entity(marble.0)
        .map(|mut v| v.despawn())
        .map_err(|e| warn!(error =? e, "Error"));
    for mut g in &mut gates {
        *g.2 = Visibility::Inherited;
        let _ = commands
            .get_entity(g.0)
            .map(|mut v| {
                v.remove::<Sensor>();
            })
            .map_err(|e| warn!(error =? e, "Error"));
    }
}

fn marble_reached_slot(
    event: On<CollisionStart>,
    mut slots: Query<(Entity, &MemorySlot, &mut Visibility), Without<PredictorTrackGate>>,
    marble: Single<(Entity, &PredictorMarble)>,
    mut commands: Commands,
    mut gates: Query<(Entity, &PredictorTrackGate, &mut Visibility), Without<MemorySlot>>,
) {
    if let Ok(mut slot) = slots.get_mut(event.collider1) {
        if marble.1.value == slot.1.index {
            let _ = commands
                .get_entity(marble.0)
                .map(|mut v| v.despawn())
                .map_err(|e| warn!(error =? e, "Error"));
            *slot.2 = Visibility::Inherited;
            for mut g in &mut gates {
                *g.2 = Visibility::Inherited;
                let _ = commands
                    .get_entity(g.0)
                    .map(|mut v| {
                        v.remove::<Sensor>();
                    })
                    .map_err(|e| warn!(error =? e, "Error"));
            }
        }
    }
}

fn probe_marble_track() -> impl Scene {
    bsn! {}
}

fn secret_submit_input() -> impl Scene {
    bsn! {}
}

fn predictor_marble_track_mirror() -> impl Scene {
    let main_mesh = predictor_marble_track_mesh();
    let vertices = main_mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
    let idx = match main_mesh.indices().unwrap() {
        Indices::U16(idx) => idx
            .as_chunks::<3>()
            .0
            .iter()
            .map(|i| [i[0] as u32, i[1] as u32, i[2] as u32])
            .collect(),
        Indices::U32(idx) => idx.as_chunks::<3>().0.to_vec(),
    };
    let c = Collider::trimesh(
        vertices
            .as_float3()
            .unwrap()
            .into_iter()
            .map(|v| Vec2::new(v[0], v[1]))
            .collect(),
        idx,
    );
    bsn! {
        Transform::from_scale(Vec3::ONE * 20.0).with_translation(Vec3::X * 300.0)
        Visibility
        DespawnOnExit<SpectreStates>(SpectreStates::Puzzle)
        Children[
            Mesh2d(asset_value(main_mesh))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
            c
            RigidBody::Static
            --
            Transform::from_translation(Vec3::new(-9.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::WHITE))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            --
            Transform::from_translation(Vec3::new(-8.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            --
            Transform::from_translation(Vec3::new(-7.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::WHITE))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            --
            Transform::from_translation(Vec3::new(-6.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            --
            Transform::from_translation(Vec3::new(-5.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::WHITE))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            --
            Transform::from_translation(Vec3::new(-4.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            --
            Transform::from_translation(Vec3::new(-3.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::WHITE))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            --
            Transform::from_translation(Vec3::new(-2.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            --
            Transform::from_translation(Vec3::new(0.5, -1.4, 0.0)).with_rotation(Quat::from_rotation_z(PI * -0.33))
            Mesh2d(asset_value(Rectangle::new(2.4, 0.1)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.1, 0.4, 0.7)))
            Collider::rectangle(2.4, 0.1)
            RigidBody::Static
            PredictorTrackGate {
                open_on: true
            }
            CollisionEventsEnabled
            --
            Transform::from_translation(Vec3::new(1.5, -1.4, 0.0)).with_rotation(Quat::from_rotation_z(PI * 0.33))
            Mesh2d(asset_value(Rectangle::new(2.4, 0.1)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.1, 0.4, 0.7)))
            Collider::rectangle(2.4, 0.1)
            RigidBody::Static
            PredictorTrackGate {
                open_on: false
            }
            CollisionEventsEnabled
            --
            Transform::from_translation(Vec3::new(1.0, -1.5, 0.0))
            // Mesh2d(asset_value(Rectangle::new(2.0, 2.0)))
            // MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.5, 0.4, 0.7)))
            Collider::rectangle(2.0, 2.0)
            RigidBody::Static
            Sensor
            CollisionEventsEnabled
            --
            Transform::from_translation(Vec3::new(3.0, -5.99, 0.0))
            // Mesh2d(asset_value(Rectangle::new(2.0, 2.0)))
            // MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.5, 0.4, 0.7)))
            Collider::rectangle(2.0, 2.0)
            RigidBody::Static
            Sensor
            CollisionEventsEnabled
        ]
    }
}
