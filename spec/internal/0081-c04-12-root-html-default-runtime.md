# 0081 · C04.12 기본 root HTML runtime 렌더링

**계약 버전:** `0.1.0-draft` · 출시 전 숫자 버전 고정<br>
**상태:** 일반 root HTML GPU runtime의 제한된 블록·Flex·인라인 텍스트 및 초기 page-scale mapping slice 구현 중 · C04.12/C15/C16/C19 미완료 · 공개 API 아님

## 목적과 경계

`RuntimeSession::new_runtime_gpu_with_root_html(source)`와 `spinon_runtime_gpu_host_new_with_root_html()`은 앱이 전달한 HTML bytes를 기존 HTML5 parser로 한 번 파싱하고, 그 document를 V8 session의 `HostDocument`, Stylo cascade, Taffy layout, Parley shaping/raster와 WGPU `RuntimeRenderSnapshot`에 연결한다. 별도의 fixture DOM이나 tag/id/text를 선택하는 paint route를 만들지 않는다. 앱 예제의 C04.12 launch argument는 같은 일반 host 생성자의 데모 진입점이다.

이 계약은 첫 제품 경로의 지원 subset과 실패 원자성을 고정한다. 일반 browser compatibility, 전체 C04.12 문서 환경, C15/C16 텍스트, C19 색/painter 지원 완료를 뜻하지 않는다.

## 입력과 환경

- C ABI 입력은 NUL 종료가 필요 없는 UTF-8 bytes이며 최대 길이는 1,048,576 bytes다. malformed UTF-8, 빈/과대 입력, HTML parse/session 생성 실패는 host 생성 실패로 반환한다. source는 호출 중 읽히며 parsed document가 입력 buffer 수명에 의존하지 않는다.
- root element는 HTML namespace의 `html`이어야 하며 HostDocument의 generation/document/render-tree revision이 cascade, layout, raster, scene key와 일치해야 한다.
- viewport와 device scale factor는 runtime environment API로 전달한다. Android/iOS 데모는 `320×240 CSS px`를 사용하고, OS light/dark scheme 변경 때 환경 revision과 계산 scene을 갱신한다. 캡처한 화면은 meta viewport, meta color-scheme, CSS `color-scheme` 및 `prefers-color-scheme` cascade를 같은 parsed source에서 확인한다.
- `<meta name="viewport">`에서 얻은 layout viewport와 visual viewport를 분리해 유지한다. 이 기본 root HTML GPU host는 환경 snapshot의 `device_scale_factor`와 초기 `page_scale`을 environment revision에 묶어 root HTML render scene에 적용한다. scene revision이 snapshot과 다르거나 mapping이 없으면 scene publish를 거부한다. CSS layout, media query, scene CSS viewport와 hit-test frame은 CSS px로 남는다.
- 화면 text는 Parley/Fontique Android system-font 또는 Apple CoreText backend를 사용한다. 테스트 fixture의 Ahem/Noto payload를 기본 artifact로 복사하지 않는다. 실제 선택 family와 glyph metrics는 대상 OS/font database에 따라 달라진다.

## 지원 subset

- visible namespace는 HTML만 허용한다. visible `display:block` element는 기존 Block/paint profile을 사용한다. `display:none` subtree는 layout/paint에서 제외한다. visible inline element allowlist는 `span`, `strong`, `b`, `em`, `i`다.
- block-owned direct text와 nested inline run은 실제 HostDocument source order, UTF-16 source ranges, computed style, Taffy available width, Parley shaping과 glyph raster snapshot을 따른다.
- computed `font-family`, positive `font-size`, numeric `font-weight`, `font-style: normal|italic|oblique`, `line-height: normal|<positive px>`를 사용한다. `normal` line height는 선택된 font metrics를 사용한다.
- paragraph flow subset은 `white-space` normal/nowrap/pre-line에 해당하는 computed collapse/wrap 조합, `word-break: normal|break-all`, `direction: ltr|rtl`, `line-break: auto|normal|strict`, `text-align:start`, `overflow-wrap:normal`, `text-transform:none`, `writing-mode:horizontal-tb`, zero/normal letter-spacing·word-spacing·text-indent다. `line-break:auto`는 현재 Parley adapter가 제공하는 고정 strict 정책으로 매핑한다.
- text color는 gamut mapping 후 encoded 8-bit sRGB에 정확히 놓여야 한다. display, text style/color, layout frame, font lookup, glyph raster, source mapping 또는 revision 검증이 실패하면 부분 render scene을 게시하지 않는다.

