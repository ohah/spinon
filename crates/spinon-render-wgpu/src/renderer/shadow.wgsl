// 상자의 그림자. 흐린 둥근 사각형의 진하기를 픽셀마다 적분해서 구한다.
// spinon-render의 RuntimeShadowBlur::coverage_at과 같은 식을 쓴다.

struct Shadow {
    // 왼쪽, 위, 오른쪽, 아래 끝. 단위는 픽셀이다.
    edges: vec4<f32>,
    // 왼쪽 위부터 시계 방향으로 놓은 반지름
    radii_x: vec4<f32>,
    radii_y: vec4<f32>,
    color: vec4<f32>,
    // 화면의 자리를 변환하기 전의 자리로 되돌리는 행렬과, 곱한 다음에 더할 거리
    back: vec4<f32>,
    base: vec2<f32>,
    // 가로와 세로로 잰 표준 편차. 0이면 흐리지 않는다.
    deviation: vec2<f32>,
    is_inset: f32,
    padding_0: f32,
    padding_1: f32,
    padding_2: f32,
};

@group(0) @binding(0) var<uniform> shadow: Shadow;

struct ShadowVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) coverage: f32,
};

@vertex
fn vs_shadow(@location(0) position: vec2<f32>, @location(1) coverage: f32) -> ShadowVertexOutput {
    var output: ShadowVertexOutput;
    output.position = vec4<f32>(position, 0.0, 1.0);
    output.coverage = coverage;
    return output;
}

const REACH: f32 = 3.0;
const NODES: vec4<f32> = vec4<f32>(0.18343464, 0.52553241, 0.79666648, 0.96028986);
const WEIGHTS: vec4<f32> = vec4<f32>(0.36268378, 0.31370665, 0.22238103, 0.10122854);

// 표준 정규 분포에서 값보다 작은 쪽의 비율
fn share_below(value: vec4<f32>) -> vec4<f32> {
    let x = abs(value) * 0.70710678;
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let series = (((1.061405429 * t - 1.453152027) * t + 1.421413741) * t - 0.284496736) * t + 0.254829592;
    let tail = 0.5 * series * t * exp(-x * x);
    return select(1.0 - tail, tail, value < vec4<f32>(0.0));
}

// 모서리가 있는 줄에서 곡선보다 바깥에 있는 만큼. 점은 모서리에서 안쪽으로 잰다.
fn outside_corner(point: vec2<f32>, radius: vec2<f32>) -> f32 {
    if radius.x <= 0.0 || radius.y <= 0.0 {
        return 0.0;
    }
    let reach = vec2<f32>(REACH, -REACH);
    let across = asin(clamp(1.0 - (point.x + reach) / radius.x, vec2<f32>(0.0), vec2<f32>(1.0)));
    let down = acos(clamp(1.0 - (point.y - reach) / radius.y, vec2<f32>(0.0), vec2<f32>(1.0)));
    let covered = radius.y * (1.0 - cos(across.x));
    let shares = share_below(vec4<f32>(covered - point.y, -point.y, 0.0, 0.0));
    var sum = shares.x - shares.y;
    // 곡선이 점보다 충분히 안쪽에 있는 줄은 적분하지 않는다.
    let start = max(across.x, down.x);
    let end = min(across.y, down.y);
    if start < end {
        let middle = 0.5 * (start + end);
        let half_width = 0.5 * (end - start);
        for (var side = -1.0; side < 2.0; side += 2.0) {
            let angle = middle + side * half_width * NODES;
            let sine = sin(angle);
            let offset = radius.y * (1.0 - cos(angle)) - point.y;
            let density = 0.39894228 * exp(-0.5 * offset * offset);
            let share = share_below(radius.x * (1.0 - sine) - point.x);
            sum += half_width * radius.y * dot(WEIGHTS, sine * density * share);
        }
    }
    return sum;
}

fn blurred(position: vec2<f32>) -> f32 {
    let edges = shadow.edges / shadow.deviation.xyxy;
    let radii_x = shadow.radii_x / shadow.deviation.x;
    let radii_y = shadow.radii_y / shadow.deviation.y;
    let local = shadow.back.xy * position.x + shadow.back.zw * position.y + shadow.base;
    let at = local / shadow.deviation;
    // 왼쪽, 위, 오른쪽, 아래 끝에서 안쪽으로 잰 거리
    let left = at.x - edges.x;
    let top = at.y - edges.y;
    let right = edges.z - at.x;
    let bottom = edges.w - at.y;
    let ends = share_below(vec4<f32>(-left, -top, -right, bottom));
    // 모서리를 뺀 곧은 부분의 위아래 끝. 왼쪽 변과 오른쪽 변의 차례로 놓는다.
    let straight = share_below(vec4<f32>(
        radii_y.x - top,
        bottom - radii_y.w,
        radii_y.y - top,
        bottom - radii_y.z,
    ));
    let outside_left = outside_corner(vec2<f32>(left, top), vec2<f32>(radii_x.x, radii_y.x))
        + outside_corner(vec2<f32>(left, bottom), vec2<f32>(radii_x.w, radii_y.w))
        + ends.x * (straight.y - straight.x);
    let outside_right = outside_corner(vec2<f32>(right, top), vec2<f32>(radii_x.y, radii_y.y))
        + outside_corner(vec2<f32>(right, bottom), vec2<f32>(radii_x.z, radii_y.z))
        + ends.z * (straight.w - straight.z);
    return clamp(ends.w - ends.y - outside_left - outside_right, 0.0, 1.0);
}

@fragment
fn fs_shadow(input: ShadowVertexOutput) -> @location(0) vec4<f32> {
    var share = input.coverage;
    if shadow.deviation.x > 0.0 {
        let inside = blurred(input.position.xy);
        share *= select(inside, 1.0 - inside, shadow.is_inset > 0.5);
    }
    return vec4<f32>(shadow.color.rgb, shadow.color.a * share);
}
