use std::f32::consts::PI;

use avian2d::{
    collision::{
        collider::{Collider, Sensor},
        collision_events::CollisionEventsEnabled,
    },
    dynamics::rigid_body::RigidBody,
};
use bevy::ui_widgets::Button;
use bevy::{mesh::Indices, prelude::*};

use crate::level_spectre::{
    SpectreStates,
    puzzle::{
        BranchPredictor, MemorySlot, PredictorMarbleInput, PredictorMarbleText, PredictorTrackGate,
        PredictorTrackGateMirror, decrement_button, end_of_not_if_reched,
        end_of_not_if_reched_mirror, evaluate_if_collision, increment_button, marble_reached_slot,
        marble_reached_slot_mirror, puzzle_mesh::predictor_marble_track_mesh, spawn_marble,
    },
};

pub fn predictor_marble_input() -> impl Scene {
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

pub fn predictor_marble_track() -> impl Scene {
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
        BranchPredictor{
            history: {[false, false, false]}
        }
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
            on(evaluate_if_collision)
            --
            Transform::from_translation(Vec3::new(3.0, -5.99, 0.0))
            // Mesh2d(asset_value(Rectangle::new(2.0, 2.0)))
            // MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.5, 0.4, 0.7)))
            Collider::rectangle(2.0, 2.0)
            RigidBody::Static
            Sensor
            CollisionEventsEnabled
            on(end_of_not_if_reched)
        ]
    }
}

pub fn predictor_marble_track_mirror() -> impl Scene {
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
            MemorySlot{
                index: 0
            }
            CollisionEventsEnabled
            on(marble_reached_slot_mirror)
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
            on(marble_reached_slot_mirror)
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
            on(marble_reached_slot_mirror)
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
            on(marble_reached_slot_mirror)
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
            on(marble_reached_slot_mirror)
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
            on(marble_reached_slot_mirror)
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
            on(marble_reached_slot_mirror)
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
            on(marble_reached_slot_mirror)
            --
            Transform::from_translation(Vec3::new(-10.5, -9.5, 0.0))
            Mesh2d(asset_value(Rectangle::new(1.0, 1.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::BLACK))
            Collider::rectangle(1.0, 1.0)
            RigidBody::Static
            MemorySlot{
                index: 8 // catch all
            }
            CollisionEventsEnabled
            on(marble_reached_slot_mirror)
            --
            Transform::from_translation(Vec3::new(0.5, -1.4, 0.0)).with_rotation(Quat::from_rotation_z(PI * -0.33))
            Mesh2d(asset_value(Rectangle::new(2.4, 0.1)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.1, 0.4, 0.7)))
            Collider::rectangle(2.4, 0.1)
            RigidBody::Static
            PredictorTrackGateMirror {
                open_on: true
            }
            CollisionEventsEnabled
            --
            Transform::from_translation(Vec3::new(1.5, -1.4, 0.0)).with_rotation(Quat::from_rotation_z(PI * 0.33))
            Mesh2d(asset_value(Rectangle::new(2.4, 0.1)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.1, 0.4, 0.7)))
            Collider::rectangle(2.4, 0.1)
            RigidBody::Static
            PredictorTrackGateMirror {
                open_on: false
            }
            CollisionEventsEnabled
            --
            Transform::from_translation(Vec3::new(3.0, -5.99, 0.0))
            // Mesh2d(asset_value(Rectangle::new(2.0, 2.0)))
            // MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.5, 0.4, 0.7)))
            Collider::rectangle(2.0, 2.0)
            RigidBody::Static
            Sensor
            CollisionEventsEnabled
            on(end_of_not_if_reched_mirror)
        ]
    }
}