### 기본 HTML의 Flex 배치

일반 블록 안의 `display:flex`는 기존 문서에서 계산한 속성을 Taffy로 전달한다. 예를 들어 다음 두 자식의 너비는 각각 100px와 120px이 된다. 문단의 소유자는 두 번째 항목이다.

```html
<div style="display:flex;width:228px;gap:8px">
  <div style="flex:0 0 100px"></div>
  <div style="flex:1 1 0px"><span>Flex</span></div>
</div>
```

- 가로·세로 중첩, 가로 역방향, 줄바꿈, `gap`, `flex`의 확대·축소·기준 크기, `align-items`, `align-self`, `align-content`, `justify-content`의 제한된 조합을 배치한다. 컨테이너의 단색 실선과 패딩을 반영한다. `order`는 항목의 배치·그리기 순서에 적용하며 원본 DOM 순서를 유지한다.
- 컨테이너에 직접 쓴 글자와 보이는 요소를 순서대로 배치한다. 보존 공백, 세로 쓰기, Grid의 직접 항목인 Flex, Grid 항목의 0이 아닌 `order`도 이 경로에서 지원하지 않는다.
- [화면과 배치 기준](evidence/root-html-flex/README.md)은 정해진 항목의 좌표, 색, 그리기 순서와 지점별 대상을 확인한다. 정렬 값 전체와 양방향 텍스트 배치, 일반적인 Grid 조합은 이 범위에 포함하지 않는다.

### Flex 항목의 문단 정렬

일반 블록 항목 안에 여러 줄이 있을 때 `align-items:baseline`은 첫 줄, `align-items:last baseline`은 마지막 줄을 맞춘다. 항목마다 `align-self`로 다르게 지정할 수 있다. [문단의 기준선 계산과 오류](0053-c10-3-4-flex-baseline.md) 및 [시스템 글꼴로 렌더링한 화면](evidence/flex-text-baseline/README.md)을 참고한다. [중첩된 일반 블록의 문단](evidence/flex-block-baseline/README.md)도 실제 첫 줄과 마지막 줄을 사용한다.

일반 블록 안에 Flex가 있으면 안쪽의 첫 줄과 마지막 줄도 부모의 정렬 기준이 된다. 줄이 없는 일반 Flex는 건너뛴다. Grid를 거치는 기준선과 RTL 전파는 지원하지 않는다. [예제와 오류](0053-c10-3-4-flex-baseline.md) · [두 플랫폼의 비교 화면](evidence/flex-nested-baseline/README.md)

### 컨테이너에 직접 쓴 글자

```html
<div style="display:flex;gap:12px;align-items:baseline">
  내역<span style="font-size:24px">3</span>건
</div>
```

이 예제에서는 ‘내역’, 숫자 요소, ‘건’이 각각 한 항목이다. 글자는 컨테이너의 글꼴, 줄 높이와 색을 이어받고 숫자는 자신의 스타일을 사용한다.

