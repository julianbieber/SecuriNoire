import bevy_ui_render::ui_vertex_output::UiVertexOutput;

@group(1) @binding(0) var<uniform> fill: f32;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4f {
    return vec4f(fill);
}
