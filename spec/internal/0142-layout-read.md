# 0142 · 제출한 장면의 요소 위치와 계산 스타일

2026-12-29 · 0.1.0-draft · J11, C29 일부 · [계산값 확대 기준](../../plan/c29-resolved-box.md) · [확대 근거](evidence/c29-resolved-box-2026-12-29/README.md) · [계획](../../plan/j11-layout-read.md) · [실행 기록](evidence/j11-layout-read-2026-12-28/README.md) · [DOM 범위](../0007-dom-compatibility.md)

웹은 브라우저의 [CSSOM View](https://drafts.csswg.org/cssom-view/#dom-element-getboundingclientrect)와 [CSSOM](https://drafts.csswg.org/cssom/#dom-window-getcomputedstyle)을 사용한다. 모바일의 비공개 GPU 문서 앱은 [JS 진입점](../../native/v8/src/spinon_dom_layout.inc)에서 현재 문서와 같은 버전으로 제출한 장면을 동기 조회한다. 문서 변경 직후에는 유효한 제출 장면이 없을 수 있다.

```js
const box = document.getElementById('box')
const style = getComputedStyle(box)
function readBox(attempts) {
  try {
    const rect = box.getBoundingClientRect()
    console.log(rect.x, rect.width, style.width)
  } catch (error) {
    if (error.name !== 'InvalidStateError' || attempts <= 1) throw error
    setTimeout(() => readBox(attempts - 1), 24)
  }
}
readBox(20)
```

## 값과 예외

- Element.getBoundingClientRect()는 매번 독립된 DOMRect를 만든다. 위치는 스크롤을 반영한 뷰포트 CSS px, 크기는 테두리와 패딩을 포함한다. x·y·width·height를 직접 바꿔도 레이아웃과 다른 결과는 바뀌지 않는다. top·right·bottom·left는 음의 크기를 반영한다. toJSON은 8개 값을 복사한다.
- getComputedStyle(element)는 매번 새 읽기 전용 CSSStyleDeclaration을 반환한다. 각 조회에서 해당 요소의 최신 유효 값을 읽는다. 기본 일곱 값은 display, position, boxSizing, fontSize, color, width, height다. 아래 추가 값을 포함해 JS 이름과 하이픈 표기, getPropertyValue의 CSS 이름을 지원한다. content-box 너비와 높이는 Taffy의 실제 여백 중 padding과 border를 뺀다. 글자 크기와 크기는 px, 색은 계산한 sRGB의 rgb 또는 rgba 문자열이다. 조회할 수 없는 속성의 getPropertyValue는 빈 문자열이다. 쓰기·setProperty·removeProperty는 NoModificationAllowedError다.
- [display의 계산값](../../plan/c29-computed-display.md)은 Flex·Grid 자식과 절대 위치 요소의 블록화를 반영한다. 그 뒤 내부 배치에 쓴 블록·Flex·Grid 값으로 덮어쓰지 않는다. 일반 흐름의 inline-block, inline-flex, inline-grid, flow-root와 list-item을 그대로 읽는다. 원자적 인라인과 여러 조각으로 나뉜 요소에서도 지원하는 계산 스타일이 있으면 노출한다. 이때 단일 상자를 필요로 하는 크기와 사방의 값은 비어 있고 사각형 요청은 NotSupportedError다.
- 분리 요소의 사각형은 전부 0이고 계산값은 빈 문자열이다. display:none 요소의 사각형도 전부 0이다. 실제 너비나 높이가 0이라 그릴 대상에서 빠진 상자에는 레이아웃 원점이 남는다. 요소가 아닌 수신자는 TypeError다. 가상 요소, 지원하지 않는 조각, 변환한 상자의 사각형은 NotSupportedError로 거부한다. 인라인 조각·가려진 자손·전체 색 공간과 모든 CSS 속성은 범위 밖이다.
- 모바일에서 현재 문서로 제출한 장면이 없으면 InvalidStateError다. 문서를 바꾼 뒤 새 장면을 제출할 때까지가 그렇다. JS에서 반복 대기하지 말고 다음 작업에서 다시 시도한다. 문서가 그대로면 다음 장면을 준비하거나 그리는 동안에도 화면에 남아 있는 장면을 읽는다. 여러 읽기 사이에 제출이 바뀔 수 있다. GPU 호스트가 없는 세션에서 연결한 요소는 이 방식으로 조회할 수 없다.

## 추가 계산값

```js
const style = getComputedStyle(document.getElementById('box'))
console.log(style.marginLeft, style.getPropertyValue('border-top-width'), style.backgroundColor)
```

- HTML 문서 앱에서 margin, padding, borderWidth와 각 네 방향, backgroundColor, opacity, visibility, overflow, overflowX, overflowY를 추가로 읽는다. 물리 방향은 위·오른쪽·아래·왼쪽 순서다. 예를 들어 borderLeftWidth는 border-left-width다. 축약 속성 하나는 한 번의 장면 조회에서 같은 값을 줄여 표현한다.
- 배치에서 얻은 사방의 값은 상자가 있을 때만 제공한다. CSS 길이 문자열은 여섯 유효 숫자로 표시한다. 테두리는 기기 배율에 맞춰진 실제 두께이며 getBoundingClientRect의 숫자는 그대로다. 색은 원본 계산값의 sRGB로 변환한다. 완전히 투명한 배경도 RGB를 보존한다. opacity는 요소 자체의 값이다.
- 계산값에 쓰거나 setProperty 또는 removeProperty를 호출하면 NoModificationAllowedError다. 연결하지 않은 요소, 해당 값을 계산하지 않는 프로필은 빈 문자열을 돌려준다. 전체 cssText와 CSSStyleSheet 변경은 제공하지 않는다. 자동 여백, 백분율과 모든 색 문법, 임의 정밀도의 브라우저별 문자열 일치는 확인하지 않았다.

## 소유와 비용

[표면 호스트](../../crates/spinon-ffi/src/runtime_gpu/presentation.rs)가 약한 참조로 등록한 함수는 마지막으로 표면에 제출한 장면의 참조를 복사한다. 표면이 사라지면 비운다. 물리 패널에 표시된 시각까지 확인하지 않는다. [런타임](../../crates/spinon-runtime/src/session/ua_cascade/dom_layout.rs)은 문서 세대·문서와 렌더 트리 변경 번호, 최신 요청과 두 작업의 완료 키, 장면 키를 대조한다. 스크롤은 제출 장면의 현재 값을 사용한다. [전환](0081-c04-12-root-html-default-runtime.md#값이-바뀌는-동안의-전환) 중에는 새 값을 계산하거나 그리기 전까지 직전 시각의 결과를 함께 보관해 제출한 장면과 짝을 맞춘다. 장면 잠금과 스타일 잠금을 겹치지 않고 각각 잡는다. 두 잠금 모두 계산하거나 그리는 동안에는 잡지 않으므로 경합하면 풀릴 때까지 기다린다. 잠금을 풀고 나서 속성과 상자를 찾는다. 화면 제출이나 스타일 재계산을 강제하지 않는다.

조회 1회마다 [문서 연결](../../crates/spinon-runtime/src/host/document/query.rs)을 조상 방향으로 따라가고 스타일·장면 상자를 선형으로 찾는다. 면적이 없거나 visibility로 숨긴 블록 이미지 등 그리지 않은 상자도 배치 프레임에서 찾을 수 있다. 기존 여백·테두리와 패딩 표를 완료 배치 수명 동안 노드 수에 비례해 보관한다. JS는 사각형의 숫자나 스타일 대상 객체를 보관한다. C++에서 종류 10의 번호 0은 UTF-16 2,048단위 안에서 크기와 복사를 한 번에 끝낸다. 글꼴 목록은 존재 여부만 담고 아래의 번호 1로 따로 읽는다. 프레임마다 긴 목록의 모든 속성을 읽는 비용은 측정하지 않았다.

## 이름과 번호 조회

2026-12-29 · 0.1.0-draft · [계획](../../plan/c29-computed-indices.md) · [Chrome과 여섯 앱](evidence/c29-computed-indices-2026-12-29/README.md)

```js
const style = getComputedStyle(document.getElementById('box'))
for (const name of style) {
  console.log(name, style.getPropertyValue(name))
}
console.log(style.length, style[0], style.item(0))
```

- 웹은 브라우저의 전체 목록을 쓴다. 모바일은 현재 제출 장면에서 값을 제공하는 개별 속성을 이름순으로 열거한다. 첫 [번호 검사](evidence/c29-computed-indices-2026-12-29/README.md)에서는 display, position, box-sizing, width, height, font-size, color, background-color, opacity, visibility, overflow-x, overflow-y 및 네 방향의 margin·padding·border 폭 12개로 총 24개를 확인했다. 아래 키워드와 숫자까지 값이 있는 장면에서는 총 48개다. 축약형 margin, padding, border-width, overflow, border-style은 이름으로 직접 읽는다. 사용자 지정 속성은 열거하지 않는다.
- length와 0부터 시작하는 번호, item, for…of, Array.from을 쓸 수 있다. 없는 번호에서 item은 빈 문자열, 번호 접근은 undefined다. 번호는 열거 가능하고 쓸 수 없다. 쓰기를 시도해도 이름과 값은 바뀌지 않는다. item의 인수 생략과 Symbol 및 잘못된 수신자는 TypeError다.
- [인라인 선언](0153-inline-style.md)은 선언 순서와 수정 권한을 유지한다. 같은 요소라도 getComputedStyle을 다시 호출하면 다른 객체를 얻는다. 두 종류의 반복자는 다음 번호를 읽을 때 현재 목록을 사용한다. 분리된 요소의 계산 목록은 비어 있다. 아직 제출 전인 장면에는 InvalidStateError가 발생할 수 있다.
- 모바일에서 지원 목록의 길이와 각 번호를 읽을 때마다 현재 장면을 조회한다. 전체 열거는 한 시점의 복사본이 아니다. 긴 목록에서의 순회 비용과 모든 브라우저의 확장 속성·객체 봉인 동작은 미검증이다.

## 키워드와 숫자

2026-12-29 · 0.1.0-draft · [계획](../../plan/c29-computed-keywords.md) · [확인한 값과 순서](evidence/c29-computed-keywords-2026-12-29/README.md)

```js
const style = getComputedStyle(element)
console.log(style.zIndex, style.fontWeight, style.getPropertyValue("pointer-events"))
console.log(style.borderStyle)
```

- 모바일 문서 장면의 z-index는 auto 또는 부호 있는 정수 문자열, font-weight는 1~1000의 숫자 문자열이다. cursor, pointer-events, isolation, direction, writing-mode, text-align, text-transform, text-overflow, word-break, line-break, overflow-wrap, white-space-collapse, text-wrap-mode, text-decoration-style, font-style, flex-direction, flex-wrap, object-fit 및 네 방향의 border-style은 [허용한 계산 키워드](../../crates/spinon-runtime/src/session/ua_cascade/dom_layout.rs)를 읽는다.
- border-style은 네 값이 모두 있으면 상·우·하·좌 순서로 중복을 줄인다. 예를 들어 상·하가 dotted이고 좌·우가 solid이면 `dotted solid`다. 개별 이름은 열거하고 축약형은 이름으로만 조회한다. 현재 조회할 수 없는 값은 빈 문자열이며 목록에서 뺀다. 분리한 요소도 같은 규칙을 따른다.
- JS 이름과 하이픈 표기를 모두 쓸 수 있다. getPropertyValue는 CSS 이름의 ASCII 대소문자를 구분하지 않는다. 속성 대입과 setProperty는 NoModificationAllowedError를 던진다. 인라인 선언의 편집 범위는 그대로다.
- 웹은 브라우저의 값을 사용한다. 모바일에서 임의의 URL·문자열, 복합 키워드 전체, 글꼴 선택 결과나 실제 글리프 모양은 이 계약에 포함하지 않는다.

## 모바일에서 지연 스타일을 기다리는 경우

0.1.0-draft · [지연 모듈](0106-v8-modules.md#지연-스타일과-모듈-평가) · [첫 실패와 재검사](evidence/c02-mobile-lazy-css-2026-12-30/README.md)

문서 GPU 호스트는 지연 스타일을 적용한 모듈의 평가 전에 [같은 조회 경로](../../crates/spinon-runtime/src/session/ua_cascade/dom_layout.rs)로 세대, 문서·표시 트리 버전과 배치·스타일 결과가 제출 장면과 일치하는지 확인한다. 아직 맞지 않거나 잠금을 얻지 못하면 다음 표시 프레임에 다시 시도한다. 종료, 작업자 부재 또는 해당 요청의 배치 실패가 확인되면 import를 거부한다. 이 처리는 동기 배치를 요청하지 않는다. JS가 이어서 문서를 바꾸거나 새 경합이 생긴 경우의 조회 오류는 기존과 같다.

## 글꼴 목록

2026-12-30 · 0.1.0-draft · [계획](../../plan/c29-font-family.md) · [화면과 비교 기록](evidence/c29-font-family-2026-12-30/README.md) · [인라인 변경](0153-inline-style.md#글꼴-목록)

```js
const style = getComputedStyle(box)
console.log(style.fontFamily, style['font-family'], style.getPropertyValue('FONT-FAMILY'))
```

- 웹은 브라우저에서 읽는다. 모바일 문서에서 세 값은 제출 장면의 계산된 이름 목록이다. 예를 들어 부모에게서 `Arial, "Times New Roman", 한글, sans-serif`를 상속하면 자식의 인라인 선언이 비어도 계산값에는 이 목록이 나온다. 부모와 다른 목록을 지정하거나 다시 상속하면 제출 뒤 같은 객체에서 바뀐 값을 읽는다. 실제로 선택한 글꼴 이름과 글자별 대체 결과는 제공하지 않는다.
- 일반 이름 `"serif"`는 일반 글꼴 키워드 `serif`와 구별한다. 한 식별자로 쓸 수 있는 일반 이름은 따옴표를 생략한다. 공백·쉼표가 든 이름은 큰따옴표로 감싸고 안의 큰따옴표와 역슬래시를 이스케이프한다. 번호와 순회에는 CSS 이름이 한 번 들어간다.
- display가 none이어도 계산값이 있으면 읽는다. 분리한 요소에서는 빈 문자열을 반환한다. 계산값에 쓰면 NoModificationAllowedError다. 문서와 제출 장면이 아직 맞지 않으면 InvalidStateError다. 지정하지 않은 기본 글꼴은 환경에 따른다.
- [조회 종류 10](../../crates/spinon-runtime/src/host/document/query.rs)의 번호 1은 글꼴 목록만 읽는다. 0과 1 외의 번호는 거부한다. [V8 연결](../../native/v8/src/spinon_v8.cc)에서 첫 응답의 JSON이 UTF-16 2,048단위를 넘으면 문서 조회 공통 한도인 16,777,216단위 안에서 한 번 다시 요청한다. 다시 제출 상태를 확인하고 두 번째 응답의 상태와 실제 길이만 쓴다. 한도를 넘거나 두 번째에도 버퍼가 부족하면 조회를 거부한다. 글꼴 이름의 길이는 위치·크기 조회에 영향을 주지 않는다.

## 이미지의 자연 크기와 표시 크기

2026-12-31 · 0.1.0-draft · R01, C14.1 일부 · [사전 비교](../../plan/r01-image-dimensions.md) · [앱과 화면 기록](evidence/r01-image-dimensions-2026-12-31/README.md)

```js
const img = document.createElement("img")
img.width = 42.8
img.height = 27
img.alt = "새 그림"
console.log(img.getAttribute("width"), img.naturalWidth) // "42", 0
```

- [HTMLImageElement](../../native/v8/src/spinon_dom_image.inc)는 HTML 이름공간에서 지역 이름이 img인 요소에 사용한다. createElement는 HTML 이름을 소문자로 바꾸며 createElementNS는 대소문자를 보존한다. 복제한 요소와 호스트에서 다시 찾은 요소도 이 인터페이스를 사용한다. 잘못된 수신자로 접근자를 호출하거나 HTMLImageElement를 직접 생성하면 TypeError다.
- alt는 문자열 속성을 반영하며 없으면 빈 문자열이다. width와 height 대입은 부호 없는 32비트 정수 변환 뒤 2,147,483,647을 초과하면 0을 기록한다. Symbol과 BigInt는 TypeError다. 변환 도중 확정된 다른 변경은 남는다. 속성 쓰기는 기존 문서 소유권을 따른다.
- 분리된 요소의 width와 height는 ASCII 공백과 선택적인 더하기 기호 다음의 십진 숫자열을 읽는다. 없거나 4,294,967,295를 넘으면 0이다. 예를 들어 `80%`의 읽기 값은 80이다. 연결한 문서의 [크기 힌트](0081-c04-12-root-html-default-runtime.md)는 별도로 CSS와 함께 계산한다.
- 배치에 참여한 이미지의 width와 height는 테두리와 패딩을 제외한 내용 상자의 CSS 픽셀 길이를 반올림한다. 읽기 전용 naturalWidth와 naturalHeight는 제출된 배치에 사용한 PNG의 원본 픽셀 크기다. object-fit으로 그린 영역이나 화면 배율을 곱한 크기와 구별한다. 원본이 없는 분리 요소의 자연 크기는 0이다.
- [문서 조회](../../crates/spinon-runtime/src/host/document/query.rs) 10의 번호 2는 HTML img만 받는다. [제출 장면](../../crates/spinon-runtime/src/session/ua_cascade/dom_layout.rs)과 일치하는 배치에서 같은 노드의 프레임과 원본 치수를 찾아 내용 너비·높이, 원본 너비·높이 순서의 배열을 반환한다. 현재 문서와 장면의 세대·버전이나 요청이 맞지 않으면 이전 값을 쓰지 않고 InvalidStateError로 알린다. 분리된 요소는 제출을 기다리지 않는다.
- 이 비교는 배치에서 디코딩한 로컬 PNG를 대상으로 한다. 모바일에서 해당 배치에 이미지 정보가 없는 연결 노드는 네 값이 0이다. display가 none인 요소와 분리한 요소에서 디코드한 원본의 치수를 유지하는 동작은 미지원이다. 외부 자원과 오류 처리, src URL 해석, Image 생성자와 decode는 이 계약에 포함하지 않는다.

## 그리지 않은 이미지

버전 `0.1.0-draft` · R01, C14.1 · [비교 기준](../../plan/r01-image-boxes.md) · [12행의 실행 기록](evidence/r01-image-boxes-2026-12-31/README.md)

```js
// 24×16 PNG에 display: block, visibility: hidden, width: 36px, height: 24px를 적용한 뒤 읽는다.
const img = document.getElementById("box")
const { x, y } = img.getBoundingClientRect()
console.log(x, y, img.width, img.height, img.naturalWidth, img.naturalHeight)
```

- [기준 입력](../../packages/cli/scripts/dom/imageboxes.js)에서 첫 숨김 단계는 24, 24, 36, 24, 24, 16이다. 한 축이 0이면 다른 축은 그대로 읽는다. 패딩과 테두리가 있는 52×36 상자에서 내용 크기는 30×14다. 같은 노드의 원본을 10×10으로 바꾸고 다시 표시해도 30×14가 유지된다.
- 모바일의 [배치 결과](../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout.rs)는 노드별 원본 너비와 높이를 정수로 남긴다. 전체 배치를 재사용할 때 프레임과 함께 공유한다. 원본 픽셀을 추가로 보관하지 않는다. 조회는 노드별 치수를 찾고 해당 배치의 프레임을 선형으로 찾는다. 아직 현재 장면을 제출하지 않았으면 InvalidStateError다.
- [그리기 목록 검사](../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/inline_png_cache.rs)는 숨긴 이미지와 한 축이 0인 이미지에 그리기 명령이 없음을 확인한다. 상자의 위치와 크기를 조회할 때도 인라인 조각과 변환의 기존 제한을 유지한다. 이 결과는 임의의 가려진 자손이나 display가 none인 이미지에 적용하지 않는다.