- 가로 쓰기에서 `white-space:normal`과 `nowrap`을 지원한다. 접히는 공백만 있는 구간은 항목과 간격을 만들지 않는다. 줄바꿈 없는 공백(U+00A0)은 항목으로 남는다. `display:none` 요소는 구간을 나누지 않는다. 공백을 보존하는 Flex 컨테이너는 기존처럼 `unsupported_root_html_default_render_style`로 거부한다.
- 연속 텍스트의 첫 유효 노드가 익명 항목의 배치와 그리기 ID다. 전체 텍스트 출처는 문단에 보존한다. DOM에 감싸는 요소가 추가되지 않는다. 익명 항목은 `order:0`, `flex:0 1 auto`로 형제들과 함께 배치한다. 같은 순위에서는 소스 순서를 유지한다.
- `RuntimeRenderBox::anonymous_text`는 배경이 없는 항목을 만든다. `anonymous_text_owner()`는 컨테이너 ID를 반환하며 일반 상자에서는 `None`이다. 입력이 글자 영역에 맞으면 `hit_test_css_point`는 컨테이너를 반환한다. 컨테이너의 잘림을 글자와 입력에 함께 적용한다. 소유 상자가 앞에 없거나 소유자 자체가 익명 항목인 장면은 `TextOwnerMissing`으로 거부한다.
- [Chrome 비교와 모바일 화면](evidence/flex-anonymous-text/README.md)에서 가로 행을 확인했다. 기기별 기본 글꼴 폭과 줄바꿈 위치는 다를 수 있다. Grid의 직접 텍스트는 기존의 별도 제한을 따른다.

### 일반 블록의 실선

기본 HTML의 `display:block` 상자는 배치한 테두리 상자 안에 배경을 그리고 네 변을 그린다. 예를 들어 `<div style="border:4px solid #244878;border-width:4px 8px 12px 16px;padding:8px">내용</div>`의 직접 문단은 상자 왼쪽에서 24px, 위에서 12px 안쪽에 놓인다. 블록 사이에 끼어 있는 글자는 배치된 조각의 좌표를 유지한다.

- `border`와 너비·모양·색의 물리 방향 속성에 대해 Stylo가 계산한 `solid`, `currentColor`, 완전 투명 또는 8비트 불투명 sRGB를 사용한다. `none`과 `hidden`의 사용 너비는 0이다. 투명한 실선은 공간을 차지한다.
- 양의 너비가 있는 인라인 테두리, 서로 맞닿는 두 변의 다른 색, 점선·부분 투명 색·기본값이 아닌 테두리 이미지는 지원하지 않는다. 지원 범위를 벗어나면 해당 문서의 새 장면을 게시하지 않는다. 기존 Grid 컨테이너와 항목의 별도 입력 제한은 유지한다.
- [Chrome과 Android·iOS 화면 비교](evidence/root-html-block-borders/README.md)는 축에 맞춘 정수 CSS px 상자와 지정된 내부 색 표본을 다룬다. 소수 너비, 둥근 모서리, 자손이 테두리 밖으로 넘칠 때의 잘림은 이 비교 범위에서 제외한다.

## 실패 경계와 비지원

visible foreign namespace·form/control/media/canvas/SVG 요소, inline allowlist 밖의 visible inline tag, unsupported display/property/color, 비유한 frame, source-range/glyph 불일치는 구체 node/property/stage 오류로 거부한다. 넓은 text 지원을 위해 값을 조용히 바꾸지 않는다.

이 slice는 JavaScript/script 실행, CSSOM, 외부 stylesheet·font fetch, `@font-face`, 임의 font 다운로드, 모든 Unicode fallback, 모든 line breaking/line-height 표현식, text selection/caret/accessibility, inline decoration·ruby·vertical writing, full Block/Flex/Grid 조합, wide-gamut paint, pinch/scroll input mapping, full WPT/Chromium conformance를 제공하지 않는다. Android API 37 AVD/SwiftShader와 iOS 26.2 Simulator Metal drawable 결과는 실기기·hardware GPU·iOS compositor 제출 이후 픽셀 증거가 아니다.

### 기본 root HTML 초기 page scale

