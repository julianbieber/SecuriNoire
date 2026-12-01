use std::time::Duration;

use bevy::{
    core_pipeline::fullscreen_material::FullscreenMaterial,
    prelude::*,
    render::{RenderApp, extract_component::ExtractComponent, render_resource::ShaderType},
};
#[derive(Component, ExtractComponent, Clone, Copy, ShaderType, Default)]
#[extract_app(RenderApp)]
#[require(BlinkState)]
pub struct BlinkEffect {
    pub open: f32,
    _webgl2_padding: Vec3,
}

#[derive(Component)]
pub struct BlinkState(Timer);

impl Default for BlinkState {
    fn default() -> Self {
        let mut t = Timer::new(Duration::from_millis(0), TimerMode::Once);
        t.finish();
        Self(t)
    }
}

#[derive(Event)]
pub struct BlinkEvent(Timer);

pub fn blink_events(event: On<BlinkEvent>, mut blink: Single<&mut BlinkState>) {
    if blink.0.is_finished() {
        blink.0 = event.0.clone();
    }
}

pub fn blink_effect(blink: Single<(&mut BlinkEffect, &mut BlinkState)>, time: Res<Time>) {
    let (mut blink, mut state) = blink.into_inner();
    state.0.tick(time.delta());
    if state.0.is_finished() {
        blink.open = 0.0;
    } else {
        blink.open = state.0.fraction_remaining();
    }
}

#[derive(Resource)]
pub struct BlinkTimer(pub Timer);

pub fn blink_regularily(mut commands: Commands, mut timer: ResMut<BlinkTimer>, time: Res<Time>) {
    timer.0.tick(time.delta());
    if timer.0.is_finished() {
        commands.trigger(BlinkEvent(Timer::new(
            Duration::from_millis(100),
            TimerMode::Once,
        )));
    }
}

impl FullscreenMaterial for BlinkEffect {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "spectre/shaders/blink.wesl".into()
    }
}
