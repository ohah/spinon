struct GroupOpacity {
    values: vec4<f32>,
    rows: array<vec4<f32>, 48>,
};

@group(0) @binding(0) var group_layer: texture_2d<f32>;
@group(0) @binding(1) var<uniform> group_opacity: GroupOpacity;

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> @builtin(position) vec4<f32> {
    let positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    return vec4<f32>(positions[vertex_index], 0.0, 1.0);
}

@fragment
fn fs_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(position.xy);
    var color = textureLoad(group_layer, pixel, 0);
    for (var i = 0u; i < u32(group_opacity.values.y); i++) {
        let base = i * 3u;
        let rgb = vec3<f32>(
            dot(group_opacity.rows[base], color),
            dot(group_opacity.rows[base + 1u], color),
            dot(group_opacity.rows[base + 2u], color),
        );
        color = vec4<f32>(clamp(rgb, vec3<f32>(0.), vec3<f32>(color.a)), color.a);
    }
    return color * group_opacity.values.x;
}
