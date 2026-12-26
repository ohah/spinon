# 0070 · C15 제한 inline text layout

**상태:** 초안 · **내부 인터페이스 숫자 버전:** `0.1.0` 고정<br>
**작업 계획:** [C15 인라인 텍스트 shaping과 줄 상자](https://github.com/ohah/spinon/blob/main/plan/c15-inline-text-layout.md)<br>
**기준 관찰:** [Chrome precomparison](./evidence/c15-inline-text-precomparison-2026-10-17/README.md) · [plain inline fragment](./evidence/c15-inline-text-precomparison-2026-10-17/plain-inline-fragment-observation.md)<br>
**구현 근거:** [C15.1 Rust shaping/layout](./evidence/c15-1-inline-text-layout-2026-10-17/README.md) · [C15.2a 중첩·장식 inline geometry](./evidence/c15-2a-inline-text-layout-2026-10-17/README.md) · [C15.2b mixed baseline·anonymous flow](./evidence/c15-2b-mixed-baseline-anonymous-flow-2026-10-17/README.md) · [C15.3 Unicode shaping slice](./evidence/c15-3-unicode-shaping-impl-2026-10-17/README.md)

이 문서는 앱 작성자용 HTML/CSS 지원 API가 아니라 `spinon-text-layout`과 `spinon-layout` 사이의 내부 호출 계약을 기록한다. 이 구현은 text geometry snapshot만 제공한다. `spinon-style-to-layout`의 runtime projection과 renderer는 text node를 계속 거부하므로 현재 앱에서 글자를 그리거나 CSS text 지원을 주장하지 않는다.

## 호출 흐름과 소유권

1. 호출자는 완전한 `LayoutStyle` map, 내부 `ParagraphStyle` map, 그리고 `HostDocumentSnapshot`을 `LayoutInput::from_host_document_with_text_paragraphs(...)`에 전달한다. 서로 다른 inline font metric이 필요하면 `InlineRunStyle` map도 함께 전달한다. Root HTML의 collapsible whitespace profile은 두 map을 `HostTextStyleProfile { paragraphs, inline_runs }`로 묶어 layout constructor에 전달한다. paragraph key는 visible HTML element이며 `display:block`이어야 한다.
2. HostDocument adapter는 paragraph의 text node와 inline HTML `span`을 DOM source order대로 수집한다. 요소는 512단계(`MAX_INLINE_DEPTH`)까지 겹칠 수 있고 고정 px border/padding을 가질 수 있다. 기본 HTML은 런타임이 허용한 [인라인 요소](0081-c04-12-root-html-default-runtime.md#요소의-기본-스타일)를, 다른 profile은 `span`, `strong`, `b`, `em`, `i`를 받는다. `display:none` element subtree와 빈 text node는 line geometry에 넣지 않는다. 숨긴 element에는 style이 필요하며 unpaired UTF-16 surrogate는 `InvalidTextEncoding(node)`로 닫는다.
3. 호출자는 명시적으로 등록한 폰트와 `TextLayoutEngine`을 `TaffyLayoutEngine::compute_with_text_layout_engine(...)`에 전달한다. Taffy measure callback은 definite content width에서 실제 shaping을 수행한다.
4. 최종 Block content width가 measure width와 bit-exact하게 같을 때만 같은 계산의 snapshot을 `LayoutOutput.text_layouts`에 넣는다. width가 다르거나, auto-height가 snapshot 높이와 `0.05 CSS px` 이상 다르면 layout 계산은 실패한다.

Grid intrinsic track sizing 준비 단계는 같은 `ParagraphInput`·font registry revision에서 `TextLayoutEngine::intrinsic_inline_sizes(...)`를 호출한다. Parley는 한 번 shape한 layout을 0px와 무제한 폭으로 다시 줄바꿈하며, 결과는 min-content/max-content inline advance와 각 line-break 폭의 block height를 보존한다. 결과는 font revision과 registry identity를 함께 보존한다. cloned engine은 같은 registry identity를 공유하지만 독립 registry의 같은 숫자 revision은 다른 입력으로 취급한다. definite-width `TextLayoutSnapshot`과 별도 값이고, `CalcLayoutTree`는 입력 node마다 한 번 계산한 결과를 해당 tree 계산 동안 캐시한다. 이 측정 primitive가 Grid track sizing을 활성화하거나 text rendering을 추가하지는 않는다.

`LayoutTextSnapshot`은 `LayoutInputRevision`, 원본 `ParagraphInput`, shaped `TextLayoutSnapshot`을 함께 소유한다. `LayoutInputRevision`은 HostDocument generation/document/render-tree, `StyleRevision`, `EnvironmentRevision`을 보존한다. 안쪽 text snapshot은 `FontRegistryRevision`, exact available width, normalized text와 source map, line/run/glyph metrics, line별 inline fragment geometry를 보존한다. `LayoutOutput`과 각 text entry는 같은 revision이어야 한다.

`TextLayoutEngine::new_without_system_fonts()`는 system font discovery를 끈 registry를 만든다. `register_font(family, bytes)`는 호출자가 제공한 폰트 데이터를 소유형 Blob으로 복사하고 성공할 때마다 checked `FontRegistryRevision`을 증가시킨다. 비동기 font loading, system fallback, CSS font matching은 없다. layout 계산은 engine clone의 독립 `LayoutContext`를 사용하며 결과는 호출자에게 소유권을 넘기는 immutable snapshot이다.

## C15.1/C15.2a 입력 profile

- `ParagraphStyle`: non-empty `font_family`, finite positive `font_size`, 유효한 내부 `line_height`, `WhiteSpaceMode::{Normal, NoWrap, Pre, PreWithTabSize(TabSize), PreLine, PreWrap, BreakSpaces}`, `WordBreakMode::{Normal, BreakAll, KeepAll, BreakWord}`, `OverflowWrapMode::{Normal, Anywhere, BreakWord}`. `OverflowWrapMode`의 기본값은 `Normal`이다. `TabSize`는 이 C11.4 anonymous Grid text profile에서 `1`, `2`, `4`, `8` space advance만 표현한다.
- `WhiteSpaceMode::Pre`는 모든 공백을 보존하고 forced segment break를 줄바꿈으로 변환하며 soft wrap을 금지한다. 문단 끝의 강제 줄바꿈은 빈 줄을 더하지 않는다. `XX\n`은 한 줄, `XX\n\n`은 두 줄이다. 기본 preserved-tab stop은 8개의 U+0020 advance다. C11.4 anonymous Grid text opt-in fixture는 같은 고정 Ahem 10px/10px, weight 400, horizontal-tb/LTR, zero-spacing profile에서 computed unitless `tab-size:1`, `2`, `4`, `8`을 `WhiteSpaceMode::PreWithTabSize(TabSize)`로 전달한다. 값은 computed-style snapshot에서 읽고 fixture 장면의 기대값과 대조한다. stop은 현재 inline advance에서 다음 정지점까지의 U+0020 개수이며 forced segment break 뒤에는 0부터 다시 센다. 원본 tab의 UTF-16 범위는 확장된 paragraph UTF-8 공백 범위 전체에 연결된다. 다른 값·font·writing mode·spacing·inline structure의 tab은 `UnsupportedPreTabProfile(node)` 또는 C11.4 fixture의 style 오류로 닫는다. 이는 일반 CSS cascade나 앱 CSS admission을 추가하지 않는다. `PreWrap`과 `BreakSpaces`는 기본 HTML과 C11.4 fixture가 쓴다.
- paragraph source: `TextSource { node, inline_ancestors, text, is_line_break }`. `is_line_break`이면 `white-space`와 관계없이 [줄을 바꾼다](#br의-줄바꿈). HostDocument 변환은 DOM UTF-16을 strict UTF-8로 변환하며 invalid surrogate를 거부한다.
- C15.1 inline element: paragraph 직속의 한 단계 HTML `span`; `LayoutDisplay::Inline`을 명시하고 나머지 `LayoutStyle` 필드는 기본값이어야 하며 paragraph의 font/layout style을 상속한다. 일반 `LayoutStyle::default()`의 `Flex` 표시와 다른 visible display는 inline으로 평탄화하지 않고 `UnsupportedTextParagraph(paragraph)`로 거부한다. 중첩 span, visible non-span, border·padding·margin·size·alternate direction 등 non-default box style도 거부한다.
- C15.2a inline element: 512단계까지 겹친 HTML 인라인 요소; 각 요소는 `LayoutDisplay::Inline`이며 나머지 style은 상속형 기본값이어야 한다. 고정 px의 nonnegative border/padding만 허용하며 non-px padding과 margin, 음수 padding 또는 overflow 합계, 허용하지 않는 요소, 더 깊은 nesting, non-baseline `vertical-align`은 `UnsupportedTextParagraph`로 닫는다. 기본 HTML에서만 margin을 받고 위아래 margin은 무시한다. 다른 profile에서는 0이 아닌 margin을 거부한다. 기본 HTML에서는 [글이 없는 요소](0081-c04-12-root-html-default-runtime.md#글이-없는-인라인-요소)도 받는다. 다른 profile에서 장식된 owner에 visible text 범위가 없으면 `InlineBoxWithoutText(node)`다. 지원되는 span의 border/padding은 줄바꿈 입력과 line별 fragment에 포함하지만 vertical edge가 line box height를 늘리지는 않는다.
- 두 profile 모두 `display:none` subtree를 unsupported-value 판정보다 먼저 제외한다. `LayoutDisplay::Inline`은 HostDocument의 text-only source 표시이며 독립 Taffy box로는 거부한다.
- shaping: Parley `0.12.0`을 고정 사용한다. 기본 overflow-wrap은 `normal`이며, 기본 HTML과 C11.4의 고정 Ahem anonymous Grid fixture가 computed `normal|anywhere|break-word`를 전달한다. `break-word`의 min-content 측정은 `normal` 기회를 쓰고 definite-width layout은 `break-word`를 유지한다. `text-align`은 [글자 정렬](#글자-정렬)을 따르고, C11.4와 C15 fixture는 기본값 `start`만 쓴다. writing direction은 horizontal 기본값만 사용한다. line-height는 CSS parser 결과가 아닌 fixture scalar다.
- whitespace source map: `normal`/`nowrap`은 collapsible run을 하나의 output space로 줄이고 각 source code point를 같은 output byte range에 연결한다. 줄 경계에서 제거된 leading/trailing space는 zero-length output range에 남긴다. `pre-line`은 segment break를 `\n`으로 보존하며 CRLF 양쪽 source range를 모두 기록한다.
- source map의 `source_utf16`은 원본 DOM text node 안의 UTF-16 범위, `paragraph_utf8`은 normalized paragraph string 안의 UTF-8 byte 범위다. 한 glyph/cluster의 source는 node와 inline ancestor owner를 잃지 않는다.
- line box와 glyph output은 CSS px로 기록한다. `TextLine`은 advance/hanging advance, 보이는 내용의 시작 위치와 너비, top, height, baseline을 보존하고 `TextRun`은 font metrics, source ranges, glyph ID와 origin/advance를 보존한다. C15.2a는 1 CSS px scale의 Parley `quantize=true`를 써 Blink의 정수 ascent/descent에 맞춘 line/glyph baseline을 기록하되 shaped advance와 `TextRun.font_metrics`의 원본 분수값은 보존한다. `TextRun.font_family`는 profile의 요청 family이며 실제 fallback face 식별은 이 slice가 보장하지 않는다. 현재 oracle은 Ahem/Roboto가 제공하는 고정 ASCII 문자만 사용한다. C15.1 `InlineFragment`는 content rectangle이며 C15.2a decorated owner는 border/padding을 더한 rect를 line index별로 보존한다. 줄마다 별도 fragment를 유지하며 union rectangle로 합치지 않는다.

## 글자 정렬

`ParagraphStyle.text_align`은 `TextAlignMode::{Start, End, Left, Right, Center, Justify}`이며 기본값은 `Start`다. Parley에는 왼쪽 정렬만 맡기고, 줄을 옮길 거리는 `TextLayoutEngine`이 상자의 실제 너비로 구한다. 줄을 나눌 때 쓰는 너비에는 1/64px의 여유가 들어 있어 그대로 쓰면 오른쪽 끝이 어긋난다.

- `TextLine.visible_x`와 `visible_width`는 정렬한 줄에서 보이는 내용의 왼쪽 끝과 너비다. 줄 끝에 매달린 공백은 뺀다. `advance`에는 `justify`로 넓힌 만큼을 넣지 않는다.
- 글자와 인라인 조각의 좌표는 정렬한 뒤의 값이다. `justify`로 넓힌 간격은 앞에 있는 공백이나 한자의 너비에 더한다. 한자 앞에 공백이 아닌 글자가 있으면 한자의 너비에 더한다. 인라인 상자는 자신이 놓인 자리의 글자와 함께 옮긴다.
- Parley 0.12는 문단과 방향이 다른 글자 뒤의 공백을 줄 밖으로 빼지 않는다. RTL 문단에서 영문이나 한글 줄을 자동으로 바꾸면 이 공백을 직접 빼고, 줄이 끝나는 왼쪽에 매단다. 최소 내용 너비를 구할 때도 뺀다. `break-spaces`의 공백은 줄에 남긴다.

## 글자 간격과 들여쓰기

`ParagraphStyle`과 `InlineRunStyle`의 `letter_spacing`, `word_spacing`은 CSS px다. 백분율은 이 계층에 넘기기 전에 글자 크기를 곱해 길이로 바꾼다. 인라인 요소마다 자신의 값을 쓴다.

- `trailing_letter_spacing`은 줄의 마지막 글자 뒤에도 `letter_spacing`을 둘지 정한다. 기본 HTML은 Chrome 159처럼 두고(`true`), C11.4 fixture는 [CSS Text 명세](https://www.w3.org/TR/css-text-4/#letter-spacing-property)처럼 두지 않는다(`false`). 기본값은 `false`다.
- `text_indent_percent`는 들여쓰기에서 상자의 내용 너비에 비례하는 몫이다. `1.0`이 100%이며 `text_indent`에 더한다. 배치할 때는 실제 너비를 곱하고, min-content와 max-content를 잴 때는 0으로 본다.
- 음수 간격이 글자보다 넓으면 줄의 너비를 0으로 둔다. 너비가 0.001px 이하인 인라인 조각은 만들지 않는다. 음수 간격과 공백을 더할 때 남는 소수 오차가 조각으로 나타나지 않게 한다.
- 한 블록의 글자가 블록 자식으로 나뉘면 첫 문단만 들여 쓴다. 뒤의 문단에는 `text_indent`와 `text_indent_percent`를 0으로 넘긴다.

## 인라인 요소의 상자

`InlineBoxStyle`은 요소의 테두리와 안쪽 여백, 좌우 `margin`이다. `margin`은 음수일 수 있다. 결과는 `TextLayoutSnapshot.inline_boxes`에 그리는 순서로 담는다.

- `InlineBoxFragment`는 요소가 한 줄에서 이어서 차지하는 테두리 상자다. `has_left_edge`와 `has_right_edge`는 요소의 양 끝이 이 조각에 있는지 나타내고, `first_glyph`는 이 상자 위에 처음 그리는 글자다. 방향이 다른 글이 섞이면 한 줄에서도 조각이 나뉜다.
- 상자의 위아래는 요소에 적용되는 글꼴로 정한다. 공백을 그릴 수 있는 첫 글꼴의 ascent와 descent를 정수로 반올림한다.
- 여백은 Parley에 너비가 0인 상자로 넣는다. Parley는 상자의 앞뒤에서 줄을 나누므로 `BreakLines`를 직접 돌리면서 상자를 만날 때마다 줄에 남은 너비를 줄인다. 글자는 놓을 때 앞에 있는 여백만큼 옮긴다.
- 끝나는 여백이 줄에 들어가지 않으면 그 앞의 낱말부터 다음 줄로 보낸다. 나눌 자리가 없으면 넘친 채로 둔다.
- 요소가 공백으로 시작하고 여백이 줄을 넘을 때도 앞의 낱말부터 보낸다. 그 낱말이 줄의 처음에 있거나 낱말 안에서도 줄을 나눌 수 있으면 여백 바로 앞에서 나눈다.
- 앞의 공백이 줄을 넘었고 요소의 첫 텍스트 노드가 공백뿐이면 시작하는 여백은 앞줄의 끝에 남는다. 들여 쓴 HTML의 `글 <b class="tag">\n <i>…`가 이런 모양이다.
- 텍스트 노드에 낱말이 둘 이상 있고 줄을 나눌 수 있는 자리에서 끝나면, 최소 내용 너비를 구할 때 끝나는 여백을 마지막 낱말이 아니라 가장 긴 낱말에 더한다. 시작하는 여백이 붙은 첫 낱말은 따로 잰다. 강제 줄바꿈 바로 앞도 줄을 나눌 수 있는 자리로 보고, 그 줄바꿈과 앞의 줄바꿈 사이에 있는 낱말만 잰다.
- 요소마다 스타일을 겹쳐서 `TreeBuilder`에 넣는다. 글자 없이 다른 요소만 감싼 요소의 `line-height`도 줄 높이에 들어간다.

## br의 줄바꿈

`br`은 `text`가 `"\n"`이고 `is_line_break`가 참인 `TextSource`다. `inline_ancestors`에는 `br`을 감싼 요소만 넣는다. 그래서 줄바꿈 문자는 부모의 글꼴과 줄 높이를 쓴다.

- 공백을 접는 문단에서는 줄바꿈 앞의 공백을 버리고 뒤의 공백도 줄의 처음처럼 버린다. 버린 공백의 노드와 위치는 `sources`에 남는다. 공백을 보존하는 문단에서는 앞뒤의 공백을 그대로 둔다.
- 공백을 미리 접어 두므로 줄바꿈이 있는 문단은 Parley에 `PreserveBreaks`로 넘긴다.
- 문단의 마지막 줄바꿈 뒤에 생기는 빈 줄은 줄 수와 높이에서 뺀다.
- 요소가 줄바꿈으로 끝나면 끝나는 여백은 줄바꿈과 같은 줄에 놓는다. 이 여백은 줄을 넘어도 앞의 낱말을 다음 줄로 보내지 않는다. 시작하는 여백 바로 뒤에 줄바꿈이 있으면 여백은 앞줄에 남고 다음 줄의 너비를 줄이지 않는다.

[조건 1,492개](evidence/root-html-line-break/README.md)에서 줄과 상자의 자리를 Chrome과 비교했다.

## 줄이 놓이는 자리

- 줄은 `line-height`의 소수점까지 그대로 쌓는다. 줄이 시작하는 자리를 정수로 맞추지 않는다. 글자를 그릴 때만 [기준선을 픽셀에 맞춘다](0072-c15-3-wgpu-glyph-paint.md).
- 기본 HTML은 Chrome처럼 줄 높이를 기기 픽셀의 1/64 단위로 바꾼다. 글자 크기의 배수로 쓴 높이는 나머지를 버리고 길이나 백분율로 쓴 높이는 반올림한다. 배율 1의 [조건 972개](evidence/line-positions/README.md)에서 글자가 덮는 픽셀을 Chrome과 비교했다.
- `TextLayoutEngine::set_device_scale_factor`로 화면의 배율을 정하면 글꼴의 ascent와 descent, 줄의 위쪽 여백을 기기의 픽셀로 반올림한다. 모든 길이에 배율을 곱해 조판하고 결과를 다시 나누므로 입력과 결과의 단위는 CSS px 그대로다. 처음 값은 1이고 기본 HTML만 화면의 배율을 넣는다. 배율 2.625와 3의 [조건 1,080개](evidence/root-html-device-lines/README.md)를 비교했다.

## 글자에 긋는 선

`TextLayoutEngine::decoration_rects`는 배치가 끝난 문단에서 밑줄과 윗줄, 취소선이 차지하는 사각형을 구한다. 선의 두께와 자리는 기기의 픽셀에 맞추므로 화면 배율을 받는다. 배치 결과는 바꾸지 않는다.

- 선은 `TextLayoutSnapshot.text_fragments`마다 긋는다. 한 줄에서 같은 텍스트 노드의 글자가 같은 방향으로 이어지는 구간이다. 양쪽 맞춤으로 넓어진 공백을 포함하고 줄 끝에서 접힌 공백은 뺀다. 줄 끝의 공백은 문단의 방향을 따른다.
- `pre-wrap`의 줄 끝 공백이 문단의 너비를 넘거나, 한 텍스트 노드 안에서 줄이 나뉘면 공백은 따로 한 구간이 된다. 앞 글자의 획을 피하는 틈이 이 공백까지 이어지지 않는다.
- `pre-wrap`과 `break-spaces`에서 문단의 처음이나 강제 줄바꿈 뒤에 있는 공백도 따로 한 구간이다. 그 줄의 첫 텍스트 노드에서만 나누고, 자동으로 나뉜 줄에서는 나누지 않는다.
- 두께는 선을 그은 요소의 글자 크기의 10분의 1이나 지정한 길이, 글꼴에 적힌 밑줄의 두께다. 1픽셀보다 얇지 않게 하고 그릴 때 소수점을 버린다. 문단 바깥의 상자가 그은 선은 문단의 글꼴로 정한다.
- 밑줄은 기준선에서 두께의 절반을 올림한 만큼 아래에 둔다. 윗줄은 글자의 위쪽 끝에 붙인다. 취소선은 글자의 위쪽 끝에서, 선을 그은 요소의 ascent의 3분의 2만큼 내려온 곳을 가운데로 둔다. 두 줄은 두께보다 1픽셀 더 떨어뜨린다.
- 밑줄과 윗줄은 글자의 윤곽선과 만나는 곳을 비운다. 선에서 위아래로 반 픽셀씩 뺀 띠를 지나는 획의 왼쪽 끝과 오른쪽 끝을 찾고, 양옆을 두께만큼 더 비운다. 여백은 13픽셀을 넘지 않는다. 두 줄이면 두 선을 한 띠로 본다. 윤곽선은 64배 크기로 꺼내서 좌표를 반올림하는 오차를 줄인다.
- 비운 곳의 끝은 가까운 픽셀에 맞춘다. 선의 양 끝은 맞추지 않고, 픽셀 사이에 있으면 걸친 만큼 옅게 칠한다.
- 한글, 한자, 가나와 이 글자들과 함께 쓰는 기호, 빗금, 밑줄 문자(`_`)는 비우지 않는다.

## 줄을 나누는 자리

Parley 0.12는 ICU4X의 UAX #14 자료로 줄을 나눌 자리를 찾는다. Chrome 159와 결과가 다른 글자 쌍이 있어 `TextLayoutEngine`이 `set_line_break_override`로 고친다. `word-break`도 여기에서 처리하므로 Parley의 `WordBreak` 속성은 쓰지 않는다.

- 두 글자가 모두 ASCII이면 Parley에 들어 있는 Chromium의 표(`CHROMIUM_LINE_BREAK_OVERRIDE`)를 따른다.
- 여는 따옴표의 앞과 닫는 따옴표의 뒤는 양쪽이 모두 동아시아 글자일 때 나눈다(LB19a). 따옴표 다음 글자나 앞 글자까지 본다.
- 단위 기호는 숫자와 이어질 때만 괄호나 쉼표에 붙인다(LB25). 두 글자가 모두 Latin-1이면 이 규칙을 쓰지 않는다.
- `keep-all`은 두 글자가 모두 글자나 숫자이면 나누지 않는다. `break-all`은 영문자·숫자와 일부 부호 사이를 나누고, 이때 `+`와 `|`는 영문자로 본다. 다른 자리는 `normal`과 같다.
- 기본 HTML은 `line-break:auto`를 `LineBreakMode::Normal`로 넘긴다. C11.4 fixture는 `Strict`를 유지한다.
- `PreWrap`에서 줄 끝에 매달린 공백은 보이는 내용의 바깥쪽에 차례대로 놓는다. 글자와 인라인 조각에는 넣고 `advance`와 `visible_width`에는 넣지 않는다.
- `BreakSpaces`는 문단이 받은 너비에서 줄을 나눈다. 공백도 글자처럼 다음 줄로 넘어간다.
- RTL 문단을 양쪽에 맞추면 줄 끝에 남긴 줄바꿈 없는 공백도 넓힌다.

[글자 쌍 121,200개](../../tests/fixtures/css/references/line-breaks.txt)의 결과를 Chrome과 비교한다. 기준은 `node tools/css-reference/verify-line-breaks.mjs`로 다시 잰다.

## C15.2b mixed font와 anonymous block flow

- `InlineRunStyle`은 inline owner별 고정 `font_family`, 양수 `font_size`, 양수 `line_height`다. owner ancestry의 가장 안쪽에 지정된 값을 해당 text source에 적용한다. 요청 family는 `TextLayoutEngine`의 명시적 font registry에 있어야 하며 missing family나 유효하지 않은 metric은 오류로 닫는다. CSS cascade, font fallback 선택·식별과 비동기 loading을 제공하지 않는다.
- `TextRun`은 적용된 요청 family·size·line-height 및 paragraph 좌표계의 run baseline을 보존한다. line box baseline을 공유하더라도 glyph run별 font metrics와 line-height를 잃지 않는다. 글꼴이 같아 한 번에 조판한 글자도 스타일이 다른 요소마다 `TextRun`을 나눈다. 합자가 요소의 경계를 지나면 앞 요소의 `TextRun`에 넣는다. inline fragment의 vertical rect는 run baseline과 해당 font의 quantized ascent/descent로 계산한다.
- `LayoutInput::from_host_document_with_text_paragraphs`는 부모 단락 바로 아래의 Block과 Grid를 독립된 `TextFlowItem::Block`으로 보존한다. 해당 자식의 텍스트를 부모가 수집하지 않는다. 다른 단락에 속하지 않은 표시 텍스트는 `UnsupportedTextNode`에 텍스트 노드 ID를 담는다. 이 경로에서 Flex와 FlowRoot 자식은 `UnsupportedTextParagraph`에 부모 단락 ID를 담는다. [입력별 검사](../../plan/c15-inline-text-layout.md#부모-단락과-자식-텍스트)를 참조한다.
- Paragraph의 direct children에서 HTML inline `span`과 `display:block` child가 섞이면 HostDocument adapter는 inline source를 `TextFlowItem::Paragraph`로 나눠 direct Block node와 함께 source order로 만든다. text를 가진 direct Block child마다 별도 `ParagraphStyle` entry가 있어야 한다. Block child는 중복될 수 없고, `LayoutInput` visible direct child 순서와 완전히 같아야 한다. out-of-flow child, graph 밖 child와 inline span 내부의 Block은 거부한다.
- `CalcLayoutTree`는 inline paragraph마다 내부 synthetic Block leaf를 만든다. 이 node는 external DOM node로 노출하지 않는다. Taffy가 결정한 owner content width에서 shaping/measuring하고, 출력 `LayoutOutput.text_flow_layouts[owner]`는 item index, paragraph border-box frame, 동일 revision의 input/snapshot을 포함한다. frame 위치는 owner border-box 기준이며 Taffy가 이미 반영한 owner border/padding offset을 다시 더하지 않는다.
- C15.2b oracle은 Ahem `10px/10px`과 Roboto `20px/24px`의 한 줄 baseline `19px`/line height `24px`, 그리고 width `30px` anonymous flow의 parent `30×40px`, block y `10px`, trailing segment y `20px`/height `20px`다. renderer가 snapshot을 그리거나 부모 경계 밖 ink를 clip한다고 의미하지 않는다.
- `display:none` subtree와 빈 text node 제외, source UTF-16/UTF-8 mapping, per-width measure snapshot 규칙, C15.2a의 nesting·decorated fragment 범위는 계속 적용한다.

## C15.3 고정 Unicode shaping profile

- `ParagraphStyle`은 내부 fixture 값 `TextDirection::{Auto, Ltr, Rtl}`, `LineBreakMode::{Normal, Strict}`, `LigatureMode::{Normal, None}`을 추가로 받는다. `LineBreakMode`의 기본값은 Parley 0.12.0의 기존 strict 기본 동작을 유지한다. 이 profile은 CSS cascade/API 연결을 제공하지 않는다.
- `TextLayoutSnapshot`은 요청한 세 shaping mode를 보존한다. `TextRun.is_rtl`은 각 Bidi run의 실제 방향이다.
- `TextGlyph.cluster_text_range`는 normalized paragraph UTF-8의 grapheme 범위이며 ligature glyph에는 이어진 ligature atom 전체 범위를 기록한다. `TextGlyph.sources`는 그 범위에 기여한 모든 DOM text node의 UTF-16 범위와 inline ancestor를 보존한다. 한 grapheme가 adjacent text node를 가로질러도 source 소유자를 합치지 않는다.
- `LigatureMode::None`은 Parley `FontFeatures`의 CSS 설정 문법을 사용해 `liga`, `clig`, `dlig`, `hlig`, `calt`를 끈다. 각 `GlyphRun`의 positioned glyph ID 순서가 시각 순서 `Cluster::glyphs()`와 일치하는지 확인하며, source 범위가 없는 glyph는 `InvalidGlyphLayout`로 닫는다.
- glyph ID `0`은 `.notdef`로 취급해 `MissingGlyphCoverage { paragraph, text_range }`를 반환한다. fixture는 `new_without_system_fonts()` registry에 해당 테스트 글꼴 하나만 등록하며, 시스템 폰트나 다른 fixture family fallback을 허용하지 않는다.
- 구현 근거는 고정 글꼴 Hangul, strict CJK punctuation wrapping, combining mark, common ligature on/off, Arabic RTL와 European digits, Noto Emoji ZWJ sequence를 검사한다. UTF-8 cluster 범위와 DOM UTF-16 source range를 함께 assertion한다.
- locked ICU4X data에는 Chinese/Japanese word segmentation model이 없어 CJK fixture 실행에서 경고가 출력된다. strict line-break punctuation fixture는 통과하지만 한자 어휘 분절·일반 CJK wrapping은 확인하지 않았다.
- C11.4 text intrinsic input slice는 Parley 0.12.0에서 한 번 shape한 paragraph를 0 CSS px와 무제한 폭으로 다시 줄바꿈해 min/max-content advance 및 두 결과의 line height를 반환한다. Ahem oracle은 normal `70/100px`, `break-all` `10/80px`, nowrap `100/100px`이다. C15 inline span의 start/end edge는 각 text boundary가 속한 첫/마지막 min-content line에 한 번씩 반영한다. edge만 놓인 Parley line은 contribution width와 block height에서 중복 계산하지 않는다. Chrome 155 supplemental oracle은 normal `75×20px`, nowrap `110×10px`, break-all `15×80px`, pre-line `45×20px`이다. definite C15 snapshot map은 이 과정에서 읽거나 덮어쓰지 않는다. 일반 CJK 분절, 임의 overflow-wrap, CSS font cascade는 보장하지 않는다. [inline edge oracle](./evidence/c11-4-grid-track-sizing-text-inline-edge-2026-10-19/README.md)
- 이 slice는 pure Rust shaping snapshot과 Grid가 소비할 intrinsic text measurement 입력만 만든다. WGPU glyph raster/pipeline, runtime text-node admission, Block/Flex/Grid intrinsic track sizing 결과, overflow/scroll, paint order, clip, hit-test, Android/iOS Simulator text ink는 아직 제공하거나 확인하지 않는다.

## 실패 계약

| 실패 | 결과 |
| --- | --- |
| paragraph owner가 없거나 element가 아님 | `InvalidHostDocumentRoot` 또는 `UnknownTextParagraph` |
| paragraph가 Block이 아니거나 숨김 조상 아래 있음 | paragraph style을 생략하거나 `UnsupportedTextParagraph`로 닫음 |
| C15.1 visible non-span/nested/decorated span 또는 C15.2a 지원 밖 topology/style | `UnsupportedTextParagraph`에 paragraph node와 이유를 포함 |
| 빈/누락 style, 숨김 element의 누락 style, 알 수 없는 style key | `MissingStyle` 또는 `UnknownStyleNode` |
| visible text가 paragraph profile에 속하지 않음 | `UnsupportedTextNode(node)` |
| invalid DOM UTF-16 | `InvalidTextEncoding(node)` |
| available width가 음수이거나 유한하지 않음 | `TextLayout(InvalidWidth)` · 0px는 유효한 definite width이며 글자 advance overflow를 보존 |
| text input이 있는데 text engine이 없음 | `MissingTextLayoutEngine(node)` |
| Taffy가 intrinsic min/max-content width를 요청함 | 별도 `TextIntrinsicInlineSizes` 결과를 반환하고 definite-width snapshot에는 넣지 않음 |
| final content width와 measure key가 다름 | `TextLayoutWidthMismatch(node)` |
| 상자가 shaped height보다 낮음 | 오류가 아니다. 상자의 높이와 전체 줄을 그대로 반환하고 글자는 상자 밖으로 넘친다. |
| width/style/font data/glyph mapping이 유효하지 않음 | `TextLayout(TextLayoutError)`의 구체 variant |
| inline style owner가 없거나 border/padding 값·합계가 유효하지 않음 | `TextLayout(InvalidInlineBoxStyle(node))` |
| 기본 HTML이 아닌 profile에서 decorated inline owner에 visible text range가 없음 | `TextLayout(InlineBoxWithoutText(node))` |
| inline owner의 run style family가 registry에 없거나 metric이 유효하지 않음 | `TextLayout(MissingFontFamily)` 또는 `TextLayout(InvalidStyle)` |
| anonymous flow block item이 중복·누락·순서 불일치·out-of-flow이거나 span 내부에 나타남 | `UnsupportedTextParagraph(owner)` |
| 직접 `ParagraphInput`에 세 단계 이상 ancestry 또는 경로가 충돌함 | `TextLayout(UnsupportedInlineDepth(node))` 또는 `TextLayout(InvalidInlineHierarchy(node))` |
| Parley가 역전·범위 밖·UTF-8 경계가 아닌 line/run/cluster byte range를 반환함 | `TextLayout(InvalidGlyphLayout(node))` |
| 고정 글꼴이 입력 Unicode 범위에 glyph를 제공하지 않음 | `TextLayout(MissingGlyphCoverage { paragraph, text_range })` |

부분 frame map이나 fallback font으로 성공 처리하지 않는다. `white-space` 및 `word-break` 미지원 CSS 값을 Rust enum으로 만들 수 없으며, 상위 projection이 허용하지 않는 값은 해당 단계에서 node/property 오류로 닫아야 한다.

## 제외 범위와 소비자 경계

- 이 계약은 style-to-layout cascade 연결이나 `spinon-style-to-render` runtime text node admission을 추가하지 않는다. C15.2b는 pure Rust geometry/shaping만 검증하며 앱 runtime, Android/iOS Simulator 앱 화면, 실제 glyph ink, overflow pixel, clip, hit-test, selection/caret, accessibility는 확인하지 않았다.
- C15.2b는 고정된 mixed-font baseline과 anonymous block flow fixture만 포함한다. 임의 font cascade, inline replaced object, float, ruby, vertical writing은 제외한다. C15.3 pure Rust shaping fixture는 제한된 bidi/script 입력을 추가하지만 runtime painter, overflow/clip/hit-test 통합은 포함하지 않는다. border/padding ink rasterization과 painter는 C15.3 후속 slice, CSS font properties/cascade와 `@font-face`는 C16이다.
- C11.4의 computed `line-height` slice는 고정 Ahem 10px anonymous Grid direct-text fixture에서만 소비하는 별도 opt-in 경로다. 일반 C15 text admission·API·적합성 범위로 승격하지 않는다. 해당 fixture에서는 direct paragraph의 `ParagraphStyle`만 zero line-height를 쓴다. 기본 HTML의 인라인 요소는 `InlineRunStyle`에서도 0을 받는다. Simulator fixture에서 computed line-height와 layout geometry를 확인했지만 glyph paint/pixel은 확인하지 않았다. [C11.4 실행 근거](evidence/c11-4-anonymous-grid-text-computed-line-height-runtime-2026-10-31/README.md).
- C11.4의 computed `overflow-wrap` slice는 `OverflowWrapMode`를 `ParagraphStyle` 및 text-layout snapshot에 보존하지만, 고정 Ahem 10px anonymous Grid direct-text fixture의 `normal|anywhere|break-word` 9개 scene만 소비한다. `anywhere`는 min-content break opportunity를 줄이고 `break-word`는 min-content에서는 `normal`과 같게 측정되며 definite 10px 열에서는 emergency wrapping을 한다. 이는 일반 C15 text admission·CSS cascade·API·적합성 범위가 아니다. Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 각 9/9 geometry/trace를 확인했다. 화면 캡처는 frame 범위만 보이고 glyph paint를 증명하지 않는다. [C11.4 실행 근거](evidence/c11-4-anonymous-grid-text-overflow-wrap-runtime-2026-11-01/README.md).
- C15 parent/C16/C19 완료를 이 계약만으로 표시할 수 없다. 실행 근거와 상위 상태는 [공식 상태 대장](../STATUS.md)을 따른다.
