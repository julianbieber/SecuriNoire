import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
};

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io::{VertexOutput, FragmentOutput},
    deferred::functions::deferred_output,
};
@else
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct WindowMaterial{
    time: f32,
    @if(SIXTEEN_BYTE_ALIGNMENT)
    _webgl2_padding_8b: u32,
    @if(SIXTEEN_BYTE_ALIGNMENT)
    _webgl2_padding_12b: u32,
    @if(SIXTEEN_BYTE_ALIGNMENT)
    _webgl2_padding_16b: u32,
}


@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> window_material: WindowMaterial;

fn sd_chamfer_box(p_o: vec2f, b: vec2f, chamfer: f32) -> f32 {
    var p = abs(p_o) - b;
    if p.y > p.x {
        p = p.yx;
    }     
    p.y += chamfer;
    let k = 1.0 - sqrt(2.0);
    if p.y < 0.0 && p.y + p.x * k < 0.0 {
        return p.x;
    }
    if p.x < p.y {
        return (p.x + p.y) * sqrt(0.5);
    }
    return length(p);
}

fn window(uv: vec2f) -> bool {
    var p = ((uv - 0.5) * 2.0).yx;
    let d1 = sd_chamfer_box(p.yx + vec2f(0.21, 0.21), vec2f(0.2), 0.03);
    let d2 = sd_chamfer_box(p.yx - vec2f(0.21, -0.21), vec2f(0.2), 0.03);
    let d3 = sd_chamfer_box(p.yx - vec2f(0.21, 0.21), vec2f(0.2), 0.03);
    let d4 = sd_chamfer_box(p.yx + vec2f(0.21, -0.21), vec2f(0.2), 0.03);

    var m = min(min(min(d1, d2), d3), d4);

    if m < 0.0 {
        return true;
    } else {
        return false;
    }
}

fn hash(p: vec2f) -> f32 {
    let s = dot(fract(sin((p+vec2f(12.3213, 123.1232))*21331.123123)), fract(sin((p+vec2f(3242.321378768, 3.123283268))*81371.1231238)));
    return s;
}

fn gyroid(p: vec2f) -> f32 {
    return dot(sin(p), p.yx);
}

fn repeated(p: vec2f, s: vec2f) -> vec2f {
    return p - s*round(p/s);
    
}

fn droplet(uv: vec2f) -> bool {
    var p = ((uv - 0.5) * 2.0);
    p += gyroid(uv*3.0);
    var repeated_p = repeated(p+vec2f(0.0, window_material.time*0.1), vec2f(0.05, 0.1)+hash(uv.yx)*0.2); 

    if length(repeated_p) - 0.01 < 0.01 {
        return true;
    } else {
        return false;
    }
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    // generate a PbrInput struct from the StandardMaterial bindings
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let in_window =window(in.uv);
    if in_window {
        pbr_input.material.base_color = vec4f(0.1, 0.1, 0.1, 1.0);
        if droplet(in.uv) {
            pbr_input.material.base_color = vec4f(0.5, 0.7,0.8,1.0);
        }
    }

    // alpha discard
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );

    var out: FragmentOutput;
@if(PREPASS_PIPELINE) {
    // in deferred mode we can't modify anything after that, as lighting is run in a separate fullscreen shader.
    out = deferred_output(in, pbr_input);
} @else {
    // apply lighting
    out.color = apply_pbr_lighting(pbr_input);

    out.color = main_pass_post_lighting_processing(pbr_input, out.color);

}
    if in_window {
        out.color.w = 0.9;
        
    }

    return out;
}
