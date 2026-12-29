# 내부 인터페이스 0009 · 레이아웃 엔진

**버전:** `0.1.0` · **상태:** 구현 초안 · **구현:** `crates/spinon-layout` · **대상:** Rust 코어 내부

이 문서는 코어 트리와 레이아웃 계산기 사이의 입력·출력 계약을 정합니다. 앱 작성자용 CSS 지원이나 공개 API를 선언하지 않습니다.

## 책임과 연결

- `spinon-core::Tree`가 노드 ID, 태그, 자식 순서와 구조 revision을 소유합니다.
- `LayoutInput::from_tree`는 그 트리와 호출자가 제공한 계산 스타일 맵을 읽어 불변 스냅샷을 만듭니다. 코어 트리를 다시 만들지 않으며 자식 순서를 보존합니다.
- 모든 트리 노드에 스타일이 하나씩 있어야 합니다. 누락 스타일과 트리에 없는 노드의 추가 스타일은 `from_tree`가 오류로 반환합니다. 길이 값·루트 크기·수동 구성 입력의 그래프는 `LayoutEngine::compute`에서 검증합니다.
- `LayoutInput::from_host_document`는 `HostDocumentSnapshot`에서 지정한 HostRoot 직속 요소 하위 트리와 호출자가 제공한 계산 스타일 맵을 읽어 같은 입력 노드 형식으로 투영합니다. 요소의 자식 순서를 보존하며 코어 문서를 복제하거나 다시 만들지 않습니다.
- HostDocument 입력의 선택 하위 트리에 텍스트 노드가 있으면 입력 전체를 `UnsupportedTextNode`로 거부합니다. 텍스트를 무시하거나 요소의 자식 순서를 바꾸지 않습니다. 스타일 누락과 선택한 하위 트리 밖 스타일은 각각 `MissingStyle`, `UnknownStyleNode`로 반환합니다.
- `LayoutInputRevision`은 입력 출처를 구분합니다. `Tree` 입력은 구조 `Revision`을, HostDocument 입력은 `DocumentGeneration`·`DocumentRevision`·`RenderTreeRevision`을 보존하고 여기에 `StyleRevision`·`EnvironmentRevision`을 덧붙입니다. Replaced-element measurement를 사용하는 계산은 별도의 `IntrinsicSizeRevision`도 출력 stamp에 보존합니다.
- 문서 구조·속성·상태는 `spinon-core::HostDocument`의 문서/표시 revision 소유입니다. stylesheet 목록·순서·내용, UA/style profile 같은 DOM 문서 바깥 스타일 입력은 스타일 입력 소유자가 `StyleRevision`으로 식별합니다. 한 문서의 모든 surface는 하나의 스타일 입력 sequence를 공유하며 surface별 다른 viewport 효과는 environment 입력으로 구분합니다. DOM 안의 변경은 문서 revision으로 추적하고 같은 원인을 `StyleRevision`에 중복 반영하지 않습니다. 현재 코어는 이 소유권 경계만 제공하며 stylesheet 내용과 revision이 일치하는지 자동 검증하지 않으므로 입력 소유자가 유효 입력이 바뀔 때 반드시 revision을 올려야 합니다.
- viewport와 레이아웃 계산에 전달하는 플랫폼 환경 snapshot은 플랫폼 환경 소유자가 `EnvironmentRevision`으로 식별합니다. 현재 연결된 `CssViewport` 값은 CSS px 너비·높이와 device scale factor뿐입니다. 이후 환경 값이 실제 계산 입력이 되면 같은 불변 snapshot과 revision에 포함합니다. 런타임 소유자가 아직 없어 값을 자동으로 묶거나 비교하지 않으며, revision을 넘기는 호출부가 내용 변경을 정확히 반영해야 합니다.
- `spinon-layout`은 revision 번호를 발급하거나 증가시키지 않습니다. 각 입력 소유자는 최초 상태 0에서 시작하고 입력 상태가 바뀔 때만 `checked_next()` 결과를 공개합니다. `u64`가 소진되면 증가·공개를 실패 처리하며 wrap이나 번호 재사용을 허용하지 않습니다. 비교는 같은 `DocumentGeneration` 안에서만 의미가 있습니다. 한 문서의 여러 surface가 동시에 존재할 수 있으므로 환경 revision은 surface별 별도 카운터가 아니라 문서 세대 전체의 단일 단조 증가 sequence입니다. surface 재생성만으로 revision을 초기화하지 않습니다. Surface 식별·수명은 별도 `SurfaceGeneration` 계약이 연결될 때 추가합니다.
- `LayoutEngine`은 엔진과 무관한 내부 경계이며 현재 구현은 `TaffyLayoutEngine`입니다. Taffy 타입은 이 크레이트 밖으로 노출하지 않습니다.
- C04.2 `spinon-style-to-layout`은 `spinon-style` computed-style profile을 검증하고 `LayoutStyle`로 변환한 뒤 이 크레이트에 전달합니다. `spinon-layout`은 CSS 문법·cascade를 참조하지 않습니다.

