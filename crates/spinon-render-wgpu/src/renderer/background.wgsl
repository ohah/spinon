// 상자의 배경에 놓은 그러데이션과 PNG. 픽셀마다 층을 모두 합친 색을 구한다.
// spinon-render의 RuntimeBackgroundPaint::color_at과 같은 식을 쓴다.

// 층과 색을 차례로 담은 값
@group(0) @binding(0) var values: texture_2d<f32>;

struct Settings {
    // 표면이 선형으로 바꾼 색을 받으면 1
    is_linear: f32,
    padding: vec3<f32>,
};

@group(0) @binding(1) var<uniform> settings: Settings;

struct BackgroundVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) coverage: f32,
    @location(1) @interpolate(flat) offset: vec2<f32>,
    @location(2) @interpolate(flat) fills: vec2<u32>,
};

@vertex
fn vs_background(
    @location(0) position: vec2<f32>,
    @location(1) coverage: f32,
    @location(2) offset: vec2<f32>,
    @location(3) fills: vec2<u32>,
) -> BackgroundVertexOutput {
    var output: BackgroundVertexOutput;
    output.position = vec4<f32>(position, 0.0, 1.0);
    output.coverage = coverage;
    output.offset = offset;
    output.fills = fills;
    return output;
}

const FILL_VALUES: u32 = 9u;
// 값 하나에 담은 픽셀의 수. 성분마다 세 픽셀의 비율을 256진수로 담는다.
const INK_PIXELS: u32 = 12u;
const TURN: f32 = 6.2831853;
// 경계에 정확히 놓인 점이 계산의 오차로 다른 쪽에 놓이지 않게 하는 차이
const TIE: f32 = 0.00001;

fn value_at(index: u32) -> vec4<f32> {
    let width = textureDimensions(values).x;
    return textureLoad(values, vec2<u32>(index % width, index / width), 0);
}

struct Gradient {
    field: vec4<f32>,
    kind: f32,
    repeats: f32,
    first_stop: u32,
    stop_count: u32,
};

fn wrapped(value: f32, period: f32) -> f32 {
    return value - floor(value / period) * period;
}

// 한 점이 그러데이션의 어디에 놓이는지
fn place(gradient: Gradient, point: vec2<f32>) -> f32 {
    let field = gradient.field;
    if gradient.kind < 0.5 {
        return field.x * point.x + field.y * point.y + field.z;
    }
    if gradient.kind < 1.5 {
        return length((point - field.xy) * field.zw);
    }
    let arm = point - field.xy;
    let turn = atan2(arm.x, -arm.y) / TURN;
    // 시작하는 각도에 정확히 놓인 점은 한 바퀴를 돈 끝으로 본다.
    let part = wrapped(turn - field.z, 1.0);
    return select(part, part + 1.0, part < TIE);
}

// 불투명도를 곱한 색
fn gradient_color(gradient: Gradient, point: vec2<f32>) -> vec4<f32> {
    let last = gradient.stop_count - 1u;
    let first_offset = value_at(gradient.first_stop).x;
    let last_offset = value_at(gradient.first_stop + 2u * last).x;
    var at = place(gradient, point);
    if gradient.repeats > 0.5 {
        let span = last_offset - first_offset;
        let part = wrapped(at - first_offset, span);
        at = first_offset + select(part, 0.0, span - part < TIE);
    }
    if at >= last_offset {
        return value_at(gradient.first_stop + 2u * last + 1u);
    }
    if at < first_offset {
        return value_at(gradient.first_stop + 1u);
    }
    // 점의 바로 앞에 있는 색을 반씩 줄여 찾는다.
    var low = 0u;
    var high = last;
    while high - low > 1u {
        let middle = (low + high) / 2u;
        if value_at(gradient.first_stop + 2u * middle).x <= at {
            low = middle;
        } else {
            high = middle;
        }
    }
    let start = value_at(gradient.first_stop + 2u * low).x;
    let end = value_at(gradient.first_stop + 2u * high).x;
    let before = value_at(gradient.first_stop + 2u * low + 1u);
    let after = value_at(gradient.first_stop + 2u * high + 1u);
    return mix(before, after, clamp((at - start) / (end - start), 0.0, 1.0));
}

// 한 축에서 픽셀에 섞을 이웃한 두 칸
struct Samples {
    // 그림의 시작에서 잰 자리
    at: vec2<f32>,
    weight: vec2<f32>,
    // 그림이 칸을 덮은 비율
    covered: vec2<f32>,
};

fn samples(tile: vec4<f32>, filled: f32, point: f32) -> Samples {
    let center = point - tile.x;
    if tile.y == 0.0 {
        return Samples(vec2<f32>(center), vec2<f32>(1.0, 0.0), vec2<f32>(1.0));
    }
    let at = center * tile.z - 0.5;
    let near = floor(at);
    let share = at - near;
    let cells = vec2<f32>(wrapped(near, tile.y), wrapped(near + 1.0, tile.y));
    let covered = clamp(vec2<f32>(filled) - cells, vec2<f32>(0.0), vec2<f32>(1.0));
    // 그림이 일부만 덮은 칸은 그림의 끝에 있는 색으로 칠한다.
    let inside = min(cells + 0.5, vec2<f32>(filled));
    return Samples(inside * tile.w, vec2<f32>(1.0 - share, share), covered);
}

// 그림이 칸을 덮은 비율. 적게 덮인 쪽을 따르고, 두 축이 모두 반보다 적게 덮이면 모서리를 팔각형처럼 깎는다.
fn corner_coverage(across: f32, down: f32) -> f32 {
    let cut = 0.41421356 * max(0.5 - max(across, down), 0.0);
    return max(min(across, down) - cut, 0.0);
}

