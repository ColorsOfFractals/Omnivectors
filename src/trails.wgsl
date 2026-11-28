struct Feedback {
    decay: vec4<f32>,
};

@group(0) @binding(0)
var current_frame: texture_2d<f32>;

@group(0) @binding(1)
var previous_frame: texture_2d<f32>;

@group(0) @binding(2)
var<uniform> feedback: Feedback;

@vertex
fn vs_main(
    @builtin(vertex_index) index: u32
) -> @builtin(position) vec4<f32> {
    let positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0)
    );

    return vec4<f32>(positions[index], 0.0, 1.0);
}

@fragment
fn fs_main(
    @builtin(position) position: vec4<f32>
) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(position.xy);
    let current = textureLoad(current_frame, pixel, 0);
    let previous = textureLoad(previous_frame, pixel, 0);

    let color = max(
        current.rgb,
        previous.rgb * feedback.decay.x
    );

    return vec4<f32>(color, 1.0);
}

@fragment
fn fs_copy(
    @builtin(position) position: vec4<f32>
) -> @location(0) vec4<f32> {
    return textureLoad(
        current_frame,
        vec2<i32>(position.xy),
        0
    );
}