use std::time::Duration;

use bevy::prelude::*;

use crate::level_spectre::SpectreStates;

pub struct DialoguePlugin;

impl Plugin for DialoguePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(StoryDialgue::new())
            .add_systems(OnEnter(SpectreStates::Story), create_dialogue)
            .add_systems(
                FixedUpdate,
                update_text.run_if(in_state(SpectreStates::Story)),
            );
    }
}

#[derive(Component, FromTemplate)]
struct DialogueBoxMarker {
    current: usize,
    in_current: usize,
    timer: Timer,
}

impl DialogueBoxMarker {
    fn new() -> Self {
        Self {
            current: Default::default(),
            in_current: Default::default(),
            timer: Timer::new(Duration::from_millis(2400), TimerMode::Repeating),
        }
    }
}

fn create_dialogue(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        Node {
            position_type: PositionType::Absolute,
            bottom: px(120),
            width: percent(100),
            justify_content: JustifyContent::Center,
        }
        DespawnOnExit<SpectreStates>(SpectreStates::Story)
        Children [
            Text("")
            DialogueBoxMarker::new()
        ]
    });
}

fn update_text(
    mut text: Single<(&mut Text, &mut DialogueBoxMarker)>,
    story: Res<StoryDialgue>,
    time: Res<Time>,
) {
    let current = &story.blocks[text.1.current];
    text.0.0 = current
        .text
        .split(" ")
        .take(dbg!(text.1.in_current) + 1)
        .collect::<String>();
    dbg!(text.1.timer.duration());
    text.1.timer.tick(time.delta());
    if text.1.timer.just_finished() {
        text.1.timer.reset();
        text.1.in_current += 1;
    }
}

#[derive(Resource)]
struct StoryDialgue {
    blocks: Vec<StoryBlock>,
}

struct StoryBlock {
    who: &'static str,
    text: &'static str,
}

impl StoryDialgue {
    fn new() -> StoryDialgue {
        StoryDialgue {
            blocks: vec![
                StoryBlock {
                    who: "Caller",
                    text: "Hey, I know its late ... I still need you to take a look at something",
                },
                StoryBlock {
                    who: "Me",
                    text: "What is it and why can it not wait until tomorrow? It's like 4am.",
                },
            ],
        }
    }
}
