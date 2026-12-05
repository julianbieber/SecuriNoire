use std::time::Duration;

use bevy::prelude::*;

use crate::level_spectre::SpectreStates;

pub struct DialoguePlugin;

impl Plugin for DialoguePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(StoryDialgue::new())
            .add_systems(OnEnter(SpectreStates::Story), create_dialogue)
            .add_observer(update_text)
            .add_observer(on_line_finished);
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
    commands.trigger(NextWord);
}

fn on_line_finished(
    _: On<LineFinished>,
    mut text: Single<&mut DialogueBoxMarker>,
    story: Res<StoryDialgue>,
    mut next: ResMut<NextState<SpectreStates>>,
    mut commands: Commands,
) {
    if story.last_block(text.current) {
        next.set(SpectreStates::Puzzle);
    } else {
        commands.trigger(NextWord);
    }
    text.current += 1;
    text.current = text.current.min(story.blocks.len() - 1);
    text.in_current = 0;
}

#[derive(Event)]
struct NextWord;

fn update_text(
    _: On<NextWord>,
    mut text: Single<(&mut Text, &mut DialogueBoxMarker)>,
    mut who: Single<(&mut Text, &DialogueWhoMarker), Without<DialogueBoxMarker>>,
    story: Res<StoryDialgue>,
    mut commands: Commands,
) {
    let (who_current, content) = story.at(text.1.current, text.1.in_current);
    text.0.0.clear();
    text.0.0.push_str(content);

    who.0.0.clear();
    who.0.0.push_str(who_current);

    text.1.timer.reset();
    if story.finished_block(text.1.current, text.1.in_current) {
        commands.delayed().secs(1.0).trigger(LineFinished);
    } else {
        text.1.in_current += 1;
        commands.delayed().secs(0.1).trigger(NextWord);
    }
}

#[derive(Event)]
struct LineFinished;

#[derive(Resource)]
struct StoryDialgue {
    blocks: Vec<StoryBlock>,
}

impl StoryDialgue {
    fn at(&self, block: usize, word: usize) -> (&'static str, &'static str) {
        let block = block.min(self.blocks.len() - 1);
        let block = &self.blocks[block];
        let end = block
            .text
            .match_indices(' ')
            .nth(word)
            .map_or(block.text.len(), |(i, _)| i);

        (block.who, &block.text[..end])
    }

    fn finished_block(&self, block: usize, word: usize) -> bool {
        let block = block.min(self.blocks.len() - 1);
        let block = &self.blocks[block];
        block.text.match_indices(' ').nth(word).is_none()
    }

    fn last_block(&self, block: usize) -> bool {
        block >= self.blocks.len() - 1
    }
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
