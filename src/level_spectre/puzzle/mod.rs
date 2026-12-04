use avian2d::prelude::*;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::level_spectre::SpectreStates;
use crate::level_spectre::puzzle::predictor_scenes::{
    predictor_marble_input, predictor_marble_track, predictor_marble_track_mirror,
};

mod predictor_scenes;
mod puzzle_mesh;

pub struct PuzzlePlugin;

impl Plugin for PuzzlePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(SpectreStates::Puzzle), setup_puzzle)
            .add_systems(OnExit(SpectreStates::Puzzle), leave_puzzle)
            .add_observer(evaluate_if)
            .add_observer(evaluate_if_predicted);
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

#[derive(Event)]
struct EvaluateIf {
    result: bool,
}

#[derive(Event)]
struct EvaluateIfPredicted {
    result: bool,
}

#[derive(Component, FromTemplate)]
struct BranchPredictor {
    history: [bool; 3],
    next: u8,
}
impl BranchPredictor {
    fn register(&mut self, value: bool) {
        self.history[self.next as usize] = value;
        self.next += 1;
        self.next %= 3;
    }

    fn predict(&self) -> bool {
        let mut c = 0;
        for v in &self.history {
            c += (*v) as i32;
        }

        c >= 2
    }
}

#[derive(Component, FromTemplate)]
struct PredictorMarbleInput {
    value: u8,
}
#[derive(Component, FromTemplate)]
struct PredictorMarbleText;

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
struct PredictorTrackGateMirror {
    open_on: bool,
}

#[derive(Component, FromTemplate)]
struct PredictorMarble {
    value: u8,
}

#[derive(Component, FromTemplate)]
struct PredictorMarbleMirror {
    value: u8,
}

#[derive(Component, FromTemplate)]
struct MemorySlot {
    index: u8,
}

/// we spawn the marble on the predicted side and once that one moved to the end of one side, we open the correct gate
fn evaluate_if_collision(
    event: On<CollisionStart>,
    marble: Query<&PredictorMarble>,
    mut commands: Commands,
    mut branch_predictor: Single<&mut BranchPredictor>,
) {
    if let Ok(marble) = marble.get(event.collider2) {
        commands.spawn_scene(bsn! {
            Mesh2d(asset_value(Circle::new(10.0)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.3, 0.2, 0.1)))
            Collider::circle(10.0)
            RigidBody::Dynamic
            Transform::from_translation(Vec3::new(320.0, 0.0, 0.0))
            PredictorMarbleMirror{
                value: {marble.value}
            }
        });
        commands.trigger(EvaluateIfPredicted {
            result: branch_predictor.predict(),
        });
        branch_predictor.register(marble.value < 8);
        commands.delayed().secs(3.0).trigger(EvaluateIf {
            result: marble.value < 8,
        });
    }
}

fn evaluate_if_predicted(
    event: On<EvaluateIfPredicted>,
    mut gates: Query<(Entity, &PredictorTrackGateMirror, &mut Visibility), Without<MemorySlot>>,
    mut commands: Commands,
) {
    if event.result {
        if let Some(mut gate) = gates.iter_mut().find(|v| v.1.open_on) {
            *gate.2 = Visibility::Hidden;
            let _ = commands
                .get_entity(gate.0)
                .map(|mut v| {
                    v.insert(Sensor);
                })
                .map_err(|e| warn!(error =? e, "Error"));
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

fn evaluate_if(
    event: On<EvaluateIf>,
    mut gates: Query<(Entity, &PredictorTrackGate, &mut Visibility), Without<MemorySlot>>,
    mut commands: Commands,
) {
    if event.result {
        if let Some(mut gate) = gates.iter_mut().find(|v| v.1.open_on) {
            *gate.2 = Visibility::Hidden;
            let _ = commands
                .get_entity(gate.0)
                .map(|mut v| {
                    v.insert(Sensor);
                })
                .map_err(|e| warn!(error =? e, "Error"));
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

fn end_of_not_if_reched(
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

fn end_of_not_if_reched_mirror(
    _: On<CollisionStart>,
    marble: Single<(Entity, &PredictorMarbleMirror)>,
    mut gates: Query<(Entity, &PredictorTrackGateMirror, &mut Visibility), Without<MemorySlot>>,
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
    if let Ok(slot) = slots.get_mut(event.collider1) {
        if marble.1.value == slot.1.index {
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
    }
}

fn marble_reached_slot_mirror(
    event: On<CollisionStart>,
    mut slots: Query<(Entity, &MemorySlot, &mut Visibility), Without<PredictorTrackGate>>,
    marble: Single<(Entity, &PredictorMarbleMirror)>,
    mut commands: Commands,
    mut gates: Query<(Entity, &PredictorTrackGateMirror, &mut Visibility), Without<MemorySlot>>,
) {
    if let Ok(slot) = slots.get_mut(event.collider1) {
        if marble.1.value == slot.1.index || (slot.1.index > 7 && marble.1.value > 7) {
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
    }
}

#[derive(Component, FromTemplate)]
struct ProbeButton {
    _index: u8,
}

fn probe_marble_track() -> impl Scene {
    let element_width = px(20);
    bsn! {
        DespawnOnExit<SpectreStates>(SpectreStates::Puzzle)
        Node {
            position_type: PositionType::Absolute,
            bottom: px(150),
            left: px(40),
            width: px(200),
            height: px(60),
            flex_direction: FlexDirection::Column
        }
        PredictorMarbleInput
        Children[
            Node {
                flex_direction: FlexDirection::Row
                height: px(20),
                margin: {px(10).bottom()},
            }
            Children[
                @probe_button(element_width, 0)
                --
                @probe_button(element_width, 1)
                --
                @probe_button(element_width, 2)
                --
                @probe_button(element_width, 3)
                --
                @probe_button(element_width, 4)
                --
                @probe_button(element_width, 5)
                --
                @probe_button(element_width, 6)
                --
                @probe_button(element_width, 7)
                --
                @probe_button(element_width, 8)
                --
                @probe_button(element_width, 9)
                --
            ]
            --
            Node{
                flex_direction: FlexDirection::Row
                height: px(20),
            }
            Children[
                Node{
                    width: element_width,
                }
                Button
                ImageNode{color: Color::srgb(0.3, 0.2, 0.9)}
                on(spawn_marble)
            ]
        ]
    }
}

fn probe_button(width: Val, index: u8) -> impl Scene {
    bsn! {
    Node{
        width: width,
        justify_content: JustifyContent::Center
    }
    Children[
        Button
        Text(format!("{index}"))
        ProbeButton{
            _index: index
        }
        on(click_probe)
    ]
    }
}

fn click_probe(_event: On<Activate>) {}

fn secret_submit_input() -> impl Scene {
    bsn! {}
}
