struct ImageVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) source_uv: vec4<f32>,
    // 둥근 영역이 덮은 넓이의 비율
    @location(2) @interpolate(flat) coverage: f32,
};

struct ImageOutputEncoding {
    encode_srgb: u32,
    linear_encoded: u32,
    padding_1: u32,
    padding_2: u32,
};

@group(0) @binding(0) var image_texture: texture_2d<f32>;
@group(0) @binding(1) var image_sampler: sampler;
@group(0) @binding(2) var<uniform> image_output_encoding: ImageOutputEncoding;

@vertex
fn vs_image(
    @location(0) position: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) source_uv: vec4<f32>,
    @location(3) coverage: f32,
) -> ImageVertexOutput {
    var output: ImageVertexOutput;
    output.position = vec4<f32>(position, 0.0, 1.0);
    output.uv = uv;
    output.source_uv = source_uv;
    output.coverage = coverage;
    return output;
}

fn linear_to_srgb(channel: f32) -> f32 {
    if channel <= 0.0031308 {
        return channel * 12.92;
    }
    return 1.055 * pow(max(channel, 0.0), 1.0 / 2.4) - 0.055;
}

fn srgb_to_linear(channel: f32) -> f32 {
    if channel <= 0.04045 {
        return channel / 12.92;
    }
    return pow((channel + 0.055) / 1.055, 2.4);
}

fn round_ties_to_even(channel: f32) -> f32 {
    let lower = floor(channel);
    let fraction = channel - lower;
    if fraction < 0.5 {
        return lower;
    }
    if fraction > 0.5 {
        return lower + 1.0;
    }
    if lower - 2.0 * floor(lower / 2.0) == 0.0 {
        return lower;
    }
    return lower + 1.0;
}

// 원본의 투명한 픽셀에 남은 RGB가 이웃에 번지지 않도록 보간 전에 알파를 곱한다.
fn load_premultiplied(position: vec2<i32>) -> vec4<f32> {
    let color = round(textureLoad(image_texture, position, 0) * 255.0);
    return vec4<f32>(color.rgb * (color.a / 255.0), color.a);
}

fn sample_linear_encoded(uv: vec2<f32>, source_uv: vec4<f32>) -> vec4<f32> {
    let dimensions_u = textureDimensions(image_texture);
    let dimensions = vec2<f32>(dimensions_u);
    // 픽셀 중심을 0으로 두면 양 끝을 반 칸씩 안으로 옮긴 범위는 [시작, 끝 - 1]이다.
    // 한 칸보다 좁으면 Chrome과 같이 끝 쪽 경계를 우선한다. 원본 밖은 아래에서 제한한다.
    let first = source_uv.xy * dimensions;
    let last = source_uv.zw * dimensions - vec2<f32>(1.0);
    let texel_position = min(max(uv * dimensions - vec2<f32>(0.5), first), last);
    let base = vec2<i32>(floor(texel_position));
    let weight = fract(texel_position);
    let maximum = vec2<i32>(dimensions_u) - vec2<i32>(1, 1);
    let p00 = clamp(base, vec2<i32>(0, 0), maximum);
    let p10 = clamp(base + vec2<i32>(1, 0), vec2<i32>(0, 0), maximum);
    let p01 = clamp(base + vec2<i32>(0, 1), vec2<i32>(0, 0), maximum);
    let p11 = clamp(base + vec2<i32>(1, 1), vec2<i32>(0, 0), maximum);
    let c00 = load_premultiplied(p00);
    let c10 = load_premultiplied(p10);
    let c01 = load_premultiplied(p01);
    let c11 = load_premultiplied(p11);
    let interpolated = mix(
        mix(c00, c10, weight.x),
        mix(c01, c11, weight.x),
        weight.y,
    );
    let alpha = round_ties_to_even(interpolated.a);
    if alpha == 0.0 {
        return vec4<f32>(0.0);
    }
    // ALPHA_BLENDING이 출력 색에 알파를 곱한다. 보간한 색은 원래 비율로 되돌린다.
    // 낮은 알파에서 색이 0 또는 1로 쏠리지 않도록 반올림 전의 값으로 나눈다.
    let rgb = clamp(interpolated.rgb / (interpolated.a / 255.0), vec3<f32>(0.0), vec3<f32>(255.0));
    return vec4<f32>(
        round_ties_to_even(rgb.r),
        round_ties_to_even(rgb.g),
        round_ties_to_even(rgb.b),
        alpha,
    ) / 255.0;
}

fn image_color(input: ImageVertexOutput) -> vec4<f32> {
    if image_output_encoding.linear_encoded != 0u {
        let encoded = sample_linear_encoded(input.uv, input.source_uv);
        if image_output_encoding.encode_srgb != 0u {
            return encoded;
        }
        return vec4<f32>(
            srgb_to_linear(encoded.r),
            srgb_to_linear(encoded.g),
            srgb_to_linear(encoded.b),
            encoded.a,
        );
    }
    var sampled = textureSample(image_texture, image_sampler, input.uv);
    if image_output_encoding.encode_srgb != 0u {
        var encoded = vec3<f32>(
            linear_to_srgb(sampled.r),
            linear_to_srgb(sampled.g),
            linear_to_srgb(sampled.b),
        );
        if sampled.a > 0.0 && sampled.a < 1.0 {
            let quantized_premultiplied = round(encoded * sampled.a * 255.0) / 255.0;
            encoded = quantized_premultiplied / sampled.a;
        }
        return vec4<f32>(encoded, sampled.a);
    }
    return sampled;
}

@fragment
fn fs_image(input: ImageVertexOutput) -> @location(0) vec4<f32> {
    let color = image_color(input);
    return vec4<f32>(color.rgb, color.a * input.coverage);
}