// 층을 오려 낸 글이 픽셀을 덮은 비율. 너비가 0이면 오려 내지 않는다.
fn ink_coverage(first: u32, pixel: vec2<f32>) -> f32 {
    let mask = value_at(first + 6u);
    if mask.w < 0.5 {
        return 1.0;
    }
    let size = vec2<f32>(mask.w, value_at(first + 5u).z);
    let at = pixel - mask.xy;
    if any(at < vec2<f32>(0.0)) || any(at >= size) {
        return 0.0;
    }
    let index = u32(at.y) * u32(mask.w) + u32(at.x);
    return packed_byte(u32(mask.z), index);
}

fn packed_byte(first: u32, index: u32) -> f32 {
    let part = index % INK_PIXELS;
    let packed = u32(value_at(first + index / INK_PIXELS)[part / 3u]);
    return f32((packed >> (8u * (part % 3u))) & 255u) / 255.0;
}

// 픽셀의 가운데가 그림에서 놓이는 자리. 돌리거나 기울인 층이면 변환하기 전의 자리로 되돌린다.
fn local_point(first: u32, pixel: vec2<f32>) -> vec2<f32> {
    let center = pixel + 0.5;
    let base = value_at(first + 8u);
    if base.z < 0.5 {
        return center;
    }
    let back = value_at(first + 7u);
    return back.xy * center.x + back.zw * center.y + base.xy;
}

// RGBA8의 원본 픽셀에서 불투명도를 먼저 곱하고 이웃 네 점을 섞는다.
fn png_pixel(first: u32, width: u32, pos: vec2<u32>) -> vec4<f32> {
    let i = (pos.y * width + pos.x) * 4u;
    let a = packed_byte(first, i + 3u);
    let rgb = vec3<f32>(packed_byte(first, i), packed_byte(first, i + 1u), packed_byte(first, i + 2u));
    return vec4<f32>(rgb * a, a);
}

fn image_color(layer: Gradient, at: vec2<f32>, base: u32) -> vec4<f32> {
    if layer.kind < 2.5 {
        return gradient_color(layer, at);
    }
    let far = layer.field.xy - 1.0;
    var pos = at * layer.field.zw - 0.5;
    let across = value_at(base + 1u);
    let down = value_at(base + 2u);
    if across.y == 0.0 && down.y == 0.0 {
        // 한 장을 자른 경우 잘린 원본 안으로 보간 범위를 좁힌다.
        let area = value_at(base);
        let origin = vec2<f32>(across.x, down.x);
        let lo = max((area.xy - origin) * layer.field.zw, vec2<f32>(0.0));
        let hi = min((area.zw - origin) * layer.field.zw, layer.field.xy) - 1.0;
        let mid = (lo + hi) * 0.5;
        pos = clamp(pos, min(lo, mid), max(hi, mid));
    }
    let texel = clamp(pos, vec2<f32>(0.0), far);
    let p = vec2<u32>(texel);
    let q = vec2<u32>(min(floor(texel) + 1.0, far));
    let first = layer.first_stop;
    let width = u32(layer.field.x);
    let part = fract(texel);
    let top = mix(png_pixel(first, width, p), png_pixel(first, width, vec2<u32>(q.x,p.y)), part.x);
    let bottom = mix(png_pixel(first, width, vec2<u32>(p.x,q.y)), png_pixel(first, width,q), part.x);
    return mix(top, bottom, part.y);
}

fn fill_color(first: u32, pixel: vec2<f32>) -> vec4<f32> {
    let area = value_at(first);
    let shown = clamp(min(pixel + 1.0, area.zw) - max(pixel, area.xy), vec2<f32>(0.0), vec2<f32>(1.0));
    let covered = shown.x * shown.y * ink_coverage(first, pixel);
    if covered <= 0.0 {
        return vec4<f32>(0.0);
    }
    let kinds = value_at(first + 3u);
    let stops = value_at(first + 5u);
    let gradient = Gradient(
        value_at(first + 4u),
        kinds.z,
        kinds.w,
        u32(stops.x),
        u32(stops.y),
    );
    let point = local_point(first, pixel);
    let across = samples(value_at(first + 1u), kinds.x, point.x);
    let down = samples(value_at(first + 2u), kinds.y, point.y);
    var color = vec4<f32>(0.0);
    for (var row = 0u; row < 2u; row += 1u) {
        for (var column = 0u; column < 2u; column += 1u) {
            let inside = corner_coverage(across.covered[column], down.covered[row]);
            let weight = across.weight[column] * down.weight[row] * inside;
            if weight > 0.0 {
                let at = vec2<f32>(across.at[column], down.at[row]);
                color += image_color(gradient, at, first) * weight;
            }
        }
    }
    return color * covered;
}

fn to_linear(encoded: vec3<f32>) -> vec3<f32> {
    let low = encoded / 12.92;
    let high = pow((encoded + 0.055) / 1.055, vec3<f32>(2.4));
    return select(high, low, encoded <= vec3<f32>(0.04045));
}

@fragment
fn fs_background(input: BackgroundVertexOutput) -> @location(0) vec4<f32> {
    let pixel = floor(input.position.xy) + input.offset;
    var color = vec4<f32>(0.0);
    for (var index = 0u; index < input.fills.y; index += 1u) {
        let over = fill_color(input.fills.x + index * FILL_VALUES, pixel);
        color = color * (1.0 - over.a) + over;
    }
    if color.a <= 0.0 {
        return vec4<f32>(0.0);
    }
    var straight = clamp(color.rgb / color.a, vec3<f32>(0.0), vec3<f32>(1.0));
    if settings.is_linear > 0.5 {
        straight = to_linear(straight);
    }
    return vec4<f32>(straight, color.a * input.coverage);
}
