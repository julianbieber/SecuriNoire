use std::time::Duration;

use avian2d::prelude::*;
use bevy::core_pipeline::fullscreen_material::FullscreenMaterialPlugin;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::ui_widgets::{Activate, Button};
use bevy_rand::global::GlobalRng;
use bevy_rand::prelude::WyRand;
use rand_core::Rng;

use crate::level_spectre::SpectreStates;
use crate::level_spectre::puzzle::predictor_scenes::{
    predictor_marble_input, predictor_marble_track, predictor_marble_track_mirror,
};
use crate::level_spectre::puzzle::screenspace_effect::PuzzleEffect;

mod predictor_scenes;
mod puzzle_mesh;
mod screenspace_effect;

pub struct PuzzlePlugin;

impl Plugin for PuzzlePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(UiMaterialPlugin::<ProbeDisplayShader>::default())
            .add_plugins(FullscreenMaterialPlugin::<PuzzleEffect>::default())
            .add_systems(OnEnter(SpectreStates::Puzzle), setup_puzzle)
            .add_systems(OnExit(SpectreStates::Puzzle), leave_puzzle)
            .add_systems(
                Update,
                (sync_fills, update_puzzle_effect).run_if(in_state(SpectreStates::Puzzle)),
            )
            .add_observer(evaluate_if)
            .add_observer(evaluate_if_predicted);
    }
}

fn setup_puzzle(
    mut commands: Commands,
    mut gravity: ResMut<Gravity>,
    mut rng: Single<&mut WyRand, With<GlobalRng>>,
) {
    gravity.0 = Vec2::new(0.0, -100.0);
    commands.spawn((
        Camera2d::default(),
        DespawnOnExit(SpectreStates::Puzzle),
        PuzzleEffect::default(),
    ));
    commands.spawn_scene(secret(&mut rng));
    commands.spawn_scene(predictor_marble_input());
    commands.spawn_scene(predictor_marble_track());
    commands.spawn_scene(predictor_marble_track_mirror());
    commands.spawn_scene(probe_marble_track());
    commands.spawn_scene(secret_submit_input());
}

fn update_puzzle_effect(time: Res<Time>, mut effect: Single<&mut PuzzleEffect>) {
    effect.time = time.elapsed_secs();
}

fn leave_puzzle(mut gravity: ResMut<Gravity>) {
    gravity.0 = Gravity::default().0;
}

#[derive(Component, FromTemplate)]
struct Secret {
    value: [u8; 6],
}

#[derive(Component, FromTemplate)]
struct Cache {
    ring: [Option<u8>; 3],
    next: usize,
}

impl Cache {
    fn load(&mut self, i: u8) {
        self.ring[self.next] = Some(i);
        self.next += 1;
        self.next %= 3;
    }
    fn clear(&mut self) {
        self.ring = [None; 3];
        self.next = 0;
    }
    fn contains(&self, v: u8) -> bool {
        self.ring.contains(&Some(v))
    }
}

fn secret(rng: &mut WyRand) -> impl Scene {
    let mut secret = [0u8; 6];
    for s in &mut secret {
        *s = (rng.next_u32() as u8) % 10
    }
    bsn! {
        Secret{value: secret}
        DespawnOnExit::<SpectreStates>(SpectreStates::Puzzle)
        Cache
    }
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
    mut cache: Single<&mut Cache>,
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
            cache.load(marble.1.value);
        }
    }
}

fn marble_reached_slot_mirror(
    event: On<CollisionStart>,
    mut slots: Query<(Entity, &MemorySlot, &mut Visibility), Without<PredictorTrackGate>>,
    marble: Single<(Entity, &PredictorMarbleMirror)>,
    mut commands: Commands,
    mut gates: Query<(Entity, &PredictorTrackGateMirror, &mut Visibility), Without<MemorySlot>>,
    mut secret: Single<(&Secret, &mut Cache)>,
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
            if marble.1.value < 8 {
                secret.1.load(marble.1.value);
            } else {
                let index = marble.1.value - 8;
                let l = secret.0.value[index as usize];
                secret.1.load(l);
            }
        }
    }
}

#[derive(Component, FromTemplate)]
struct ProbeButton {
    index: u8,
}

fn probe_marble_track() -> impl Scene {
    let element_width = px(20);
    bsn! {
        DespawnOnExit<SpectreStates>(SpectreStates::Puzzle)
        Node {
            position_type: PositionType::Absolute,
            bottom: px(150),
            left: px(40),
            width: px(220),
            height: px(60),
            flex_direction: FlexDirection::Column
        }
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
                Node{
                    width: element_width,
                    justify_content: JustifyContent::Center
                }
                Children[
                    Button
                    Text(format!("c"))
                    on(|_: On<Activate>, mut cache: Single<&mut Cache>| cache.clear())
                ]
            ]
            --
            Node{
                flex_direction: FlexDirection::Row
                height: px(20),
            }
            Children[
                @probe_display(element_width, 0)
                --
                @probe_display(element_width, 1)
                --
                @probe_display(element_width, 2)
                --
                @probe_display(element_width, 3)
                --
                @probe_display(element_width, 4)
                --
                @probe_display(element_width, 5)
                --
                @probe_display(element_width, 6)
                --
                @probe_display(element_width, 7)
                --
                @probe_display(element_width, 8)
                --
                @probe_display(element_width, 9)
                --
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
                index: index
            }
            on(click_probe)
        ]
    }
}

