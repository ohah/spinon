# 첫 릴리스 HTML 요소별 검증 범위

**계약 버전** `0.1.0-draft` · 검증 중인 제안 · 첫 공식 지원 버전 미정

2026-12-28의 [SC-HTML-001 실행](../internal/evidence/x16-html-matrix-2026-12-28/README.md)은 [출석 기록](../../packages/cli/examples/record/App.jsx)의 React 문서 빌드를 대상으로 한다. 웹은 React DOM과 Chrome, 모바일은 V8에서 실행하는 [문서 어댑터](../internal/0102-react-document.md)와 GPU 표면, OS 컨트롤을 사용한다. 모바일 관찰 환경은 Android AVD와 iOS Simulator다. [첫 릴리스 범위](../0003-web-surface.md#첫-공식-릴리스의-html-범위)의 요소 전체에 대한 공개 지원 판정은 남아 있다.

## 확인한 동작

| 입력 | 웹과 모바일에서 확인한 범위 | 남은 비교 |
| --- | --- | --- |
| div | 화면과 머리말을 묶고 CSS로 배치한다. 모바일 접근성 트리는 내부 상자 전부를 열거하지 않는다. | 기본 크기와 임의 중첩·겹침 |
| 텍스트 | 상태 값이 입력 73에서 저장 1회로 바뀌며 버튼 이름과 참가자 이름이 표시된다. | 글꼴·문자 종류별 글리프와 줄바꿈 |
| button | 저장 탭·비활성·중복 탭 차단과 OS 버튼 역할을 확인했다. [단일 버튼의 접근성 검사](../internal/evidence/s08-button-name-2026-12-28/README.md)에서 빈 aria-label이나 ASCII 공백뿐인 값은 본문을 사용한다. 본문도 없으면 이름 없이 역할을 유지한다. [뒤로 가기 지정](router.md#android-시스템-뒤로-가기)은 별도 입력이다. | 모바일 키보드 활성화, 포커스 순서와 Android 전환 직후의 일관성 |
| span | 저장 버튼의 자식이며 모바일에서는 버튼의 이름에 포함된다. | 인라인 조각·스타일 상속과 줄바꿈 |
| input | [필수 입력 검사](#한-줄-입력의-유효성), [포커스 이동](#한-줄-입력의-포커스), 한 줄 문자열 값과 [편집 이벤트](#편집-중인-입력과-이벤트), [선택 읽기](#한-줄-선택-읽기)와 [변경 알림](#선택-변경-알림), [범위 지정](#앱에서-선택-범위-지정), [읽기 전용](#읽기-전용-입력), [길이 제한](#한-줄-입력의-길이-제한), 저장 후 빈 값 복원, [Enter 키 표시](#enter-키-표시)와 [키보드 힌트](../internal/0109-document-controls.md#키보드-힌트)를 확인했다. [조합과 선택](../internal/0109-document-controls.md)에는 별도 제한이 있다. | 다양한 입력 종류, 선택 이벤트 |
| img | 출석 앱에서 로컬 PNG와 alt 이름을 확인했다. 웹의 naturalWidth는 192다. [별도 앱](../internal/evidence/r01-image-dimensions-2026-12-31/README.md)에서 [너비와 높이, 자연 크기](../internal/0142-layout-read.md#이미지의-자연-크기와-표시-크기)를 원본 교체와 복원 전후에 대조했다. [숨긴 경우와 빈 상자](../internal/0142-layout-read.md#그리지-않은-이미지)도 검사했다. | 자원 실패·대체 표시와 내재 크기 일반화 |
| p | 제목·상태·참가자 문단이 그려지고 상태에 따라 바뀐다. | 작성자 스타일을 제거한 기본 여백과 긴 문단 |
| a | 다시 쓰기 동작을 웹 링크, iOS AXLink, [Android 텍스트 범위](../internal/evidence/u08-android-link-2026-12-28/README.md)로 확인했다. [주소](#링크와-이미지-주소)와 [관계·본문](#링크-관계와-본문)을 대조했다. | 앱의 기준 주소, 외부 URL 정책과 기본 이동 |
| ul | 웹 목록과 모바일의 [한 열 목록](../internal/0109-document-controls.md#단순-목록)을 확인했다. | 중첩 구조·들여쓰기와 화면 읽기 탐색 |
| li | 웹 목록 표식, Android 행 정보, iOS의 그룹 안 좌표별 텍스트와 [두 행 재정렬](../internal/evidence/u08-lists-2026-12-28/README.md)을 확인했다. | 임의 표식·혼합 콘텐츠의 탐색과 발화 |

## 요소별 DOM 타입

2026-12-31 · 0.1.0-draft · [객체 생성 규칙](../internal/0109-document-controls.md#요소별-dom-객체) · [Chrome과 모바일 V8 실행](../internal/evidence/r01-element-types-2026-12-31/README.md)

모바일 문서에서 첫 릴리스의 HTML 요소를 아래 타입으로 구별할 수 있다. 모두 HTMLElement를 상속한다.

| 태그 | DOM 타입 |
|---|---|
| div | HTMLDivElement |
| span | HTMLSpanElement |
| p | HTMLParagraphElement |
| button | HTMLButtonElement |
| a | HTMLAnchorElement |
| ul | HTMLUListElement |
| li | HTMLLIElement |
| input | HTMLInputElement |
| img | HTMLImageElement |

```js
const item = document.createElement("LI")
const copy = item.cloneNode(false)
item instanceof HTMLLIElement // true
copy instanceof HTMLLIElement // true
copy instanceof HTMLUListElement // false
```

요소를 만들 때는 document.createElement를 사용한다. 생성자를 직접 호출하거나 new로 만들면 TypeError가 발생한다. 타입을 구별해도 링크의 기본 이동이나 버튼의 폼 제출 등 개별 기능은 위 표의 검증 범위를 따른다. 모바일에서 다른 이름공간으로 요소를 새로 만드는 기능은 제공하지 않는다.

## 링크 관계와 본문

2026-12-31 · 0.1.0-draft · [문서 규칙](../internal/0109-document-controls.md#링크의-관계와-본문) · [관찰 결과](../internal/evidence/r01-link-relations-2026-12-31/README.md)

링크의 rel 속성을 여러 단어로 편집할 때는 relList를 사용한다. classList와 별개의 목록이다. text는 링크 안에 중첩된 요소까지 포함한 본문을 반환한다.

```js
const link = document.createElement("a")
link.href = "/help"
link.rel = "noopener  noopener"
const relations = link.relList
relations.length // 1
relations.add("help")
link.rel // "noopener help"
relations.contains("help") // true
relations.supports("help") // false
link.text = "도움말"
link.textContent // "도움말"
```

React·Vue·Svelte의 모바일 문서 어댑터에서는 `<a href="/help" rel="noopener">도움말</a>`처럼 rel에 문자열을 전달한다. 본문은 자식으로 지정한다. 컴포넌트가 만든 요소는 렌더러를 통해 갱신한다. 이 예제의 관계 문자열을 설정해도 모바일에서 창을 열거나 외부 이동을 허용하지 않는다.

## 링크와 이미지 주소

2026-12-31 · 0.1.0-draft · [변환과 오류](../internal/0093-url.md#html-요소의-주소) · [Chrome과 모바일 실행](../internal/evidence/r01-link-address-2026-12-31/README.md)

주소 전체를 대입하면 HTML 속성에 원문이 남고, 프로퍼티는 해석할 수 있는 주소를 정규화해서 반환한다. 주소 일부를 변경하면 직렬화한 주소가 새 속성 값이 된다.

```js
const link = document.createElement("a")
link.href = "https://EXAMPLE.org:443/old"
link.getAttribute("href") // "https://EXAMPLE.org:443/old"
link.href // "https://example.org/old"
link.pathname = "/next"
link.hash = "top"
link.getAttribute("href") // "https://example.org/next#top"
String(link) // "https://example.org/next#top"

const icon = document.createElement("img")
icon.src = " image.png "
icon.getAttribute("src") // " image.png "
icon.src // 모바일의 빈 문서에서 "image.png"
```

웹은 페이지의 기준 주소를 사용한다. 모바일 지속 세션은 빈 HTML 문서와 같이 상대 경로를 절대 경로로 바꾸지 않는다. 해시만 지정한 경우에는 about:blank에 붙인다. 이 비교에는 외부 이동, 앱 경로 처리, 이미지 다운로드가 포함되지 않는다. 컴포넌트가 소유한 요소의 주소는 해당 컴포넌트의 href 또는 src로 갱신한다.

## 요소별 속성 읽기와 쓰기

2026-12-31 · 0.1.0-draft · [타입별 규칙과 범위](../internal/0109-document-controls.md#요소별-속성-변환) · [Chrome과 모바일 V8 대조](../internal/evidence/r01-html-attributes-2026-12-31/README.md)

DOM으로 만든 요소에서 프로퍼티에 대입한 값은 해당 HTML 속성에도 반영된다. 속성의 원문과 프로퍼티로 읽는 값이 다를 수 있다.

```js
const save = document.createElement("button")
save.setAttribute("disabled", "false")
save.disabled // true
save.disabled = false
save.hasAttribute("disabled") // false
save.type = "RESET"
save.type // "reset"
save.getAttribute("type") // "RESET"

const row = document.createElement("li")
row.setAttribute("value", "-12px")
row.value // -12
row.value = 3.8
row.getAttribute("value") // "3"
```

- 모바일에서 앱 렌더러가 만든 버튼은 컴포넌트의 name과 disabled로 갱신한다. 기존 DOM 참조로 변경된 값을 읽을 수 있다. 해당 노드에 직접 속성을 쓰려고 하면 InvalidCharacterError가 발생한다. 독립된 사본의 변경은 원본에 반영되지 않는다.
- 다른 종류의 요소에 전용 접근자를 호출하면 TypeError가 발생한다. 모바일 렌더러가 허용하는 [컴포넌트 속성](#속성과-이벤트)은 별도로 정한다.
- 웹에서는 브라우저가 폼 제출과 이미지 요청 같은 기본 동작을 처리한다. 모바일에서는 관련 설정을 읽고 쓸 수 있어도 폼 전송, 팝오버 표시, 이미지 후보 선택, 링크 이동이나 목록의 번호 배치를 보장하지 않는다.

## 이벤트 처리기 대입

2026-12-31 · 0.1.0-draft · [대상과 순서](../internal/0143-dom-events.md#이벤트-처리기-프로퍼티) · [Chrome과 모바일 비교](../internal/evidence/j12-event-handlers-2026-12-31/README.md)

클릭할 때 실행할 함수를 `onclick`에 대입한다. 함수를 바꿔도 다른 리스너와의 실행 순서는 유지된다.

```js
const button = document.createElement("button")
const log = []
button.onclick = () => log.push("처음")
button.addEventListener("click", e => log.push(e.defaultPrevented))
button.onclick = () => false
button.click()
button.onclick = null
button.click()
console.log(log) // [true, false]
```

첫 클릭에서 처리기가 false를 반환해 취소 상태를 남긴다. 두 번째에는 처리기를 지웠으므로 일반 리스너만 실행한다. 같은 함수를 두 방식으로 등록했다면 해제도 각각 해야 한다. 모바일은 문자열로 대입한 코드를 실행하지 않는다. HTML 요소, 문서, 전역 객체에 정의된 이름이 서로 다르며 잘못된 대상에 접근자를 호출하면 TypeError가 발생한다.

## 스크립트에서 클릭 호출

2026-12-31 · 0.1.0-draft · [전파와 제한](../internal/0144-button-click.md#스크립트로-호출한-클릭) · [Chrome과 모바일 비교](../internal/evidence/j12-script-click-2026-12-31/README.md)

모바일 지속 세션에서는 HTMLElement.click()으로 DOM 리스너를 동기 호출한다. 스크립트가 만든 이벤트이므로 isTrusted는 거짓이다.

```js
const button = document.createElement("button")
const clicks = []
button.addEventListener("click", event => {
  clicks.push(event.isTrusted)
  button.click() // 같은 요소가 이미 처리 중이므로 중복 호출하지 않는다.
})
button.click()
button.disabled = true
button.click()
clicks // [false]
```

모바일에서 이 메서드는 플랫폼이 승인하는 버튼과 내부 링크의 프레임워크 처리기를 실행하지 않는다. React의 onClick이나 Vue·Svelte의 클릭 처리기가 필요하면 공통 동작을 함수로 분리해 명시적으로 호출한다. 웹은 각 브라우저와 프레임워크의 이벤트 경로를 따른다. 모바일에서 키보드 포커스, 체크 상태 변경, 폼 제출, 외부 이동 같은 기본 동작은 이 호출에 연결하지 않는다.

## 전환의 시작과 끝

2027-01-02 · 내부 0.1.0-draft · [동작 계약](../internal/0081-c04-12-root-html-default-runtime.md#전환의-이벤트) · [Chrome과 모바일 비교](../internal/evidence/c24-transition-events-2027-01-02/README.md)

닫히는 모습을 모두 보여준 뒤에 요소를 지우려면 `transitionend`를 기다린다.

```jsx
<div className={closing ? "toast closing" : "toast"}
  onTransitionEnd={event => event.propertyName === "opacity" && remove()}>저장했습니다</div>
```

| 이벤트 | 오는 때 | elapsedTime |
| --- | --- | --- |
| transitionrun | 전환이 생겼을 때. 지연이 남았어도 온다 | 0, 음수 지연이면 이미 지난 시간 |
| transitionstart | 지연이 끝나 값이 바뀌기 시작할 때 | transitionrun과 같다 |
| transitionend | 끝 값에 닿았을 때 | 전환 시간 |
| transitioncancel | 되돌리거나 숨기거나 지웠을 때 | 취소할 때까지 지난 시간 |

- 속성마다 따로 온다. 여러 속성을 함께 바꾸면 `propertyName`으로 하나를 고른다. `margin` 같은 줄임 속성은 `margin-top`처럼 나뉜 이름으로 온다.
- React는 `onTransitionRun`, `onTransitionStart`, `onTransitionEnd`, `onTransitionCancel`, Vue는 `@transitionend`, Svelte는 `ontransitionend`처럼 받는다. 자식에서 난 이벤트도 부모의 처리기에 오므로 `event.target`을 확인한다. 모바일의 처리기에는 원래 TransitionEvent가 온다.
- 도중에 취소하면 `transitionend`는 오지 않는다. 전환 시간이 0이거나 값이 그대로여도 오지 않는다. 지우는 일을 반드시 해야 하면 `transitioncancel`이나 시간 제한을 함께 쓴다.
- `::before`와 `::after`의 전환은 그것을 가진 요소에서 나고 `pseudoElement`로 구별한다.

## 터치와 활성 표시

`0.1.0-draft` · [모바일 탭의 처리 순서](../internal/0143-dom-events.md#터치로-활성화한-경로) · [플랫폼 비교](../internal/evidence/c20-tap-state-2026-12-30/README.md)

```css
.actions:active button:active ~ .status { background: lime }
```

```js
button.addEventListener('click', event => {
  const target = event.currentTarget
  console.log(target.matches(':active'), target.closest('.actions:active'))
})
```

- 모바일 문서 앱이 한 손가락 탭을 승인하면 적중한 요소와 연결된 조상에 `:active`가 일치한다. 클릭을 받을 버튼 안의 자식에 닿아도 버튼은 이 경로에 포함된다. 비활성 버튼은 표시가 바뀌어도 클릭을 받지 않는다. 드래그로 취소된 접촉은 탭을 만들지 않는다.
- `querySelectorAll(':active')` 결과를 보관하면 호출할 때의 목록이 남는다. 표시 해제 후 다시 검색하면 활성 경로가 사라진다. 잘못된 문법에는 [일반 선택자 오류 규칙](../internal/0140-selectors.md)을 적용한다.
- 웹은 브라우저의 입력 방식을 따른다. Chrome에서 마우스를 눌렀을 때와 터치를 마쳤을 때의 일치 시점은 달랐다. 접근성 동작과 JS 호출은 모바일에서 새 터치 표시를 시작하지 않는다. 눌러 둔 시간과 실제 기기의 표시 시간은 보장하지 않는다.

## 한 줄 입력의 포커스

2026-12-30 · 내부 0.1.0-draft · [편집기와 문서](../internal/0109-document-controls.md#입력-사이의-포커스-이동) · [Chrome과 모바일 비교](../internal/evidence/j12-editor-focus-2026-12-30/README.md)

한 줄 텍스트 입력의 포커스를 document.activeElement로 확인한다. 모바일은 화면에 표시한 입력 중 마지막으로 포커스를 확인한 요소를 돌려준다. 활성 입력이 없으면 body, body가 없으면 문서 요소를 반환한다. 둘 다 없으면 null이다.

```js
document.addEventListener('focusin', event => {
  console.log(event.target, event.relatedTarget, document.activeElement)
})
```

| 상황 | 이벤트가 발생하는 순서 | relatedTarget | activeElement |
| --- | --- | --- | --- |
| 첫 입력 A에 진입 | A의 focus와 focusin | null | A |
| A에서 B로 이동 | A의 blur와 focusout | B | body 또는 문서 요소 |
| 이어서 B에 진입 | B의 focus와 focusin | A | B |
| 입력 바깥으로 이동 | B의 blur와 focusout | null | body 또는 문서 요소 |

- focusin과 focusout은 문서까지 버블링한다. focus와 blur를 문서에서 받으려면 캡처 옵션을 사용한다. 같은 입력을 다시 누르거나 글자를 입력하면 포커스 알림이 늘지 않는다.
- React에서는 `<input onFocus={enter} onBlur={leave} />`, Vue에서는 `<input @focus="enter" @blur="leave" />`, Svelte에서는 `<input onfocus={enter} onblur={leave} />`로 받는다. 모바일의 처리기에는 해당 입력을 가리키는 원래 FocusEvent가 온다. 웹에서는 프레임워크의 기존 이벤트를 받는다.
- 읽기 전용 입력도 포커스를 받을 수 있다. 비활성 입력, 제거된 입력에는 새 포커스를 보내지 않는다. 앱이 만든 FocusEvent를 dispatchEvent로 보내도 활성 입력은 바뀌지 않는다. relatedTarget은 EventTarget 또는 null이어야 하며 다른 값은 TypeError다.
- 모바일의 범위는 OS가 관찰한 한 줄 텍스트 입력이다. 버튼·링크의 활성 상태, 스크립트의 focus()·blur(), 키보드 순회, 입력이 사라질 때의 이벤트 순서와 실기기 동작은 남아 있다.

## 포커스 선택자

2026-12-30 · 내부 0.1.0-draft · [동작 계약](../internal/0109-document-controls.md#포커스에-따른-스타일) · [웹과 모바일 앱](../internal/evidence/c20-editor-state-2026-12-30/README.md)

편집 가능한 한 줄 입력과 읽기 전용 한 줄 입력에 포커스가 오면 `:focus`와 `:focus-visible`이 일치한다. 입력을 감싸는 요소를 강조하려면 `:focus-within`을 쓴다.

```css
.field:focus-within { background-color: #edf5ff; }
input:focus ~ .hint { color: #16458a; }
input:focus-visible ~ .marker { background-color: #2049bf; }
```

```js
document.addEventListener('focusin', event => {
  const field = event.target.closest('.field:focus-within')
  if (field) console.log(field.querySelector('input:focus') === event.target)
})
```

- 같은 영역의 두 입력 사이에서 blur와 focusout을 처리할 때는 어느 입력도 `:focus`에 일치하지 않는다. 공통 조상은 계속 `:focus-within`에 일치한다. 두 입력의 바깥을 누르면 공통 조상의 표시도 사라진다.
- `querySelectorAll()`로 저장한 결과의 항목은 이동 전 상태를 유지한다. 현재 상태는 다시 검색하거나 `matches()`로 확인한다. 잘못된 문법은 [선택자 조회 규칙](../internal/0140-selectors.md)에 따라 거부한다.
- 한 줄 입력에서 관찰한 결과다. 버튼의 포커스 표시, 하드웨어 키보드의 이동 순서, 실기기에서 기본 강조선이 같은지는 확인하지 않았다.

## 필수 입력과 선택 입력

2026-12-31 · 0.1.0-draft · [폼 요소 판정](../internal/0109-document-controls.md#필수-여부와-선택자) · [세 프레임워크 비교](../internal/evidence/c20-required-2026-12-31/README.md)

한 줄 입력에 반드시 값을 받아야 한다는 표시를 붙이려면 required를 켠다. 상태에 따라 안내 문구의 색을 바꾸거나 앱 코드에서 확인할 수 있다.

```jsx
<div>
  <input type="text" aria-label="참가 코드" required={needsCode} value={code}
    onChange={event => setCode(event.target.value)} />
  <p className="hint">참가 코드</p>
</div>
```

```css
input:required ~ .hint { color: #983b00; }
input:optional ~ .hint { color: #294969; }
```

- React에서는 불리언을 전달한다. Vue와 Svelte에서는 값 없이 적은 required도 참이다. false, null, undefined는 속성을 제거한다. 모바일 문서 앱에서 문자열 "false"를 전달하거나 버튼에 required를 넘기면 TypeError가 발생한다.
- 입력에 값이 있거나 읽기 전용 또는 비활성 상태여도 필수 여부는 유지된다. 현재 상태는 `field.required` 또는 `field.matches(':required')`로 읽는다. 속성을 직접 지정할 때 `setAttribute('required', 'false')`는 속성이 있으므로 참이다.
- 모바일 앱에서는 [checkValidity()](#한-줄-입력의-유효성)로 다음 단계로 이동할지 결정할 수 있다. 자동 제출 차단과 브라우저의 유효성 안내창은 제공하지 않는다.

## 한 줄 입력의 유효성

2026-12-31 · 0.1.0-draft · [상태와 이벤트](../internal/0109-document-controls.md#유효성-조회와-검사) · [앱에서 입력하고 지우기](../internal/evidence/c20-validity-2026-12-31/README.md)

필수 입력이 비어 있으면 오류를 표시하고, 다시 적으면 오류를 지울 수 있다. 다음은 앱의 확인 버튼 처리기에서 실행하는 예다.

```js
const field = document.getElementById('code')
if (field.checkValidity()) {
  goToNextStep()
} else if (field.validity.valueMissing) {
  showMessage('코드를 입력하세요')
}
```

```css
input:invalid ~ .hint { color: #bf2146 }
input:valid ~ .hint { color: #087451 }
```

앱에서 중복 여부를 확인한 뒤에는 검사 결과가 바뀔 때마다 문구를 갱신한다. 빈 문자열을 주면 앱이 지정한 오류만 해제한다.

```js
field.setCustomValidity(duplicate ? '이미 사용 중인 코드입니다.' : '')
if (!field.checkValidity()) {
  showMessage(field.validationMessage)
}
```

다음 표는 앱이 오류를 지정하지 않은 일반 텍스트 입력의 결과다.

| 입력 상태 | willValidate | validity.valueMissing | validity.valid | 일치하는 선택자 | checkValidity() |
| --- | --- | --- | --- | --- | --- |
| 필수이고 비어 있음 | 참 | 참 | 거짓 | :invalid | 거짓 |
| 필수이고 한 글자 이상 있음 | 참 | 거짓 | 참 | :valid | 참 |
| 선택 입력이고 비어 있음 | 참 | 거짓 | 참 | :valid | 참 |
| 읽기 전용 또는 비활성 | 거짓 | 거짓 | 참 | 없음 | 참 |

- `validity`는 같은 입력에서 같은 객체를 돌려준다. 보관한 객체도 현재 상태를 읽는다. 편집 콜백에서는 지금 들어온 글자를 사용한다. 한 칸의 공백이나 숫자 0도 값이 있는 경우다.
- 속성을 읽거나 선택자를 조회하면 이벤트가 발생하지 않는다. `checkValidity()`가 실패하면 입력에 `invalid` 이벤트가 한 번 발생한다. 부모에서 받으려면 `addEventListener('invalid', listener, true)`로 캡처한다. 버블링하지 않는다. 처리기가 이벤트를 취소하거나 입력을 채워도 실패한 호출은 거짓을 반환한다.
- 모바일 문서 앱은 React·Vue·Svelte의 한 줄 텍스트 입력을 대상으로 한다. 입력을 표시하는 예는 [필수 입력](#필수-입력과-선택-입력)을 참고한다. 웹은 브라우저의 제약 검증 API를 사용한다.
- 모바일에서 직접 만든 DOM의 문자열 입력에서 정규식 패턴이나 길이 하한 등 [지원 범위 밖의 조건](../internal/0109-document-controls.md#유효성-조회와-검사)을 판정하면 `NotSupportedError`가 발생한다. 잘못된 수신자나 `new ValidityState()`는 `TypeError`다. 유효성 상태는 `valueMissing`, `typeMismatch`, `customError`, `valid`를 제공한다. 브라우저 안내창과 폼 전체의 제출 처리는 남아 있다.
- [앱 오류](../internal/evidence/c20-custom-validity-2026-12-31/README.md)를 지정하면 `validity.customError`는 참이고 `validity.valid`는 거짓이다. 값이 바뀌어도 오류는 유지한다. 문구를 지정하거나 지우는 것만으로 이벤트가 발생하지 않는다. 대상에서 제외되면 오류를 보존하지만 `validationMessage`는 빈 문자열이고 `checkValidity()`는 참이다. 다시 검사 대상이 되면 같은 문구를 읽을 수 있다. 복제한 입력에는 오류가 복사되지 않는다.
- 검사 대상이면 앱이 지정한 문구를 먼저 표시한다. 값 누락만 남으면 모바일에서는 “이 입력란을 작성하세요.”를 돌려준다. 웹에서는 브라우저와 언어에 따라 다르다. 오류가 없으면 빈 문자열이다. 앱 문구의 CRLF와 CR은 LF로 읽는다. 공백 한 칸도 오류다. 인수를 생략하면 `TypeError`, 모바일에서 UTF-16 1,048,576단위나 문서 전체 한도를 넘으면 `QuotaExceededError`가 발생한다.

## 주소 입력의 형식 확인

2027-01-01 · 0.1.0-draft · [검사 조건](../internal/0109-document-controls.md#주소-형식-오류) · [Chrome과 모바일 비교](../internal/evidence/c20-url-validity-2027-01-01/README.md)

직접 만든 DOM의 주소 입력에서 상대 경로는 형식 오류다. 선택 입력을 비우면 그 오류는 사라진다. 필수 입력을 비우면 `valueMissing`으로 구별할 수 있다.

```js
const address = document.createElement('input')
address.type = 'url'
const state = address.validity
address.value = '../help'
if (state.typeMismatch) showMessage(address.validationMessage)
address.value = 'https://example.org/help'
address.checkValidity() // true
```

검사 대상인 입력에 형식 오류가 있으면 `:invalid`와 일치한다. 앱 문구가 없으면 모바일에서 “URL을 입력하세요.”를 반환한다. 읽기 전용이나 비활성 입력의 `typeMismatch`도 읽을 수 있다. 이 경우 기본 문구와 이벤트는 없고 `checkValidity()`는 참이다. 웹은 브라우저의 문구와 판정을 사용한다.

주소에 접속하거나 안전성을 판정하지 않는다. 예를 들어 메일 주소에 쓰는 `mailto:`도 URL이 될 수 있다. HTTP 요청에 필요한 스킴과 호스트는 해당 API에서 별도로 제한한다. 모바일 OS 키보드와 폼 전송은 이 예제의 범위 밖이다.

## 이메일 주소와 목록 검사

2027-01-01 추가 · 0.1.0-draft · [모바일 문서 계약](../internal/0109-document-controls.md#이메일-입력과-주소-목록) · [Chrome과 모바일 V8 비교](../internal/evidence/c20-email-validity-2027-01-01/README.md)

직접 만든 DOM 입력으로 이메일 주소 형식을 확인할 수 있다. 여러 주소를 허용하면 쉼표로 구분하고 각 주소 양 끝의 HTML 공백을 없앤다.

```js
const recipients = document.createElement('input')
recipients.multiple = true
recipients.type = 'email'
recipients.value = ' a@example.org , b@example.org '
console.log(recipients.value) // a@example.org,b@example.org
console.log(recipients.checkValidity()) // true
recipients.value = 'a@example.org,'
console.log(recipients.validity.typeMismatch) // true
console.log(recipients.matches(':invalid')) // true
```

빈 항목을 포함한 목록은 형식 오류다. 전체가 빈 값이면 형식 오류는 없고 필수 입력에서만 값 누락이 된다. 앱의 오류 문구가 없으면 모바일은 형식 오류에 “이메일 주소를 입력하세요.”를 표시할 수 있도록 반환한다. 웹의 안내 문구는 브라우저와 언어에 따라 다르다.

이메일 입력에서 `multiple`을 쓰거나 제거하면 현재 값은 이후 `defaultValue`를 바꿔도 유지된다. 기본값을 계속 따르게 하려면 예제처럼 이메일 종류를 지정하기 전에 목록 여부를 정한다. 문자 선택 범위를 지정하면 `InvalidStateError`가 발생한다. 검사 대상은 ASCII 주소 형식으로 한정한다. 주소의 수신 가능성은 확인하지 않는다. 모바일 문서 앱의 [키보드 종류](#키보드-선택)는 별도 설정이다.

## 편집 가능 여부와 안내 문구

2026-12-30 · 0.1.0-draft · [입력 처리 규칙](../internal/0109-document-controls.md#편집-가능-여부와-안내-문구) · [화면과 조회 결과](../internal/evidence/c20-editor-eligibility-2026-12-30/README.md)

텍스트 입력이 편집 가능하면 `:read-write`, 읽기 전용이거나 비활성이면 `:read-only`에 일치한다. 읽기 전용 입력도 `:enabled`에 일치할 수 있다. 비활성 여부는 `:disabled`로 따로 확인한다.

```css
input:read-write ~ .status { color: #145a37; }
input:read-only ~ .status { color: #424857; }
input:placeholder-shown ~ .hint { background-color: #fff2b1; }
```

```js
document.addEventListener('input', event => {
  const field = event.target
  if (field.matches('input:read-write')) {
    console.log(field.matches(':placeholder-shown'))
  }
})
```

- 한 줄 입력의 값이 비었고 placeholder 속성이 있으면 안내 문구 선택자가 일치한다. 빈 placeholder도 속성이 있다. 값이 공백 한 칸이면 일치하지 않는다. 읽기 전용이거나 비활성인 입력도 이 기준을 따른다.
- 모바일에서 첫 글자를 입력한 처리기는 앱이 값을 다시 지정하기 전부터 새 값으로 안내 문구 상태를 읽는다. 앱이 확정한 값으로 다음 화면을 그린다. 속성 선택자 `[value]`는 문서에 저장한 속성을 읽는다.
- `querySelectorAll()`로 저장한 목록은 고정된다. 현재 일치 여부는 다시 검색하거나 `matches()`로 확인한다. 문법이 잘못되면 [선택자 조회 규칙](../internal/0140-selectors.md)에 따라 예외가 발생한다.
- 이 동작은 텍스트 입력의 상태를 검사한다. 안내 문구 자체의 모양을 꾸미는 `::placeholder`, 여러 줄 편집기, 임의 HTML 편집은 범위 밖이다.

## 편집 중인 입력과 이벤트

2026-12-30 · 내부 0.1.0-draft · [한 줄 입력 계약](../internal/0109-document-controls.md#편집-이벤트-전달) · [플랫폼별 기록](../internal/evidence/j12-editor-input-2026-12-30/README.md)

React의 onChange, Vue의 @input, Svelte의 oninput에서 편집 중인 요소를 읽는다. 다음 React 예제에서 첫 글자로 숫자 1을 입력하면 새 글자를 선택한다. 다음에 숫자 2를 입력하면 값은 2가 된다.

```jsx
function Code() {
  const [code, setCode] = useState('')
  return <input type="text" value={code} onChange={event => {
    const input = event.currentTarget
    const raw = event.nativeEvent ?? event
    if (!raw.isComposing && input.value === '1') {
      input.setSelectionRange(0, 1, 'backward')
    }
    setCode(input.value)
  }} />
}
```

- 모바일에서 OS 편집을 받으면 target과 currentTarget이 같은 HTMLInputElement를 가리킨다. value는 처리 중인 문자열이다. selectionStart, selectionEnd, selectionDirection을 직접 읽거나 바꿀 수 있다. 처리 도중 지정한 선택은 앱이 같은 편집값을 반영할 때 함께 적용된다. 값 자체를 바꿀 때는 앱 상태를 갱신한다.
- 이벤트가 끝나면 원본의 currentTarget은 null이다. 나중에 사용할 값과 위치는 처리기 안에서 복사한다. target은 이후에도 갱신될 수 있는 요소다. 웹 React에서는 원본 이벤트를 nativeEvent로 읽는다.
- 모바일의 input은 취소할 수 없다. stopPropagation은 다음 조상으로 전파되는 것을 막는다. 조합 중인지 확인하려면 isComposing을 사용한다. 모바일에서 OS 편집의 data는 null이고 inputType은 빈 문자열이다. 입력한 키나 붙여넣기 여부를 이 필드로 판정할 수 없다.
- 웹 Vue와 Svelte에서 앱이 직접 보낸 input은 처리기에도 도착했다. 모바일의 합성 이벤트는 DOM 리스너만 호출한다. 웹 Svelte는 전파를 중단한 뒤 화면에 남은 값과 앱 상태가 다를 수 있다. 두 차이는 [실행 기록](../internal/evidence/j12-editor-input-2026-12-30/README.md)에 담았다.

## 한 줄 선택 읽기

2026-12-30 추가 · 0.1.0-draft · [예제 앱](../../packages/cli/scripts/selection-read/App.jsx) · [두 모바일 편집기의 기록](../internal/evidence/u06-selection-read-2026-12-30/README.md)

한 줄 텍스트 입력의 selectionStart와 selectionEnd는 UTF-16 단위의 시작과 끝이다. 두 값이 같으면 그 자리에 커서가 있다. 선택 방향과 관계없이 시작이 끝보다 앞서거나 같다.

```js
const input = document.getElementById('code')
input.setSelectionRange(1, 3, 'backward')
const start = input.selectionStart
const end = input.selectionEnd
const direction = input.selectionDirection
// a💙bc에서 요청 직후에는 1, 3, 'backward'를 읽는다.
input.selectionStart = 4
// 시작이 끝을 넘으면 4에 커서를 둔다.
```

- selectionDirection에 forward, backward를 지정할 수 있다. 그 밖의 문자열은 none으로 처리한다. 모바일은 [편집기 응답과 포커스](#선택-방향과-포커스)에 따라 표시 방향을 정한다.
- 선택이나 커서가 이동하면 모바일 앱은 UI 스레드에서 전달받은 최근 위치를 읽는다. 입력 처리 중에는 그 편집과 함께 전달된 위치가 우선이다. [모바일 편집 이벤트](#편집-중인-입력과-이벤트) 안에서는 event.target으로도 같은 노드를 읽는다.
- selectionEnd를 시작보다 작게 설정하면 새 끝에 커서를 둔다. 읽기 전용에서도 선택을 읽을 수 있다. [선택할 수 없는 종류](#종류별-입력-선택)에서는 세 조회가 null이고, 값을 쓰면 InvalidStateError가 발생한다. 입력이 아닌 요소를 수신 객체로 쓰면 TypeError가 발생한다.
- 다른 입력 종류와 여러 줄에 걸친 선택은 검증 범위에 포함하지 않는다.

## 선택 방향과 포커스

2026-12-30 추가 · 0.1.0-draft · [모바일 계약](../internal/0109-document-controls.md#선택-위치의-관측) · [Chrome과 두 모바일 앱의 비교](../internal/evidence/u06-direction-2026-12-30/README.md)

한 줄 입력의 값이 a💙bc일 때 다음 코드는 하트 하나를 뒤에서 앞으로 선택한다.

```js
const input = document.querySelector('input')
input.setSelectionRange(1, 3, 'backward')
console.log(input.selectionDirection) // backward
input.setSelectionRange(1, 3, 'backward') // 같은 선택을 반복하면 알림이 늘지 않는다.
```

- 편집기가 같은 값의 같은 범위를 다시 알려오면 요청한 방향을 유지한다. 같은 양끝에서 앱이 방향만 바꾸면 select와 selectionchange가 각각 한 번 온다. 위 선택에 7을 입력하면 a7bc가 되고 커서는 UTF-16 위치 2로 이동한다.
- 커서만 놓는 경우에 backward를 요청하면 포커스가 없는 입력에서는 backward, 포커스가 있는 입력에서는 forward로 읽힌다. 모바일은 마지막으로 전달받은 포커스 상태를 사용한다.
- 사용자가 다른 범위로 옮기면 Android에서 기준점이 커서 뒤에 있을 때 backward, 그 밖에는 none이다. Android에서 기준점과 커서를 서로 뒤바꾼 경우에도 실제 순서를 따른다. iOS는 문서 순서만 알려 주므로 새 범위의 방향을 none으로 읽는다. iOS에서 같은 양끝을 유지한 채 사용자가 방향만 바꾸는 경우는 판별할 수 없다.

## 선택 변경 알림

2026-12-30 추가 · 0.1.0-draft · [구현과 한계](../internal/0109-document-controls.md#선택-변경-알림) · [웹과 모바일 비교](../internal/evidence/u06-selection-events-2026-12-30/README.md)

커서만 움직인 경우까지 추적하려면 한 줄 입력에 selectionchange 리스너를 등록한다. 처리기에서 그 시점의 UTF-16 위치를 읽는다.

```js
const input = document.querySelector('input')
input.addEventListener('selectionchange', event => {
  const field = event.target
  console.log(field.selectionStart, field.selectionEnd)
})
input.select()
```

- select()는 문자열 전체를 선택하고 undefined를 반환한다. 모바일에서는 새로 키보드를 열거나 포커스를 요청하지 않는다. [문자 선택을 지원하는 입력](#종류별-입력-선택)에 적용한다. 다른 종류의 입력은 그대로 두고 입력이 아닌 객체로 호출하면 TypeError가 발생한다.
- 앱이 위치나 방향을 바꾸면 select와 selectionchange를 비동기로 받는다. 같은 범위와 방향을 다시 지정하면 알림이 늘지 않는다. 두 번 연달아 바꾸면 select는 두 번, 대기 중이던 selectionchange는 한 번 받을 수 있다.
- 편집기에서 왼쪽 키로 커서만 움직이면 selectionchange가 온다. 다음 문자를 입력해 커서가 움직이면 input 뒤에 selectionchange가 온다. 편집기에서 범위를 펼치면 select도 온다.
- 전체 선택에서 Chrome은 select를 먼저 보내고 두 모바일은 selectionchange를 먼저 보냈다. 두 이벤트의 상대 순서에 의존하지 않는다. 문서 전체의 선택이나 앱이 값 속성만 바꿨을 때의 알림은 여기서 다루지 않는다.

## 입력 프로퍼티와 속성

2026-12-31 추가 · 0.1.0-draft · [29개 프로퍼티와 예외](../internal/0109-document-controls.md#html-공통-속성과-입력-속성) · [비교 결과](../internal/evidence/u06-input-properties-2026-12-31/README.md)

앱의 한 줄 입력에서 이벤트를 받으면 `event.currentTarget`으로 현재 이름, 안내 문구, 읽기 전용 여부와 키보드 힌트를 읽을 수 있다. 앱 렌더러가 관리하는 값은 앱 상태에서 갱신한다. 직접 생성한 입력은 프로퍼티에 대입해 HTML 속성을 바꿀 수 있다.

```js
const field = document.createElement('input')
field.name = 'query'
field.placeholder = '검색어'
field.inputMode = 'TeXt'
field.enterKeyHint = 'SeArCh'
field.setAttribute('readonly', 'false')
console.log(field.readOnly) // true
field.readOnly = false
console.log(field.hasAttribute('readonly')) // false
console.log(field.enterKeyHint, field.getAttribute('enterkeyhint')) // search SeArCh
```

불리언 속성은 속성이 있으면 참이다. 키보드 힌트는 프로퍼티에서 소문자로 읽고 `getAttribute`로 원문을 얻는다. 여기서 직접 만든 입력은 DOM 변환 예제다. 모바일 OS 편집기를 사용하려면 [문서 앱의 한 줄 입력](#읽기-전용-입력)을 쓴다. 숫자나 암호 등 다른 입력 종류를 표시하거나 길이 제한과 폼 유효성 검사를 실행하는 기능은 이 예제에서 다루지 않는다.

## 숫자 입력의 범위와 간격

2027-01-01 · 0.1.0-draft · [검사 계약](../internal/0109-document-controls.md#숫자-입력의-범위와-간격) · [Chrome과 두 모바일 V8](../internal/evidence/c20-number-validity-2027-01-01/README.md)

```js
const field = document.createElement('input')
field.type = 'number'
field.min = '0'
field.max = '2'
field.step = '0.5'
const state = field.validity
field.value = '0.3'
state.stepMismatch         // true
field.matches(':in-range') // true
field.matches(':invalid')  // true
field.step = '0.1'
field.checkValidity()      // true
field.valueAsNumber = 3
state.rangeOverflow        // true
field.matches(':out-of-range') // true
```

값이 최솟값보다 작으면 `rangeUnderflow`, 최댓값보다 크면 `rangeOverflow`가 참이다. 유효한 최솟값, value 속성, 0 순으로 간격의 기준을 정한다. 간격은 기본 1이며 `any`면 검사하지 않는다. `stepMismatch`는 범위 안에서도 발생할 수 있다. 빈 값은 간격과 경계 오류가 없고 `required`이면 값 누락으로 실패할 수 있다.

입력을 담은 `fieldset`의 `disabled` 프로퍼티는 같은 이름의 불리언 속성과 연결된다. 이 설정은 첫 `legend`의 자손을 제외한 안쪽 입력을 검사 대상에서 뺀다. 그동안 `checkValidity()`는 참을 반환하고 `validationMessage`는 빈 문자열이다. 검사 대상에서 빠져도 개별 범위 오류는 읽을 수 있다. 입력의 `pattern`과 `minlength`는 number에 적용하지 않는다.

모바일에서는 앱의 오류 문구가 우선하며 기본 문구는 한국어로 제공한다. 브라우저별 문구와 숫자 표시는 다를 수 있다. 직접 만든 DOM에서는 유효하지 않은 문자열을 대입하면 현재 값이 비워져 `badInput`은 거짓이다. OS 숫자 키보드에서 조합 중인 값, 날짜·시각과 range의 검사, 증감 메서드는 별도 범위다.

## 숫자 입력의 문자열과 숫자

2027-01-01 추가 · 0.1.0-draft · [모바일 문서 계약](../internal/0109-document-controls.md#숫자-입력의-현재-값) · [Chrome과 두 모바일 V8의 기록](../internal/evidence/u06-number-value-2027-01-01/README.md)

```js
const input = document.createElement('input')
input.type = 'number'
input.defaultValue = '01.20e2'
input.value          // '01.20e2'
input.valueAsNumber  // 120
input.value = '+1'
input.value          // ''
Number.isNaN(input.valueAsNumber) // true
input.valueAsNumber = -0
input.value          // '0'
input.defaultValue   // '01.20e2'
```

일반 DOM에서 문자열 대입은 앞뒤 공백, 줄바꿈, 맨 앞의 +와 유한한 수로 변환할 수 없는 값을 빈 문자열로 만든다. 유효한 문자열은 표기를 유지한다. 이번 기준인 Chrome 159에서는 `1.e2`를 허용하고 `1.`은 비운다. 숫자 대입은 인수를 먼저 수로 변환한다. NaN은 값을 비우고 무한대, Symbol, BigInt는 TypeError를 낸다. 숫자를 쓸 수 없는 text 등은 읽을 때 NaN, 쓸 때 InvalidStateError다.

두 모바일 V8에서 날짜·시각과 range의 숫자 변환은 NotSupportedError다. 값 대입은 input이나 change를 보내지 않는다. [범위와 간격](#숫자-입력의-범위와-간격)은 별도로 확인했다. OS 숫자 키보드와 증감 버튼은 이 비교에 포함하지 않았다.

## 입력 종류 전환과 속성 값

2027-01-01 추가 · 0.1.0-draft · [모바일 문서 계약](../internal/0109-document-controls.md#입력-종류를-바꿀-때의-값) · [Chrome과 두 모바일 V8의 기록](../internal/evidence/u06-input-modes-2027-01-01/README.md)

직접 만든 DOM 입력을 hidden, button, submit, reset, image, checkbox 또는 radio로 바꾸면 직접 대입한 비어 있지 않은 값이 `value` 속성에 남는다. 현재 값이 비어 있거나 초기값을 따르고 있었다면 기존 속성을 그대로 쓴다. 다시 문자 입력으로 바꾼 뒤에는 기본값이 바뀔 때 현재 값도 따라간다.

```js
const field = document.createElement('input')
field.defaultValue = '처음'
field.value = '수정'
field.type = 'hidden'
console.log(field.getAttribute('value')) // 수정
field.type = 'checkbox'
field.removeAttribute('value')
console.log(field.value, field.hasAttribute('value')) // on false
field.value = ''
console.log(field.value === '') // true
```

체크박스와 라디오는 속성이 없을 때만 `on`을 돌려준다. 파일 입력으로 전환할 때는 편집값을 옮기지 않는다. 파일 선택이 없는 상태에서 `value`는 빈 문자열이다. 비어 있지 않은 문자열을 지정하면 `InvalidStateError`가 발생한다. 이 예제는 모바일에서 파일 선택기나 체크박스를 표시하지 않는다.

## 종류별 입력 선택

2027-01-01 추가 · 0.1.0-draft · [모바일 문서 계약](../internal/0109-document-controls.md#입력-종류와-선택) · [Chrome과 모바일 V8 비교](../internal/evidence/u06-input-kinds-2027-01-01/README.md)

모바일에서 직접 만든 일반 DOM 입력에는 다음 규칙을 적용한다. 이름은 ASCII 대소문자를 구분하지 않는다.

| type | 선택과 범위 교체 |
| --- | --- |
| text, search, tel, password, url | 선택 위치와 방향을 읽고 쓰며 select(), setSelectionRange(), setRangeText()를 호출할 수 있다. |
| 누락, 빈 문자열, 미등록 키워드 | text로 처리한다. 속성에 쓴 원래 문자열은 그대로 남는다. |
| email, number, 날짜·시간, 파일, 체크 상자, 버튼 등 나머지 등록 종류 | 선택 위치와 방향을 읽으면 null이다. 선택 프로퍼티 대입과 두 범위 메서드는 InvalidStateError를 낸다. select()는 선택을 바꾸지 않는다. |

```js
const field = document.createElement('input')
field.type = 'search'
field.value = ' 서울 '
field.setSelectionRange(1, 3, 'backward')
field.type = 'tel' // 같은 문자열과 선택 방향을 유지한다.
field.setRangeText('부산')
field.type = 'url' // 현재 값은 '부산'이고 커서는 2에 있다.
```

url은 줄바꿈을 뺀 뒤 양 끝의 HTML 공백도 제거한다. 중간 공백과 줄 바꿈 없는 공백(U+00A0)은 남는다. 종류 변경으로 현재 값이 짧아지면 새 끝에 커서를 놓는다. 속성 원문과 defaultValue는 그대로다. [초기값과 현재 값](#한-줄-입력의-초기값과-현재-값)의 분리 여부는 복제 후에도 유지한다.

앱 렌더러가 소유한 모바일 편집기는 계속 type을 생략하거나 text로 지정해야 한다. password는 일반 DOM의 값과 선택만 검증했다. 화면의 비밀번호 가림이나 OS 보안 입력 용도로 사용할 수 없다. 직접 만든 DOM에서는 [주소 형식](#주소-입력의-형식-확인)도 확인할 수 있다. 폼 전송은 미지원이다.

## 한 줄 입력의 초기값과 현재 값

2027-01-01 추가 · 0.1.0-draft · [모바일 문서의 값과 선택](../internal/0109-document-controls.md#현재-값과-초기값)

직접 만든 한 줄 입력에서 `defaultValue`는 HTML의 `value` 속성을 읽고 쓴다. `value`는 지금 편집하는 문자열이다.

```js
const field = document.createElement('input')
field.defaultValue = '첫 이름'
field.value = '새 이름'
field.defaultValue = '다음 초기값'
field.getAttribute('value') // '다음 초기값'
field.value // '새 이름'
field.cloneNode().value // '새 이름'
```

- 처음에는 초기값을 따라간다. 현재 값에서 줄바꿈을 제거하고 속성에는 원문을 남긴다.
- 빈 문자열이나 같은 값이라도 직접 대입하거나 [선택한 글자를 바꾸면](#선택한-글자-바꾸기) 그 뒤부터 초기값을 바꾸거나 지워도 편집한 값을 유지한다. `value = null`은 비우고 `defaultValue = null`은 문자열 `"null"`을 저장한다.
- 필수 입력 검사와 안내 문구는 현재 값을 사용한다. CSS의 `[value]`는 초기값 속성의 존재를 확인한다. 복제본은 두 값을 물려받고 선택 위치는 0부터 시작한다.
- 모바일에서 [문자 선택이 가능한 일반 DOM 입력](#종류별-입력-선택)을 대상으로 한다. 앱 렌더러 소유 입력에 직접 쓰면 거절된다. 제어 입력의 값을 바꾸려면 앱 상태를 갱신한다. 폼 초기화, 다른 종류의 값 변환과 실기기 입력은 [비교 범위](../internal/evidence/u06-input-default-value-2027-01-01/README.md)에 포함하지 않았다.

## 선택한 글자 바꾸기

2026-12-31 추가 · 0.1.0-draft · [호출 규칙](../internal/0109-document-controls.md#한-줄-범위-교체)

직접 만든 한 줄 입력에서는 선택한 글자를 교체하고 다음 커서 위치를 지정할 수 있다.

```js
const field = document.createElement('input')
field.value = 'a💙bc'
field.setRangeText('한글', 1, 3, 'select') // a한글bc에서 한글을 선택한다.
field.setRangeText('별') // 선택한 두 글자를 별로 바꿔 a별bc가 된다.
```

위치는 UTF-16 코드 단위로 센다. 예제의 이모지는 두 칸이다. select는 새 글자를 선택하고 start와 end는 각각 새 글자의 앞과 뒤에 커서를 둔다. 기본값인 preserve는 원래 선택을 교체 길이에 맞춰 조정한다. 시작이 끝보다 크면 IndexSizeError가 발생한다.

모바일에서는 [문자 선택이 가능한 HTML input](#종류별-입력-선택)을 지원한다. React 같은 렌더러가 관리하는 입력은 앱 상태에서 값을 바꾸고 필요할 때 [선택만 요청한다](#앱에서-선택-범위-지정).

## 앱에서 선택 범위 지정

2026-12-30 추가 · 0.1.0-draft · [구현과 플랫폼 차이](../internal/0109-document-controls.md#앱에서-선택-범위-지정) · [입력 예제](../../packages/cli/scripts/input-range/Focused.jsx)

한 줄 입력에서 다음에 입력할 글자가 바꿀 부분을 지정한다. 제어 입력의 값을 갱신한 뒤 그 값에서 선택하려면 React의 useLayoutEffect처럼 변경이 반영된 시점에 호출한다.

```js
const field = document.getElementById('code')
// a💙bc에서 가운데 이모지만 선택한다.
field.setSelectionRange(1, 3)
```

- 위치는 UTF-16 코드 단위다. 끝 위치에 있는 문자는 포함하지 않는다. 값을 벗어난 끝은 문자열 길이로 줄이고 시작이 끝보다 크면 끝에 커서를 둔다. (3, 1)은 위치 1에 커서를 놓는다.
- 선택만 요청해도 기존 포커스가 유지되며 새로 포커스를 요청하지 않는다. 모바일에서 버튼을 터치하면 기존 동작에 따라 입력란이 포커스를 잃을 수 있다. 요청 자체는 onChange를 보내지 않는다.
- 모바일 앱의 편집기는 type이 없거나 text인 HTML input을 지원한다. 직접 만든 DOM 입력의 [종류별 범위](#종류별-입력-선택)는 더 넓다. 두 위치가 필요하며 생략하면 TypeError, 다른 입력 종류이면 InvalidStateError가 발생한다. 선택 방향은 세 번째 인수로 지정할 수 있다. Android는 backward의 양끝을 뒤집어 전달하고 iOS는 문서 순서로 전달한다.
- [웹과 모바일에서 확인한 결과](../internal/evidence/u06-input-range-2026-12-30/README.md)는 React 문서 앱에서 수집했다. 웹은 브라우저의 입력란을 그대로 쓴다. [선택 조회](#한-줄-선택-읽기)는 요청 직후와 편집기 응답 이후를 구분한다.

## 한 줄 입력의 길이 제한

2026-12-31 · 내부 0.1.0-draft · [편집기 계약](../internal/0109-document-controls.md#사용자가-입력하는-길이) · [Chrome과 모바일 기록](../internal/evidence/u06-max-length-2026-12-31/README.md)

```jsx
const [code, setCode] = useState('')
return <input type="text" aria-label="참가 코드" value={code} maxLength={4}
  onChange={event => setCode(event.target.value)} />
```

React는 `maxLength={4}`, Vue는 `:maxlength="4"`, Svelte는 `maxlength={4}`로 쓴다. 모바일 문서 앱은 0부터 2147483647까지의 정수 또는 ASCII 숫자로만 된 문자열을 받는다. 음수나 소수, 빈 문자열, 두 표기를 함께 쓴 값에는 TypeError가 난다. 0은 새 글자를 막고 생략하면 제한을 해제한다.

길이는 JavaScript 문자열의 `length`와 같다. `한💙`는 3칸을 쓴다. 한도가 4이고 입력란에 `ab`가 있는 상태에서 끝에 `한💙`를 한 번에 넣으면 `ab한`이 된다. 선택한 부분은 비우고 여유를 계산한다. 조합 중에는 한도를 넘는 중간 값이 처리기에 전달될 수 있다. 앱이 직접 설정한 긴 값은 유지된다.

모바일은 새 편집기를 포함해 [다시 빌드](../0004-runtime-build.md)한다. 중간 삽입이 잘리면 커서가 실제 들어간 글자 뒤에 남는다. 브라우저의 입력 방법에 따라 위치와 조합 이벤트 횟수가 다를 수 있다. 폼 유효성 검사는 이 속성으로 제공하지 않는다.

## 읽기 전용 입력

2026-12-30 추가 · 0.1.0-draft

한 줄 입력에서 사용자가 값을 선택할 수 있게 두고 수정을 막으려면 React에서는 `readOnly`를 사용한다. 아래 입력은 확인 중에도 앱이 새로 받은 코드를 표시한다. 확인이 끝나면 같은 입력란에서 다시 편집할 수 있다.

```jsx
<input type="text" value={code} readOnly={checking}
  onChange={event => setCode(event.target.value)} />
```

Vue는 `:readonly="checking"`, Svelte는 `readonly={checking}`으로 쓴다. 모바일에서는 불리언을 사용한다. 문자열 `"false"`를 넘기면 오류가 난다. 속성을 빼거나 false로 바꾸면 편집을 허용한다. disabled도 켜면 입력란은 비활성 상태가 된다.

모바일에서 처음 쓸 때는 편집기를 포함해 [다시 빌드](../0004-runtime-build.md)한다. [입력 계약](../internal/0109-document-controls.md#읽기-전용-입력)과 [웹·모바일 비교](../internal/evidence/u06-readonly-2026-12-30/README.md)는 한 줄 텍스트 입력에 한정한다. 시스템 키보드와 선택 메뉴는 기기마다 다를 수 있다.

## 키보드 선택

2026-12-29 추가. 모바일 문서 앱의 한 줄 문자열 입력에서 키보드 종류를 요청할 수 있다. React는 inputMode, Vue와 Svelte는 inputmode를 사용한다. 지정할 수 있는 문자열은 text, numeric, decimal, tel, email, url, search다. 알 수 없는 값과 두 이름의 중복 지정은 모바일에서 TypeError다. 키보드 종류가 값의 형식이나 유효성을 제한하지 않는다.

```jsx
<input type="text" inputMode="numeric" value={code}
  onChange={event => setCode(event.target.value)} />
```

[플랫폼별 비교](../internal/evidence/u06-keyboard-2026-12-29/README.md)에서 웹은 브라우저 속성, Android는 입력기 설정과 화면, iOS는 입력값과 별도 검증 앱의 키보드 설정을 확인했다. 키보드 표시는 기기와 언어 설정에 따라 달라진다.

## 입력값을 바꿀 때의 커서

2026-12-29 추가 · 0.1.0-draft · [한 줄 편집기의 동작](../internal/0109-document-controls.md#제어-값이-달라질-때의-선택)

```jsx
const [code, setCode] = useState('abcd')
return <input type="text" value={code}
  onChange={event => setCode(event.target.value.replaceAll('x', 'XX'))} />
```

예제에서 bc를 선택하고 x를 쓰면 앱은 axd를 받아 aXXd를 표시한다. 변환으로 값이 바뀌어서 커서가 끝으로 이동한다. 이어서 q를 넣으면 aXXdq가 된다. 입력한 값을 그대로 돌려주면 중간에 있던 커서가 유지된다. 한글을 조합하는 동안은 편집기에서 조합을 끝낼 때까지 값 대입을 미룬다.

[Chrome과 두 모바일 편집기](../internal/evidence/u06-selection-2026-12-29/README.md)에서 변환·선택·후속 입력을 비교했다. 웹은 완성된 글자를 넣었고, 두 모바일 환경에서는 OS 편집기 API로 조합을 만들었다.

## Enter 키 표시

2026-12-29 추가. 한 줄 입력에 enter, done, go, next, previous, search, send 중 하나를 지정할 수 있다. React는 enterKeyHint, Vue와 Svelte는 enterkeyhint를 쓴다. 예를 들어 아래 입력은 이메일 주소용 키보드에서 보내기 키를 요청한다.

```jsx
<input type="text" inputMode="email" enterKeyHint="send" value={address}
  onChange={event => setAddress(event.target.value)} />
```

이 힌트를 처음 사용하는 모바일 앱은 네이티브 편집기를 포함해 [다시 빌드](../0004-runtime-build.md)해야 한다. 이전 호스트에 JS만 교체해도 이 동작이 생기지 않는다. 속성을 제거하면 입력 모드의 기본값으로 돌아간다. 이 설정만으로 앱이 메시지를 보내거나 새 화면으로 이동하지 않는다. iOS에서 previous는 기본 Return으로 표시를 요청한다. 키가 보이지 않는 키보드도 있다.

iOS에서 inputMode를 search로 설정하면 기본적으로 이동 키가 있는 검색 키보드가 뜰 수 있다. 여기에 enterKeyHint로 done을 주면 완료 표시를 위해 일반 문자 키보드를 요청한다. 이동을 뜻하는 go를 주거나 힌트를 지우면 검색 키보드로 돌아온다. 변경할 때 숫자판이 닫히거나 마침표 전용 키가 사라질 수 있다. [한국어 키보드 화면 비교](../internal/evidence/u06-keyboard-screen-2026-12-29/README.md) · [플랫폼별 동작과 오류](../internal/0109-document-controls.md#enter-키-표시) · [실행 예제](../../packages/cli/scripts/keyboard/Enter.jsx)

## 속성과 이벤트

```jsx
<input type="text" aria-label="번호" value={code}
  onChange={event => setCode(event.target.value)} />
<button disabled={!code || saved} onClick={() => setSaved(true)}>
  <span>저장</span>
</button>
```

[사용자 데이터](../internal/0158-dom-dataset.md)는 data-로 시작하는 소문자 속성 이름과 문자열을 쓴다. 내부 기능의 예약 이름은 제외한다. 모바일의 공통 id·className·aria-label과 예제의 type·value·placeholder·src·alt·href·rel은 문자열이다. disabled와 [한 줄 입력의 required](#필수-입력과-선택-입력)는 불리언이다. button과 a의 onClick은 [모바일 화면에서 승인한 클릭](../internal/0144-button-click.md#내부-링크와-처리기-인자)의 Event를 받는다. 숫자 ID만 전달한 경우 인자 없이 호출한다. input의 onChange는 target과 currentTarget에서 같은 문자열 value를 읽는다. [전환 처리기](#전환의-시작과-끝)는 모든 요소에서 받는다. 웹의 이벤트 객체 전체를 모바일에 제공하지 않는다. 상태 변경 뒤 새 문서가 확정돼야 새 처리기를 사용한다. 비활성 또는 제거한 대상은 호출하지 않는다.

모바일에서 허용하지 않은 이름·값 형식, input·img의 자식, 잘못된 처리기는 TypeError로 보고한다. 렌더러 검증이나 문서 확정이 실패한 루트는 새로 시작한다. [구현](../../packages/react/src/document.mjs) · [오류와 수명 검사](../../packages/react/test/document.test.mjs) · [재실행 명령](../internal/evidence/x16-html-matrix-2026-12-28/README.md#재현)

[Vue와 Svelte의 Vite 출석 기록](../internal/evidence/x16-frameworks-2026-12-28/README.md)도 같은 입력 순서를 사용한다. 프로덕션 빌드와 OS 입력 관찰을 실제 기기나 화면 읽기 프로그램 결과로 확대하지 않는다.