- 이 host만 `RootHtmlEnvironmentSnapshot`의 `environment_revision`, `device_scale_factor`, 초기 `page_scale`으로 `RuntimePageScaleTransform`을 만든다. 물리 투영 scale은 `DPR × page_scale`이며 곱셈이 유한한 양수가 아니면 실패한다.
- environment 갱신을 시작할 때 이전 Canvas/page-scale mapping을 비우고, 새 snapshot 검증과 Canvas resolve가 끝난 뒤 mapping을 보관한다. layout 결과 scene의 environment revision이 mapping과 같을 때, image/glyph attachment 이후 publication 전에 transform을 한 번 적용한다. revision 불일치·mapping 누락·중복 transform·overflow는 새 scene publication을 거부한다.
- transform 없는 JavaScript-only GPU host 및 다른 renderer scene은 기존 동작을 유지한다. CSS layout/media-query viewport, `RuntimeRenderSnapshot` CSS frame, hit-test 좌표, Canvas clear와 physical surface size는 변하지 않는다. scene paint geometry만 CSS 원점 기준으로 scale 되고 surface edge에서 clip된다. pointer/touch coordinate mapping, visual viewport 이동, pinch/pan/scroll zoom과 text rerasterization은 포함하지 않는다.
- Android API 37 ARM64 AVD와 iPhone 17 Pro Max/iOS 26.2 Simulator의 default, scale 0.5, scale 2, fixed width 500 화면·pixel bounds·environment log는 [실행 기록](./evidence/c04-12-root-html-page-scale-runtime-2026-10-20/simulator-pixel-analysis.md)에 둔다. iOS 첫 surface 구성에서 이전 environment 요청이 stale(-12)로 취소된 로그와 그 뒤 성공한 최신 draw를 함께 보존한다.

## 실행 근거

[Android/iOS Simulator light/dark 화면, 실행 log, build 환경과 hash](./evidence/c04-12-root-html-default-rendering-2026-10-19/README.md) · [제품 기본/fixture-test artifact 경계](./evidence/c04-12-root-html-default-rendering-2026-10-19/artifact-boundary.txt) · [Chrome 155 사전 기준](./evidence/c04-12-root-html-default-rendering-precomparison-2026-10-18/README.md) · [구현 계획](../../plan/c04-12-root-html-default-rendering.md)

## 기본 앱 launch와 Canvas clear

- 인수 없는 Android/iOS 기본 launch는 `examples/bootstrap/index.html`과 `root-app.js`를 같은 root HTML GPU host에서 사용한다. script의 `data-runtime=ready`, 최초 environment/layout/render 성공 뒤 scene을 게시한다. HTML bytes나 script marker가 없는 부분 화면은 성공 장면으로 보고하지 않는다.
- 기본 host는 `set_root_html_environment()`의 반환 environment snapshot을 `resolve_root_html_canvas_for_environment()`에 넘겨 같은 environment revision의 computed `html`/`body` background 또는 scheme fallback을 구한다. 이 경로는 environment revision을 다시 증가시키지 않는다. root canvas 선택 실패는 새 scene을 게시하지 않고 environment operation 오류로 끝난다.
- `RuntimeGpuHost::draw()`는 선택한 불투명 sRGB RGBA8을 `RuntimeRenderer::draw_if_with_srgb_clear_color()`에 전달한다. `Unorm` surface에는 encoded sRGB channel을, sRGB format에는 대응 linear channel을 전달한다. no-scene·normal paint·opacity compositor 경로가 같은 clear color를 공유한다. 다른 GPU host는 기존 opaque black clear를 유지한다.
- CSS body background가 root canvas로 전파되어 app content GPU surface 전체에 보인다. 이것은 body element box가 전체 viewport로 커진다는 뜻이 아니며 status/navigation UI palette나 safe-area CSS를 바꾸지 않는다. Android API 37 ARM64 AVD 및 iPhone 17 Pro/iOS 26.2 Simulator의 light/dark 캡처는 content-edge sRGB 표본이 Chrome 155 기준과 같음을 확인했다. compositor 이후 pixel은 검사하지 않았다. [기본 app launch 캡처·로그·archive 대조](./evidence/c04-12-default-app-launch-2026-10-19/README.md) · [구현 계획](../../plan/c04-12-default-app-launch.md)
