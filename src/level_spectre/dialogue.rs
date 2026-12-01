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
                (update_text, next_dialogue).run_if(in_state(SpectreStates::Story)),
            );
    }
}

#[derive(Component, FromTemplate)]
struct DialogueBoxMarker {
    current: usize,
    in_current: usize,
    timer: Timer,
}

#[derive(Component, FromTemplate)]
struct DialogueWhoMarker;

fn create_dialogue(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        Node {
            position_type: PositionType::Absolute,
            bottom: px(120),
            width: percent(80),
            justify_content: JustifyContent::Center,
        }
        DespawnOnExit<SpectreStates>(SpectreStates::Story)
        Children [
            Node{
                width: percent(25),
                margin: {percent(2).right()},
            }
            Text("")
            TextLayout { justify: Justify::Right }
            DialogueWhoMarker
            --
            Node{
                width: percent(70),
            }
            Text("")
            DialogueBoxMarker{
                timer: Timer::new(Duration::from_millis(100), TimerMode::Repeating)
            }

        ]
    });
}

fn next_dialogue(
    keys: Res<ButtonInput<KeyCode>>,
    mut text: Single<&mut DialogueBoxMarker>,
    story: Res<StoryDialgue>,
) {
    if keys.just_pressed(KeyCode::Enter) {
        text.current += 1;
        text.current = text.current.min(story.blocks.len() - 1);
        text.in_current = 0;
    }
}

fn update_text(
    mut text: Single<(&mut Text, &mut DialogueBoxMarker)>,
    mut who: Single<(&mut Text, &DialogueWhoMarker), Without<DialogueBoxMarker>>,
    story: Res<StoryDialgue>,
    time: Res<Time>,
    mut next: ResMut<NextState<SpectreStates>>,
) {
    let current = &story.blocks[text.1.current];
    let n = text.1.in_current;
    let end = current
        .text
        .match_indices(' ')
        .nth(n)
        .map_or(current.text.len(), |(i, _)| i);

    text.0.0.clear();
    text.0.0.push_str(&current.text[..end]);

    text.1.timer.tick(time.delta());
    if text.1.timer.just_finished() {
        text.1.timer.reset();
        text.1.in_current += 1;
    }

    who.0.0.clear();
    who.0.0.push_str(current.who);

    if end == current.text.len() && text.1.current == story.blocks.len() - 1 {
        next.set(SpectreStates::Puzzle);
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