#[derive(Component, FromTemplate)]
struct ProbeDisplay {
    index: u8,
    timer: Timer,
}

fn probe_display(width: Val, index: u8) -> impl Scene {
    bsn! {
        Node{
            width: width,
        }
        ProbeDisplay{
            index: index
        }
        MaterialNode<ProbeDisplayShader>(asset_value(ProbeDisplayShader{
            fill: 0.4
        }))
    }
}

#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
struct ProbeDisplayShader {
    #[uniform(0)]
    fill: f32,
}
impl UiMaterial for ProbeDisplayShader {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "spectre/shaders/probe.wesl".into()
    }
}

fn sync_fills(
    displays: Query<(&mut ProbeDisplay, &MaterialNode<ProbeDisplayShader>)>,
    mut materials: ResMut<Assets<ProbeDisplayShader>>,
    time: Res<Time>,
) {
    for (mut d, m) in displays {
        if d.timer.is_finished() {
            continue;
        }
        d.timer.tick(time.delta());
        if let Some(mut m) = materials.get_mut(m.id()) {
            m.fill = d.timer.fraction();
        }
    }
}

fn click_probe(
    event: On<Activate>,
    buttons: Query<&ProbeButton>,
    mut displays: Query<&mut ProbeDisplay>,
    secret: Single<(&Secret, &mut Cache)>,
) {
    let b = buttons.get(event.entity).unwrap();
    let mut d = displays.iter_mut().find(|v| v.index == b.index).unwrap();
    if secret.1.contains(d.index) {
        d.timer = Timer::new(Duration::from_secs(0), TimerMode::Once);
    } else {
        d.timer = Timer::new(Duration::from_secs(4), TimerMode::Once);
    }
    // secret.1.load(d.index);
}

#[derive(Component, FromTemplate)]
struct SecretInputBox {
    index: u8,
    value: u8,
}

#[derive(Component, FromTemplate)]
struct SecretInputIndex {
    index: u8,
}

fn secret_submit_input() -> impl Scene {
    let element_width = px(20);
    bsn! {
        DespawnOnExit<SpectreStates>(SpectreStates::Puzzle)
        Node {
            position_type: PositionType::Absolute,
            bottom: px(150),
            right: px(40),
            width: px(220),
            height: px(60),
            flex_direction: FlexDirection::Row
        }
        Children[
            @secret_digit(element_width, 0)
            --
            @secret_digit(element_width, 1)
            --
            @secret_digit(element_width, 2)
            --
            @secret_digit(element_width, 3)
            --
            @secret_digit(element_width, 4)
            --
            @secret_digit(element_width, 5)
            --
            Node {
                flex_direction: FlexDirection::Column
                width: element_width,
                justify_content: JustifyContent::Center
            }
            Children[
                Button
                Text("Submit")
                on(submit_secret)
            ]
        ]
    }
}

fn secret_digit(element_width: Val, index: u8) -> impl Scene {
    bsn! {
            Node {
                flex_direction: FlexDirection::Column
                height: px(60),
                width: element_width,
                margin: {px(10).right()},
            }
            Children[
                Button
                SecretInputIndex{
                    index
                }
                Text("+")
                on(increment_digit)
                --
                Text("0")
                SecretInputBox{
                    index,
                    value: 0
                }
                --
                Button
                SecretInputIndex{
                    index
                }
                Text("-")
                on(decrement_digit)
            ]
    }
}
fn increment_digit(
    event: On<Activate>,
    indices: Query<&SecretInputIndex>,
    mut boxes: Query<(&mut Text, &mut SecretInputBox)>,
) {
    let index = indices.get(event.entity).unwrap();
    let (mut text, mut value) = boxes.iter_mut().find(|v| v.1.index == index.index).unwrap();
    value.value += 1;
    value.value %= 10;
    let value = value.value;

    text.0 = format!("{value}");
}

fn decrement_digit(
    event: On<Activate>,
    indices: Query<&SecretInputIndex>,
    mut boxes: Query<(&mut Text, &mut SecretInputBox)>,
) {
    let index = indices.get(event.entity).unwrap();
    let (mut text, mut value) = boxes.iter_mut().find(|v| v.1.index == index.index).unwrap();
    if value.value > 0 {
        value.value -= 1;
        value.value %= 10;
    } else {
        value.value = 9;
    }
    let value = value.value;

    text.0 = format!("{value}");
}

fn submit_secret(
    _: On<Activate>,
    values: Query<&SecretInputBox>,
    secret: Single<&Secret>,
    mut next: ResMut<NextState<SpectreStates>>,
) {
    let mut values: Vec<_> = values.iter().collect();
    values.sort_unstable_by_key(|v| v.index);
    let mut matching = true;
    for (v, s) in values.iter().zip(secret.value.iter()) {
        if v.value != *s {
            matching = false;
            break;
        }
    }
    if matching {
        next.set(SpectreStates::Finish);
    }
}