```rust
let input = LayoutInput::from_tree(
    &tree,
    viewport,
    &computed_styles,
    style_revision,
    environment_revision,
)?;
let output = TaffyLayoutEngine.compute(&input)?;
assert_eq!(output.revision, input.revision());
```

HTML image intrinsic metadata는 generic `LayoutInput`에 DOM 태그나 resource state를 추가하지 않고 별도의 immutable snapshot 인자로 전달합니다. 중복 노드 ID를 잃지 않도록 snapshot constructor는 iterator를 받아 중복을 오류로 돌려줍니다. `source`는 같은 `LayoutInput` source여야 합니다. 자연 너비·높이·ratio는 각각 선택할 수 있으며, 존재하는 값은 양수·유한이어야 합니다. 두 natural axis와 별도 ratio가 함께 있으면 ratio는 너비/높이와 일치해야 합니다. 성공했지만 세 metadata가 모두 없는 entry는 아직 로드되지 않았거나 실패해 entry가 없는 상태와 다릅니다.

```rust
let measurements = LayoutIntrinsicSizeSnapshot::new(
    input.source_revision(),
    intrinsic_size_revision,
    [(image_id, LayoutIntrinsicSize::new(24.0, 16.0))],
)?;
let output = TaffyLayoutEngine.compute_with_intrinsic_size_snapshot(&input, &measurements)?;
assert_eq!(output.revision.intrinsic_size(), measurements.revision());
```

기본 HTML과 분리된 기존 `spinon-style-to-layout`의 snapshot overload는 선택 HostDocument 하위 트리에서 HTML namespace `img`만 허용하고 보이는 이미지의 auto 축에 metadata entry를 요구합니다. 부분 auto 축은 natural/preferred ratio와 min/max로 계산하고, 성공 metadata가 비어 있으면 `300×150` 기본 객체 크기를 사용합니다. natural ratio min/max는 CSS 2.2의 10개 constraint violation 조합으로 계산하며 numeric `aspect-ratio`는 `box-sizing` 기준 상자에 ratio를 적용합니다. Flex의 자식 측정 경계에도 지정 축, ratio transfer, min/max 결과를 전달해 natural auto-axis 크기가 최종 used size로 오인되지 않게 합니다. ratio만 있는 auto/auto intrinsic contribution, `aspect-ratio:auto <ratio>`, authored `aspect-ratio`와 min/max 조합, percentage/calc width·height·min/max·padding은 거부합니다. 고정 크기 이미지는 자연 metadata가 있어도 크기 결과에 사용하지 않습니다. `display:none` 또는 숨겨진 조상 아래에 있는 이미지는 측정을 요구하지 않습니다. layout leaf에는 Taffy `item_is_replaced`와 custom used-size 결과를 함께 전달해 Taffy의 상이한 ratio 보정이 계산 결과를 덮지 않게 합니다.

