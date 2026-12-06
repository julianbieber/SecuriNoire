import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0)
var screen_texture: texture_2d<f32>;
@group(0) @binding(1)
var texture_sampler: sampler;

struct FullScreenEffect {
    time: f32,
    _webgl2_padding: vec3<f32>,
}

@group(0) @binding(2)
var<uniform> settings: FullScreenEffect;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    return vec4f(0.0);
    if (in.uv.y * 2.0 > sin(settings.time)) && ((-in.uv.y+1.0) * 2.0 > sin(settings.time))  {
        return vec4<f32>(
                textureSample(screen_texture, texture_sampler, in.uv).r,
                textureSample(screen_texture, texture_sampler, in.uv).g,
                textureSample(screen_texture, texture_sampler, in.uv).b,
                1.0,
            );
    } else {
        return vec4f(0.0, 0.0, 0.0, 1.0);
    }
}