기본 HTML 앱의 정적 PNG에는 [별도 이미지 입력](#기본-html-이미지의-크기-제한)을 사용합니다. U05.1의 고정 PNG decoder는 제한된 fixture 입력이며, C14.1/C14.2 opt-in 앱 fixture는 고정 PNG를 snapshot 경로에 전달해 Chrome oracle과 비교합니다. 이 fixture route는 제품 network/decode/cache, 비동기 replacement, 재계산 scheduling 또는 제품 앱 runtime 연결을 구현하지 않습니다. [C14.2 양 플랫폼 실행·기본/opt-in 경계](evidence/c14-2-live-v8-runtime-2026-10-16/README.md)를 참고하세요.

HostDocument 입력은 `HostDocumentSnapshot`, 해당 snapshot에 속한 HostRoot 직속 요소 handle, 같은 요소 하위 트리의 스타일 맵을 받습니다. HostDocument 원본의 generation·node ID·자식 순서·revision은 그대로 유지합니다. 이 변환은 CSS cascade 결과를 만들지 않으며 `LayoutStyle`은 여전히 호출자가 전달합니다.

```rust
let snapshot = document.snapshot();
let input = LayoutInput::from_host_document(
    &snapshot,
    root,
    viewport,
    &layout_styles,
    style_revision,
    environment_revision,
)?;
let output = TaffyLayoutEngine.compute(&input)?;
assert_eq!(output.revision, input.revision());
```

예시의 `root`는 `snapshot`에서 유효한 HostRoot 직속 요소 handle이며 선택한 subtree에는 텍스트 노드가 없습니다.

## 입력 계약 `0.1.0`

한 계산 입력은 루트 ID, 양수·유한 viewport, `LayoutInputRevision`, 모든 요소 노드의 스타일을 포함합니다. revision은 source·style·environment와 measurement revision을 보존하며, measurement revision의 기본값은 초기값입니다. intrinsic snapshot overload는 별도 snapshot revision으로 output stamp를 갱신합니다. 루트의 고정 너비·높이는 viewport와 정확히 같아야 합니다. viewport와 스타일 값은 같은 좌표 단위를 사용합니다. 이 계약은 CSS px을 Android dp나 iOS point로 변환하지 않습니다.

현재 `LayoutStyle`은 다음 typed value를 표현합니다. 허용되는 CSS 조합은 `spinon-style-to-layout` preflight가 별도로 제한합니다.

| 필드 | 현재 동작 |
| --- | --- |
| `display` | `flex`, `block`, `flow-root`, 제한 `grid`, `none`. `block`은 기본 block formatting 동등성을 뜻하지 않음 |
| `box_sizing` | `border-box`, `content-box` |
| `width`, `height`, `flex_basis` | `Auto`, 음수가 아닌 유한 고정 길이, percentage, calc handle. `min-content`, `max-content`, `fit-content`는 HTML `img`의 C14.3 제한 profile에서만 허용 |
| `flex_direction` | `row`, `column` |
| `direction` | `ltr`, `rtl` |
| `margin` | 네 방향의 유한한 길이. 음수 허용 |
| `padding` | 네 방향의 음수가 아닌 유한 길이 |
| `gap` | `row`, `column` gap. 음수가 아닌 유한 길이 |
| `flex_grow`, `flex_shrink` | 0 이상 유한 값 |
| 기본값 | `display:flex`, `align-items:stretch`, `flex-wrap:nowrap`, `flex-shrink:0`, `box-sizing:border-box` |

C14.3 내부 candidate는 보이는 연결 HTML namespace `img` leaf의 intrinsic snapshot에서 자연 content size·ratio를 읽는다. `min-content`/`max-content`는 자연 content contribution을 사용하며 `fit-content` keyword는 intrinsic contribution과 available space 및 min/max constraint를 결합한다. image 자신의 border-box sizing에서는 자연 content size에 padding/border를 더하고, explicit border-box length/percentage에는 edge를 한 번 뺀다. 이 구별은 Chrome 155 `border-box-min-content` 대조에 고정되어 있다. 일반 Block, definite 단일 줄 Flex item, definite fixed-track Grid item에서 percentage width/height만 허용한다. cyclic percentage는 `min-content` Block parent 하나와 직접 자식 `img { width: <percentage>; height:auto }` 형태로 한정한다. `fit-content(<length-percentage>)`와 다른 intrinsic keyword 배치는 `UnsupportedIntrinsicSizing`으로 실패하며 `auto`/0으로 대체하지 않는다. 상세 14-case oracle, simulator runtime과 기본/opt-in artifact 경계는 [C14.3 실행 근거](evidence/c14-3-image-intrinsic-contributions-runtime-2026-10-16/README.md)에 둔다.

입력에는 중복 ID, 없는 자식, 중복 자식, 복수 부모, 루트의 부모, 고립 노드와 순환을 허용하지 않습니다. `LayoutInput` 필드는 외부에서 바꿀 수 없고 `from_tree` 또는 `from_host_document`가 코어 snapshot을 투영합니다. 엔진은 Taffy에 전달하기 전에 연결 그래프와 계산 스타일을 검증합니다.

### 기본 HTML 텍스트의 내재 너비

- [기본 HTML의 문단](0081-c04-12-root-html-default-runtime.md#텍스트와-버튼의-내재-너비)이 있고 직접 텍스트 또는 [인라인 요소를 포함한 문단](0081-c04-12-root-html-default-runtime.md#인라인-문단의-내재-너비)을 가진 보이는 블록에 적용합니다. 글자 크기가 다른 구간을 반영하고 숨긴 자식은 제외합니다. 내재 크기 검사에서 부모가 블록 또는 Flex인지 확인합니다. 이미지와 Grid가 쓰는 별도 조건은 유지합니다.
- 가용 너비가 정해진 문단의 `fit-content`는 최소 너비와 가용 너비 중 큰 값에서 최대 너비를 넘지 않도록 정합니다. 최소·최대 크기 제약에는 `box-sizing`에 따라 안쪽 여백과 테두리를 반영합니다. 최종 콘텐츠 너비로 다시 조판해 줄 수와 높이를 계산합니다. 가장 긴 줄의 실제 길이를 문단 전체 너비로 쓰지 않습니다.
- Flex 기초 크기 측정 시 교차축의 정렬에 따른 늘림은 크기가 자동인 항목에 적용합니다. 주축에서 너비가 이미 정해진 경우에는 그 값으로 줄을 나눕니다. [브라우저 좌표와 모바일 화면](evidence/text-intrinsic-width/README.md)을 함께 확인합니다.

### 기본 HTML 텍스트의 내재 높이

- 내용을 측정할 수 있는 보이는 블록에 [텍스트 높이 키워드](0081-c04-12-root-html-default-runtime.md#문단과-버튼의-내재-높이)를 허용합니다. 레이아웃 계산까지 높이 키워드를 보존합니다. 일반 블록 부모의 자동 너비 버튼에는 기존 내용 맞춤 규칙을 적용합니다.
- 가로쓰기에서 최종 콘텐츠 너비로 조판한 줄 상자가 높이의 기준입니다. 안쪽 여백과 테두리를 한 번 더하고 `box-sizing`에 맞춰 최소·최대 제한을 적용합니다. 상자가 제한된 경우에도 텍스트의 줄 수와 각 줄의 길이를 별도로 유지합니다.
- 세로 Flex에서는 할당 높이가 문단보다 작아도 기본 최소 높이가 수축을 막을 수 있습니다. [비교 입력](evidence/text-intrinsic-height/README.md)의 세 줄 문단은 42px 부모 안에서 84px를 유지하고, `min-height:0`을 지정하면 42px로 줄어듭니다.

### 기본 HTML 블록의 내재 크기

- [블록과 이미지를 담은 상자](0081-c04-12-root-html-default-runtime.md#블록과-이미지를-담은-상자의-내재-크기)는 먼저 자식의 최소·최대 너비로 자신의 너비를 정합니다. 그 너비를 기준으로 자식의 백분율을 다시 해석한 뒤 줄과 높이를 계산합니다. 블록의 `fit-content`는 최대 너비가 남은 폭에 들어가면 최대 너비를, 아니면 최소 너비와 남은 폭 중 큰 값을 사용합니다.
- 세로 Flex에서는 `min-content`와 `max-content` 너비를 구한 다음 높이를 측정합니다. 이 너비는 부모보다 넓을 수 있고 늘림 정렬로 바뀌지 않습니다. 최소·최대 너비 제한과 안쪽 여백, 테두리를 함께 반영합니다.
- 블록 안 이미지의 최소 너비를 구할 때 부모 너비를 모르면 백분율로 정한 너비와 최대 너비를 0에서 계산합니다. 최대 너비를 구할 때는 백분율 너비를 자동 크기로 다루고 백분율 최대 너비를 적용하지 않습니다. 레이아웃이 축의 크기를 이미 정했으면 CSS 백분율을 다시 해석하지 않습니다. [규격의 이미지 최소 너비 규칙](https://www.w3.org/TR/css-sizing-3/#replaced-percentage-min-contribution)과 [비교 결과](evidence/block-intrinsic-size/README.md)를 참고합니다.
- 내용을 확인하는 단계에서 자체 크기를 가진 입력 요소와 매체 요소를 찾으면 `UnsupportedIntrinsicSizing`을 반환합니다. 근삿값이나 이전 화면으로 대신하지 않습니다.

### 버튼 내용의 정렬

- 기본 HTML의 `button`이 블록이면 `spinon-style-to-layout`이 넘침을 막는 가운데 정렬(`align-content:safe center`)을 레이아웃 입력에 넣습니다. [HTML 규격](https://html.spec.whatwg.org/multipage/rendering.html#form-controls)은 이 정렬을 브라우저 기본 스타일로 정의하지만, Chrome 159의 계산값은 `normal`이고 다른 값을 지정해도 버튼 내용은 가운데에 있습니다. Spinon도 계산값을 바꾸지 않고 배치에서만 처리합니다. [버튼 계약](0081-c04-12-root-html-default-runtime.md#버튼-내용의-세로-가운데-정렬)에서 적용 범위를 확인할 수 있습니다.
- 블록 배치는 자식 묶음과 첫·마지막 기준선을 함께 옮깁니다. 내용이 정렬되는 블록에 직접 텍스트만 있으면 그 문단을 익명 자식으로 배치합니다. 이때 텍스트 결과는 `text_layouts`가 아니라 블록이 섞인 문단처럼 `text_flow_layouts`에 있고, 조각의 좌표는 버튼의 테두리 상자를 기준으로 합니다.

### 넘친 내용과 크기

- [기본 문서의 clip](0081-c04-12-root-html-default-runtime.md#스크롤하지-않고-자르기)은 Taffy의 Clip으로 전달합니다. clip과 visible만 있는 상자는 글자와 자식의 범위를 합친 뒤, 잘린 축의 바깥 범위만 자기 테두리 위치로 되돌립니다. 스크롤 범위와 달리 실제 그림·입력은 패딩 상자까지입니다.

- 기본 HTML 화면의 `overflow` 값을 레이아웃 입력에 넣습니다. Taffy는 `hidden`인 Flex 항목의 자동 최소 크기를 0으로 두고, 상자 밖에 있는 기준선을 상자의 가장자리로 옮깁니다. `hidden`인 블록과 자식의 여백은 겹치지 않습니다.
- `overflow_applies_to_viewport`는 화면에 적용되는 `html`과 `body`의 값을 가려냅니다. 이 요소는 레이아웃에서 `visible`로 계산합니다. [CSS Overflow 규격의 전파 규칙](https://drafts.csswg.org/css-overflow-3/#overflow-propagation)을 따르며, 그리기 단계도 같은 함수를 사용합니다.
- 바깥 크기를 내용으로 정할 때 가로 Flex는 숨기는 항목의 내용 너비를 사용합니다. 늘어나지 않는 항목은 `flex-basis`를 넘지 않고, 줄어들지 않는 항목은 그보다 작아지지 않습니다. 세로 Flex에서는 `flex-basis`에 최소·최대 높이를 적용합니다.
- 문단보다 낮은 상자는 오류가 아닙니다. `text_layouts`와 `text_flow_layouts`에는 줄 전체가 그대로 있고, 상자의 높이는 `frames`에서 따로 읽습니다. 안쪽 여백이 상자보다 넓으면 문단은 너비 0에서 줄을 나눕니다.
- 그리기 단계의 `RootHtmlOverflowClips`는 요소마다 조상이 상자를 자르는 범위와, 자신까지 포함해 내용을 자르는 범위를 구합니다. [낮은 상자와 숨기는 내용](0081-c04-12-root-html-default-runtime.md#낮은-상자와-숨기는-내용)에서 지원 범위를 확인할 수 있습니다.

### Flex 컨테이너의 크기와 줄

- [Flex 컨테이너의 크기와 줄](0081-c04-12-root-html-default-runtime.md#flex-컨테이너의-크기와-줄)은 vendored Taffy에서 계산합니다. 규격과 다른 Chrome 159의 결과가 있으면 Chrome을 따릅니다. [Taffy 수정 목록](../../vendor/taffy/PATCHES.md)에 규칙별로 정리했습니다.
- 컨테이너의 최소·최대 너비를 구할 때는 항목마다 내용 너비, `flex-basis`와 최소·최대 너비로 기여하는 값을 정합니다. 줄을 나눈 세로 Flex는 줄마다 가장 넓은 항목을 찾아 더합니다. 기준선을 맞추느라 넓어진 폭은 여기에 포함하지 않습니다.
- 줄을 나눈 세로 Flex는 컨테이너의 너비로 항목의 높이를 먼저 재고 줄을 나눕니다. 그 뒤 늘어나지 않는 자동 너비 항목을 줄의 너비로 다시 맞춥니다. 기준선 그룹에는 다시 맞추기 전의 너비를 씁니다.
- 레이아웃은 항목이 놓인 줄의 번호를 저장합니다. 항목이 넘치거나 음수 여백으로 겹치면 좌표만으로 줄을 구분할 수 없기 때문입니다. 기준선을 부모에게 전달할 때 이 번호로 첫 줄과 마지막 줄을 찾습니다.
- `calc(20px + 28px)`처럼 백분율이 없는 계산식은 `spinon-style-to-layout`이 고정 길이로 바꿔 넘깁니다. 내재 크기를 구할 때도 지정한 길이로 다룹니다.
- 이미지의 `flex-basis`를 내용으로 정할 때는 같은 축의 최소·최대 크기를 빼고 계산합니다. 반대 축의 제한은 비율을 거쳐 반영합니다.
- 자동 높이 블록의 아래쪽 여백은 마지막 자식의 여백과 겹칩니다. 최소·최대 높이 때문에 높이가 내용과 1/64 CSS px 이상 달라지면 겹치지 않습니다. 최소·최대 높이로 정한 높이는 자식의 백분율 높이를 계산하는 기준이 되지 않습니다.

### 자동 여백과 백분율 여백

- [블록 자식의 자동 여백](0081-c04-12-root-html-default-runtime.md#자동-여백과-백분율-여백)은 기본 HTML 화면에서도 `spinon-style-to-layout`이 `auto` 그대로 넘기고 Taffy가 남은 너비를 나눕니다.
- 부모가 블록, Flex나 일반 Grid이면 여백과 안쪽 여백의 백분율에 정해진 기준 너비가 없어도 됩니다. 너비를 재는 동안에는 백분율을 0으로 계산하고, 최종 배치에서 부모의 너비로 다시 계산합니다. `calc()`에 더한 길이는 두 단계에 모두 들어갑니다.
- 고정 픽스처 프로필의 Grid 항목과 절대 위치 상자는 기준 너비를 모르면 `IndefinitePercentageBasis`를 반환합니다.
- 백분율 안쪽 여백은 너비를 소수로 만듭니다. 문단을 잰 너비와 최종 너비의 차이가 1/64 CSS px보다 작으면 같은 너비로 보고 잰 결과를 사용합니다. 차이가 그 이상이면 전처럼 `TextLayoutWidthMismatch`를 반환합니다.
- 이미지는 부모의 너비로 안쪽 여백을 px로 바꾼 뒤 크기와 비율을 계산합니다.

### 기본 HTML의 Grid

- 기본 HTML의 모든 Grid는 `GridPlacementMode::Css`를 씁니다. `spinon-style-to-layout`이 트랙 목록, 줄 이름, 영역, 자동 배치 값을 계산값 그대로 옮기고 vendored Taffy가 배치와 크기를 정합니다. [표시 규칙](0081-c04-12-root-html-default-runtime.md#기본-html의-grid-배치)은 만드는 사람을 위한 문서에 있습니다. 나머지 `GridPlacementMode`와 트랙 추적 기록은 고정 픽스처만 사용합니다.
- 열을 먼저 정하고 행을 정합니다. 최소와 최대가 같은 길이인 행만 열을 정할 때 이미 높이를 압니다. 높이에 따라 너비가 달라지는 항목이 있으면 열과 행을 한 번 더 계산합니다. 규격과 다른 Chrome 159의 결과가 있으면 Chrome을 따릅니다. [Taffy 수정 목록](../../vendor/taffy/PATCHES.md)에 규칙별로 정리했습니다.
- 엔진에 넘기기 전에 문서 흐름에서 빠진 항목이 없는지, 한 축의 줄이 10,000개를 넘지 않는지 검사합니다. 자동 반복이 있으면 반복 횟수가 정해진 뒤에 줄의 수를 다시 셉니다. 한도를 넘으면 `GridTrackLimitExceeded`, 빠진 항목이 있으면 `UnsupportedGridPositionedItem`을 반환합니다.
- 크기를 잰 결과는 상자마다 저장해 다시 씁니다. 크기를 재는 방식이나 부모의 크기가 다르면 다른 결과로 취급합니다. 같은 상자를 깊이 겹쳐도 계산 횟수는 깊이에 비례합니다. 비율이 있는 Grid를 서로 겹치면 단계마다 두세 배로 늘어나며 Chrome 159도 같습니다.
- 재귀하는 함수는 자식을 배치하는 동안 필요한 값만 스택에 둡니다. 개발 빌드에서도 자동 크기 Grid 1,024단계를 8 MiB 스택에서 배치합니다.

### 기본 HTML 상자의 비율

- `LayoutStyle.preferred_ratio`는 이미지가 아닌 상자의 비율입니다. 비율이 적용되는 상자가 내용 상자인지 `is_content_box`로 구분합니다. 이미지의 비율은 계속 `aspect_ratio`에 있습니다. 0 이하이거나 유한하지 않은 비율이면 `InvalidStyle`을 반환합니다.
- 너비가 정해지면 높이를, 높이만 정해지면 너비를 비율로 구합니다. 두 방향 모두 1/64 CSS px 단위로 버립니다. 최소·최대 크기도 같은 방법으로 반대쪽 축에 옮깁니다.
- 비율로 구한 높이는 자식의 백분율 높이와 Grid의 행, Flex의 줄을 정하는 기준입니다. 내용이 더 높아 상자가 늘어나도 자식의 백분율 높이는 늘어나기 전 높이로 계산합니다. [상자의 비율](0081-c04-12-root-html-default-runtime.md#상자의-비율)에서 결과를 확인할 수 있습니다.

### 겹친 상자의 순서

- `LayoutOutput.flex_paint_order`는 Flex와 Grid 항목을 그리는 순서입니다. 같은 컨테이너에서 값이 큰 항목이 위에 보입니다. `order`와 역방향 축, `wrap-reverse`를 반영하며 다른 컨테이너의 항목과 비교할 수는 없습니다.
- `LayoutTextFlowSegment.beside_block`은 형제 블록 때문에 글자를 이름 없는 블록으로 감쌌는지 나타냅니다. 글자만 있는 버튼도 `text_flow_layouts`를 사용하지만 이 값은 `false`입니다.
- `spinon-style-to-render`의 `root_html_paint_steps`가 두 값과 문서 순서로 상자와 내용의 순서를 정합니다. [그리는 순서와 입력](0081-c04-12-root-html-default-runtime.md#그리는-순서와-입력)에서 결과를 확인할 수 있습니다.

### 기본 HTML 이미지의 크기 제한

[기본 HTML 계약](0081-c04-12-root-html-default-runtime.md#이미지-비율과-크기-제한)에서 디코드된 정적 PNG와 같은 문서의 텍스트 입력이 있으면 `spinon-style-to-layout`이 `TaffyLayoutEngine::compute_with_root_html_images`를 호출합니다. 내부 입력 계약은 `0.1.0`입니다.

```rust
let layout = TaffyLayoutEngine.compute_with_root_html_images(
    &input, &intrinsic_sizes, &text_engine,
)?;
```

- `input`은 `LayoutInput`, `intrinsic_sizes`는 `LayoutIntrinsicSizeSnapshot`, `text_engine`은 `TextLayoutEngine`입니다. 기존과 같은 `Result<LayoutOutput, LayoutError>`를 반환합니다. 측정값의 출처와 리비전 검사는 그대로 적용합니다.
- 상위 계층은 HTML 이미지에만 자연 크기를 연결합니다. [입력 구분](../../crates/spinon-layout/src/intrinsic_size.rs)은 디코드한 두 축이 모두 유한한 양수인 경우만 비율과 크기 제한의 결합을 허용합니다. 고정 길이, [백분율](0081-c04-12-root-html-default-runtime.md#이미지의-백분율-크기-제한), [계산식](0081-c04-12-root-html-default-runtime.md#이미지-크기-제한의-계산식)으로 지정한 크기 제한은 [상자 계산](../../crates/spinon-layout/src/calc_tree/replaced_sizing/constraints.rs)을 따릅니다. 기존 측정 API를 호출하는 경우에는 Grid 트랙 전용 입력 밖에서 숫자 비율과 제한을 함께 쓰면 기존 오류를 유지합니다.
- `LayoutDimension::Percent`의 비율은 1이 100%입니다. 예를 들어 부모 콘텐츠 너비가 240px이면 `max_width: LayoutDimension::Percent(0.5)`는 120px입니다. 부모 크기가 없는 축과 0인 축을 구분합니다. 가로 Flex의 높이가 이미지에서 유래했을 때 [Taffy의 Flex 계산](../../vendor/taffy/src/compute/flexbox.rs)은 그 높이를 이미지의 백분율 높이 제한에 재사용하지 않습니다. [부모별 예제](../../tests/fixtures/css/references/image-percent-limits-parents.json)를 확인할 수 있습니다.
- `LayoutDimension::Calc(id)`로 지정한 이미지 제한은 [CSS 계산식](../../crates/spinon-layout/src/css_math.rs)의 노드와 속성을 확인하고, 각 측정에서 해당 축의 기준 크기로 다시 평가합니다. `max-width:calc(50% + 4px)`는 60px와 140px인 두 Grid 열에서 34px와 74px입니다. [부모별 예제](../../tests/fixtures/css/references/image-math-limits-parents.json)에서 확인할 수 있습니다.
- [이미지 너비와 높이의 계산식](0081-c04-12-root-html-default-runtime.md#이미지-너비와-높이의-계산식)도 같은 노드와 속성에 연결합니다. [측정 입력의 사본](../../crates/spinon-layout/src/calc_tree/replaced_sizing/constraints.rs)에서 축의 기준이 확정되면 값을 1/64 CSS px 단위로 내립니다. 가로 Flex가 자식에서 얻은 높이는 이미지의 백분율 높이를 계산하는 데 다시 쓰지 않습니다. 미정인 축을 0으로 확정하지 않습니다. [부모 크기별 결과](../../tests/fixtures/css/references/image-size-math-parents.json)에서 차이를 확인할 수 있습니다.
- 숫자 비율이 있는 이미지의 계산식이 스타일에서 누락되면 `UnsupportedAspectRatioConstraint`가 발생합니다. 길이 대신 숫자만 남은 식은 `InvalidCssMath`로 거부합니다. [오류 경로 검사](../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/image_ratio/math.rs)에서 해당 노드와 속성을 확인합니다.
- 비율과 크기 제한을 지정한 보이는 이미지에 측정값이 없으면 스타일 변환은 `MissingIntrinsicSize`를 반환합니다. 미완료 크기라면 레이아웃 계산이 `UnsupportedIntrinsicSizing`으로 거부합니다. 문서가 다르면 `IntrinsicSizeSourceMismatch`가 발생합니다. 오류가 발생한 장면을 화면에 제출하지 않습니다. [실행 기록](evidence/image-ratio-limits/README.md)에서 지원 범위를 확인할 수 있습니다.

## 출력 계약

- 성공하면 모든 입력 노드에 대해 루트 왼쪽 위 기준의 절대 `x`, `y`, `width`, `height`와 계산에 사용한 `LayoutInputRevision` 전체를 반환합니다. 출력 revision 일부를 생략하거나 최신 revision으로 덮어쓰지 않습니다.
- 프레임은 입력에서 쓴 같은 좌표 단위의 `f32`이며 Taffy 반올림을 끕니다. 기기 픽셀 스냅과 GPU 변환은 후속 렌더러 책임입니다.
- 모든 출력 값은 유한해야 합니다. 일부 프레임만 성공으로 반환하지 않습니다.
- 현재 호출마다 Taffy 트리를 새로 만들고 전체 계산합니다. 부분 무효화, 캐시, 프레임 병합 또는 성능 보장은 없습니다.

## 오류와 실패 경계

| 경우 | 결과 |
| --- | --- |
| viewport가 0 이하·NaN·무한대 | `InvalidViewport` |
| 트리의 루트 또는 노드별 계산 스타일이 없음 | `EmptyTree`, `MissingStyle` |
| 스타일 맵에 코어 트리 외 노드가 있음 | `UnknownStyleNode` |
| HostDocument root가 현재 snapshot의 HostRoot 직속 요소가 아님 | `InvalidHostDocumentRoot` |
| 선택한 HostDocument 하위 트리에 텍스트 노드가 있음 | `UnsupportedTextNode` |
| measurement snapshot source가 현재 layout source와 다름 | `IntrinsicSizeSourceMismatch` |
| 측정 map 안에 중복·unknown·non-leaf node가 있거나 제공된 자연 치수·ratio가 0·음수·NaN·무한대 또는 서로 불일치 | `DuplicateIntrinsicSizeNode`, `UnknownIntrinsicSizeNode`, `UnsupportedIntrinsicSizing`, `InvalidIntrinsicSize` |
| 보이는 auto 축 HTML image에 metadata entry가 없거나 현재 미지원 sizing 조합을 사용 | `MissingIntrinsicSize`, `UnsupportedIntrinsicSizing` |
| C14.3 intrinsic keyword가 HTML image 또는 단일 cyclic parent profile 밖에서 사용되거나 `fit-content()` 함수가 전달됨 | `UnsupportedIntrinsicSizing` |
| 입력 ID·연결 그래프가 잘못됨 | 해당 `MissingRoot`, `DuplicateNode`, `MissingChild`, `DuplicateChild`, `RootHasParent`, `MultipleParents`, `DetachedNode`, `Cycle`, `UnreachableNode` |
| 루트 크기가 viewport와 다름 | `RootSizeMismatch` |
| 유한하지 않은 길이·간격·grow 또는 음수 padding·gap·grow·shrink | `InvalidStyle` |
| 일반 Grid의 한 축에 줄이 10,000개를 넘거나 문서 흐름에서 빠진 항목이 있음 | `GridTrackLimitExceeded`, `UnsupportedGridPositionedItem` |
| Taffy가 오류를 반환하거나 계산 중 panic | `Taffy`, `TaffyPanicked` |
| 계산 프레임 누락 또는 NaN·무한대 | `MissingComputedLayout`, `NonFiniteFrame` |

계산 실패는 새로 만든 임시 Taffy 트리 안에서 종료되며 호출자에게 프레임을 반환하지 않습니다. panic 변환은 Rust unwind 설정에서만 복구를 시도합니다. `panic=abort` 빌드에서 외부 panic 복구를 보장하지 않습니다.

## revision 갱신과 오래된 결과 차단

계산을 비동기로 수행하는 호출자는 문서 snapshot, 스타일 revision, 환경 revision과 실제 viewport 값을 한 시점의 현재 입력으로 묶어 보관해야 합니다. 계산 중 현재 입력이 바뀌었으면 이전 결과를 재계산 대상으로 돌리되, 새 입력에 일부 프레임만 섞어 넣으면 안 됩니다.

현재 S04 fixture admission API인 `spinon-style-to-render::build_s04_static_render_snapshot`은 호출자가 전달한 `CurrentLayoutInputs`와 계산 결과의 스타일 revision·environment revision·viewport를 비교합니다. 불일치하면 `SnapshotMismatch`를 반환하고 `StaticRenderSnapshot`을 만들지 않습니다. HostDocument generation/document/render revision과 layout의 전체 입력 stamp도 별도로 검증합니다. 값이 유한하지 않으면 revision 비교 전에 viewport 오류로 거부합니다.

이 admission 검사는 계산 결과가 완성된 뒤 fixture snapshot으로 들어가는 동기 경계입니다. `CurrentLayoutInputs::with_intrinsic_size_revision`과 runtime render key는 이 measurement revision을 비교할 수 있지만, 아직 제품용 현재 decoder 입력 소유자, 여러 소유자의 원자적 snapshot 수집, 런타임 계산 취소·재예약, GPU frame queue에서의 최종 재검증은 구현하지 않았습니다. 따라서 이 검사를 제품 비동기 경합 또는 화면 표시 stale 폐기 완료로 해석하면 안 됩니다. [고정 비교 기준](evidence/s02-layout-revision-precomparison-2026-10-04.md)과 [실행 근거](evidence/s02-layout-revision-gate-2026-10-04.md)를 따릅니다.

## 현재 미지원

이 인터페이스는 CSS parser/cascade 결과를 직접 받거나 변환하지 않습니다. CSS 변수·일반 cascade, percentage margin, flex wrapping, 일반 정렬·position·overflow·scroll, intrinsic Grid track sizing, 완전한 Block formatting, 글꼴 shaping 및 텍스트 intrinsic measurement를 제공하지 않습니다. image measurement는 별도 snapshot을 받은 내부 overload에 한하며 HTML image와 C14.1/C14.2/C14.3의 검증된 제한 sizing 조합만 포함합니다. 버튼·폼·video·SVG image, decoder/resource owner, 네트워크 decode/cache/replacement scheduling, 앱 제품 연결, native image paint/clip은 미지원입니다. HostDocument의 텍스트 노드를 레이아웃 입력으로 받지 않습니다. 그러므로 일반 웹/CSS 동등성이나 사용자 UI 지원으로 해석하면 안 됩니다. 제한 CSS px margin 투영은 [C04.6 내부 계약](0027-c04-flex-margin-layout.md)에 둡니다.

## 의존성과 비교 기준

제품 workspace는 `taffy = 0.14.0`을 정확히 고정하고 기본 기능을 끈 뒤 `std`, `flexbox`, `block_layout`, `taffy_tree`를 켭니다. `block_layout`은 Taffy 입력 변환과 제한 fixture에 필요하지만 일반 Block formatting 지원 판정은 별도입니다. Lightning CSS 파서나 웹뷰는 런타임 의존성에 포함되지 않습니다. 이전 행·열 PoC는 `spikes/dynamic-tree/rust/tree.rs`에 보존하며, 공유된 정수 LTR fixture에서 Taffy 결과와 비교합니다. 별도의 151.5 CSS px 너비에 flex-grow 자식 셋을 둔 소수 분배 fixture는 Chromium과 Taffy만 비교합니다. 기존 엔진은 정수 크기와 제한된 행·열만 처리하므로 이 비교는 작은 fixture의 회귀 확인이지 브라우저/CSS 전체 적합성이나 속도 비교가 아닙니다.

기존 Tree 입력과 HostDocument 입력의 projection·revision 보존·Taffy 출력 동등성은 [HostDocument 입력 비교 모델](evidence/s02-host-document-layout-input-2026-10-03.md)에 기록합니다. 브라우저 좌표 비교는 [기존 S02 근거](evidence/s02-taffy-layout-2026-09-30.md)와 [C04.2 computed style layout adapter 근거](evidence/css-c04-style-layout-bridge-2026-10-03.md)에 둡니다. 이 구현은 S02 전체 완료, C04 전체 cascade runtime 연결 또는 공개 Flex/CSS API 지원을 뜻하지 않습니다.
