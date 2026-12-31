# 0007 · 모바일 DOM 호환 계층

**상태:** 제안 · **명세 버전:** `0.1.0-draft`

## 목표와 경계

모바일 앱에서 일부 웹 DOM API와 같은 이름·호출 형태를 사용할 수 있도록, JavaScript 호환 계층을 Rust가 소유하는 스피논 UI 트리에 연결하는 것이 목표다. 이 문서는 후보 API와 선행 결정을 정리한다. 구현이나 웹 호환성 완료를 뜻하지 않는다.

웹 빌드는 실제 브라우저 DOM을 사용한다. Android·iOS의 모바일 DOM 호환 계층은 스피논 문서 트리에 연결되는 API 계층이다. Blink·WebKit 전체, HTML 문서 파서, 브라우저 창 모델이나 Web API 전체를 앱에 넣는 계획은 아니다. 모바일의 주 화면은 계속 GPU로 그리며 DOM API를 제공한다고 해서 WebView가 주 렌더러가 되지 않는다.

동일한 이름을 쓰는 API는 이 명세에 적힌 시그니처와 관찰 동작만 호환 목표로 삼는다. `document`가 있다는 이유로 전체 브라우저 DOM, CSSOM, `window`, 웹 라이브러리 전반의 호환성을 주장하지 않는다.

DOM 호환 계층만으로 `react-dom`이나 브라우저 DOM을 직접 호출하는 React/Vue/Svelte 라이브러리가 동작한다고 보장하지 않는다. 스피논 프레임워크 어댑터와 실제로 필요한 라이브러리 API 조합을 각각 검증한다.

## 제안 구조

```text
앱 JavaScript
  ├─ React / Vue / Svelte 어댑터 ─┐
  └─ 제한된 DOM 호환 계층 ──────┴─ 공통 호스트 작업
                                      ↓
                               V8 호스트 바인딩
                                      ↓ 제한된 FFI
                               Rust 문서·UI 트리
                                      ↓
                       스타일 계산 → 레이아웃 → GPU 장면
```

- Rust 문서 트리가 모바일 UI의 정본이다. DOM 호환 계층과 프레임워크 어댑터가 서로 다른 UI 트리를 따로 소유하지 않는다.
- DOM 호환 계층은 JavaScript의 `Document`·`Node`·`Element`·`Text` 모양을 제공하고 호스트 작업을 Rust에 전달한다. V8은 ECMAScript 실행만으로 이 객체나 브라우저 API를 자동 제공하지 않는다.
- 프레임워크 어댑터와 DOM 호환 계층은 같은 논리 트리에 변경을 반영한다. 단, 한 프레임워크가 관리하는 하위 트리를 직접 DOM 변경과 어떻게 공유할지는 미정이며, 구현 전에 소유권 규칙을 정해야 한다.
- DOM 호출의 논리 결과와 화면 출력 시점은 분리한다. 같은 JavaScript 실행 흐름에서 뒤따르는 트리 조회는 앞선 성공한 변경을 관찰해야 한다. GPU 그리기는 다음 프레임에 반영될 수 있으며 DOM 변경 성공이 픽셀 표시 완료를 뜻하지 않는다.
- 앱별 `document` 객체와 GPU 표면의 루트 연결 방법은 미정이다. 브라우저의 `document.body`를 그대로 가정할 수 없으므로, 앱 작성 코드가 표시 트리에 붙일 컨테이너를 어떻게 얻는지 API 범위 결정에 포함해야 한다.

## 첫 단계 API 후보

아래는 호환 계층의 작은 시작점으로 제안하는 후보이며 현재 지원 API가 아니다. 세부 타입·예외 이름·수명·적합성 사례를 정하기 전에는 공개 지원으로 표시하지 않는다.

| API 영역 | 첫 단계 후보 | 계약에 필요한 조건 |
| --- | --- | --- |
| 노드 생성 | [`document.createElement()`의 이름과 생성 옵션](internal/0137-dom-collections.md#일반-요소의-이름과-생성-옵션), `document.createTextNode()` | 지원 태그·노드 종류, HTML 이름의 대소문자 처리, 잘못된 이름의 예외와 문서 소속 규칙 |
| 자식 변경 | `appendChild()`, `insertBefore()`, `removeChild()` | 기존 부모에서 이동, `insertBefore(node, null)`과 nullable 인자 `undefined`의 끝 삽입, 삽입한/제거한 노드 반환, 순환·잘못된 참조의 동기 `DOMException`, 실패 시 기존 트리 보존 |
| 트리 읽기·쓰기 | `nodeType`, `nodeName`, `parentNode`, `firstChild`, `nextSibling`, `textContent`, `Text.data`/`nodeValue` | `textContent`의 getter·setter와 자식 교체 의미, `Text.data`의 getter·setter, 노드 종류별 `nodeValue`, 요소와 텍스트가 섞인 순서, 노드 이름·종류 상수, 분리된 노드의 수명, 변경 직후 읽기 |
| 기본 속성 | [HTML 공통 속성과 입력 속성](internal/0109-document-controls.md#html-공통-속성과-입력-속성), [HTML 속성 이름과 조회](internal/0154-dom-copy.md#html-속성-이름), [속성 목록과 추가·제거](internal/0154-dom-copy.md#속성-목록), `getAttribute()`, `setAttribute()`, `removeAttribute()`, `id`, `className` | JavaScript 문자열 인수의 변환, 속성 이름의 대소문자, `id`·`className`과 `id`·`class` 속성의 반영 관계, 지원 CSS 선택자에 미치는 효과 |
| 예외 객체 | 제한된 `DOMException` 생성·발생 | 생성자 기본값, 읽기 전용 `name`·`message`, `code`·상수와 표준 오류 메시지의 지원 범위를 명시 |

Rust `HostDocument::reserve_node_handle()`는 ID만 예약하는 내부 단계이며 JavaScript `document.createElement()`와 일대일 대응하지 않습니다. S03.2 내부 시제품은 분리된 `Element` wrapper와 논리 노드를 만들고 함수 반환 뒤의 동기 조회에서 보이게 하며, 내부 callback에서 ID 예약·커밋을 연결합니다. 이는 공개 DOM API 적합성이나 모든 인수·오류 계약의 결정이 아닙니다. 프레임워크 변경 묶음은 중간 상태를 앱이 관찰할 수 없을 때만 합칠 수 있습니다. 공개 이름 정규화·예외 호환 표는 아직 결정되지 않았습니다.

다음 항목은 첫 단계에 자동 포함하지 않는다. 각 항목은 별도 동작 계약과 적합성 시나리오가 필요하다.

| 항목 | 현재 제안 경계 |
| --- | --- |
| `childNodes`, `children`, `NodeList`, `HTMLCollection` | [비공개 라이브 컬렉션](internal/0137-dom-collections.md)에서 순번·이름·반복을 지원한다. 문서의 [getElementsByName](internal/0137-dom-collections.md#문서에서-이름으로-찾기)은 라이브 NodeList를 반환한다. 선택자 검색은 [정적 목록](internal/0140-selectors.md)을 반환한다. |
| `namespaceURI`, `prefix`, `localName`, `getElementsByTagNameNS()` | HTML 요소의 [이름공간과 로컬 이름](internal/0137-dom-collections.md#이름공간과-로컬-이름)을 읽고 자손을 검색한다. 외부 요소 생성은 별도다. |
| `createElementNS()`, `lookupNamespaceURI()`, `lookupPrefix()`, `isDefaultNamespace()` | [접두사 없는 HTML 요소](internal/0137-dom-collections.md#html-이름공간에서-요소-만들기)의 이름을 그대로 유지하고 현재 연결에서 이름공간을 조회한다. |
| `getAttributeNS()`, `hasAttributeNS()`, `removeAttributeNS()` | [일반 속성의 이름공간과 철자](internal/0154-dom-copy.md#이름공간으로-속성-조회와-제거)를 구별한다. 이름공간이 있는 속성의 생성은 별도다. |
| 링크와 이미지 주소 | [링크 주소와 구성 요소, 이미지 주소](api/html-observations.md#링크와-이미지-주소)를 빈 문서에서 비교했다. |
| 버튼·링크·이미지·목록·문단의 프로퍼티 | [요소별 41개](api/html-observations.md#요소별-속성-읽기와-쓰기)의 읽기, 쓰기와 속성 변환을 확인했다. 개별 요소의 기본 동작은 별도다. |
| `role`, `ariaLabel` 등 | [문자열 프로퍼티 44개](internal/0159-dom-aria.md)에서 DOM 속성의 읽기·변경·삭제를 제공한다. OS의 지원 역할과 발화는 별도다. |
| `dataset` | [사용자 데이터 속성](internal/0158-dom-dataset.md)을 DOMStringMap으로 읽는다. 작성자 권한을 적용한다. |
| `classList`, `relList` | [DOMTokenList](internal/0138-class-list.md)로 원문과 토큰, 변경·반복을 동기화한다. [링크 관계와 본문](api/html-observations.md#링크-관계와-본문)의 변경은 서로 독립적이다. |
| `getElementById()`, `querySelector(All)` | [앱 문서의 ID 검색](internal/0137-dom-collections.md)을 제공한다. [비공개 Stylo 검색](internal/0140-selectors.md)은 querySelector, querySelectorAll, matches, closest를 제공한다. |
| `onclick`, `oninput` 등 | [이벤트 처리기 대입](api/html-observations.md#이벤트-처리기-대입)과 교체·해제, 취소를 확인했다. OS의 이벤트 생성 범위는 별도다. |
| `HTMLElement.click()` | [스크립트가 요청한 클릭](api/html-observations.md#스크립트에서-클릭-호출)의 동기 전파와 비활성 상태, 중첩 호출을 대조했다. |
| `addEventListener()` 등 DOM 이벤트 | [JS가 보낸 Event와 CustomEvent의 전파·캡처·취소](internal/0143-dom-events.md)를 확인했다. 내부 앱은 [활성 버튼의 탭과 UIKit 동작](internal/0144-button-click.md)에도 click을 보낸다. 기본 동작·포인터와 공개 계약은 [이벤트 계약](0002-ui-tree-events.md)에서 별도로 다룬다. |
| `:read-only`, `:read-write`, `:placeholder-shown` | [한 줄 입력의 편집 가능 여부와 안내 문구](api/html-observations.md#편집-가능-여부와-안내-문구)를 문서·요소 검색과 CSS에서 확인한다. 키보드 편집 중에는 새 값이 비었는지 조회한다. |
| `document.activeElement`, `FocusEvent` | [한 줄 입력 사이의 포커스 이동](api/html-observations.md#한-줄-입력의-포커스)과 활성 요소를 확인한다. [포커스 선택자](api/html-observations.md#포커스-선택자)를 조회하고 조상과 형제의 스타일을 갱신한다. 전체 문서의 포커스 이동 명령과 키보드 순회는 남아 있다. |
| `ResizeObserver`, `IntersectionObserver` | 프레임을 공급하는 문서 앱에서 [단일 블록의 크기와 기본 뷰포트 교차](internal/0145-layout-observers.md)를 확인했다. [사각형 스크롤 창의 중첩 잘림](internal/0145-layout-observers.md#중첩-창의-교차)을 반영한다. 임의 루트, 둥근 잘림과 같은 프레임 내 반복 배치는 열어 둔다. |
| `getBoundingClientRect()`, `getComputedStyle()` | [제출 장면과 같은 문서의 단일 상자 및 계산 속성 28개](internal/0142-layout-read.md)를 비공개 문서 앱에서 동기 조회한다. 갱신 중에는 InvalidStateError로 거부한다. |
| `innerHTML`, `outerHTML`, `DOMParser` | HTML 문자열 파싱과 보안 계약이 없으므로 첫 단계에서 제외 제안 |
| `document.body`, `document.documentElement`, 전체 `window` | 브라우저 페이지 모델을 제공하지 않으므로 첫 단계에서 제외 제안 |
| Shadow DOM, Custom Elements, MutationObserver, Range/Selection, iframe | 별도 제품 범위가 정해지기 전까지 약속하지 않음 |

`fetch`, 타이머, `URL`, 스토리지, 네트워크, 서비스 워커, Canvas/WebGL/WebGPU는 DOM 트리 API가 아니다. 각 기능은 [웹 표면 명세](0003-web-surface.md)의 별도 호스트 API 계약으로 판정한다.

일반 속성 메서드가 있다고 해서 `style` 속성이나 CSSOM이 자동 지원되는 것은 아니다. `style` 속성의 설정·조회와 렌더링 반영은 CSS 선언 파싱·무효화 규칙을 정하기 전까지 지원으로 표시하지 않는다. `Element.style`/`CSSStyleDeclaration`은 별도 계약이 필요하다. 지원하는 `id`·`class` 속성을 바꾸면 그 값에 의존하는 지원 선택자와 화면을 언제 다시 계산하는지도 명시해야 한다.

CSSOM은 모바일 CSS 렌더링의 선행 조건이 아니다. 첫 CSS 경로는 번들 stylesheet와 요소·속성·상태를 Stylo에 연결하고 CSS 계산 결과를 렌더 파이프라인에 전달한다. 초기 inline declaration은 프레임워크 호스트 어댑터가 내부 입력으로 제공할 수 있지만, 그것만으로 앱 코드가 `element.style`이나 `CSSStyleSheet`를 호출할 수 있지는 않다. 전체 CSSOM 표면은 [C29](STATUS.md#css-구현-체크리스트)에서 별도로 계약한다. 공개 `setAttribute("style", ...)`, `Element.style`/`CSSStyleDeclaration`, stylesheet rule 편집, `getComputedStyle()`과 박스 조회는 해당 동작·무효화·동기화 규칙이 정해지기 전까지 미지원이다. `id`·`class` 등 일반 지원 속성의 CSS 재계산은 C03~C05의 단계별 계약에 둔다.

[HTMLImageElement의 크기](internal/0142-layout-read.md#이미지의-자연-크기와-표시-크기)는 분리된 요소의 width·height·alt 반영, 제출한 PNG의 naturalWidth·naturalHeight와 내용 상자의 크기를 대조했다. 외부 URL과 로딩 상태의 일반화는 남아 있다.

[인라인 선언의 내부 계약](internal/0153-inline-style.md)은 CSSOM의 일부를 구현한다. 모바일의 DOM 소유 요소에서 특정 속성만 읽고 쓸 수 있다. 렌더러 소유 요소는 같은 선언 객체를 통한 읽기만 허용한다. 글꼴은 인라인에 적은 이름과 [제출한 계산 목록](internal/0142-layout-read.md#글꼴-목록)을 구분한다. 모바일의 [문서 시트와 최상위 규칙](internal/0161-stylesheet-list.md)은 연결된 HTML style 요소에서 읽을 수 있다. [최상위 규칙 삽입·삭제와 시트 비활성화](internal/0161-stylesheet-list.md#규칙-편집과-비활성화)를 지원한다. [규칙의 선언과 선택자](internal/0161-stylesheet-list.md#규칙의-선언과-선택자)를 바꿀 수 있다. 선언의 parentRule은 삭제한 뒤에도 기존 규칙을 가리킨다. [중첩 규칙과 그룹](internal/0161-stylesheet-list.md#중첩-규칙과-그룹)은 자식 목록의 조회와 삽입·삭제, 선택자와 선언 변경을 지원한다. [생성 시트의 교체와 문서 적용](internal/0161-stylesheet-list.md#생성한-시트와-문서-적용)은 CSSStyleSheet 생성자와 replaceSync, replace, document.adoptedStyleSheets, 생성 시트와 CSSMediaRule의 media 변경을 지원한다. [요소 소유 시트의 media](internal/0161-stylesheet-list.md#요소-시트의-매체-목록)는 HTML 속성과 별도로 편집할 수 있다. 속성 재대입은 목록에도 반영된다. [컨테이너 조건과 범위](internal/0161-stylesheet-list.md#컨테이너-조건과-범위의-세부-조회)는 조건별 이름과 질의, 범위의 시작·끝을 읽을 수 있다. 전체 직렬화와 공개 지원 판정은 남아 있다.

## Rust 트리와 DOM 모델의 차이

현재 S01의 `spinon-core`는 안정적 ID와 원자 변경 묶음을 검증하는 최소 실험이다. 현재 `Node`는 노드마다 태그와 선택적 텍스트를 보관하고 자식 목록에는 다른 노드 ID를 둔다. 따라서 요소의 자식 위치마다 텍스트 노드가 끼어드는 DOM의 순서, `Element`와 `Text`의 서로 다른 노드 종류, 노드 객체의 연결·분리 수명을 표현하지 못한다. 또한 S01의 전체 변경 묶음 커밋은 개별 DOM 메서드의 동기 성공·오류 결과를 정의하지 않는다.

S01의 `Tree`는 DOM에 연결할 수 없지만, R03의 별도 [`HostDocument`](internal/0003-shared-host-contract.md)는 요소·텍스트 혼합 순서, namespace·속성·상태, 분리 노드 수명, 소유권, 동기 변경 묶음과 revision snapshot을 내부 `0.1.0-draft`로 구현했다. 이 모델은 JS 래퍼 객체 정체성·GC, Web IDL 변환, 공개 DOM 예외, 루트 연결과 Stylo trait를 제공하지 않는다. S01을 DOM 의미로 간주하지 않는다.

이 공통 모델은 [R03 공통 문서·호스트 계약](internal/0003-shared-host-contract.md)과 `crates/spinon-core/src/document.rs`에 구현되어 있다. 하나의 `HostDocument`와 내부 `HostRoot`, 순서가 섞인 요소·텍스트 노드, 소유권이 겹치지 않는 어댑터별 하위 트리, 동기 논리 변경과 revision snapshot을 제공한다. 실행 근거는 [R03 HostDocument 비교 모델](internal/evidence/r03-host-document-precomparison-2026-10-01.md)이다. 이 내부 모델은 아래 공개 DOM 결정과 지원 범위를 확정하지 않는다.

## 구현 전 결정과 검증 관문

1. **루트 연결:** 앱별 `document`가 GPU 표면의 어느 루트를 가리키는지, 직접 DOM 작성 코드가 첫 표시 컨테이너를 어떻게 얻는지 정한다. 전체 브라우저 페이지 모델을 몰래 만들지 않는다.
2. **소유권 충돌:** React·Vue·Svelte가 관리하는 하위 트리에 앱 코드가 `appendChild()` 등으로 직접 쓰기할 수 있는지 정한다. [R03 내부 초안](internal/0003-shared-host-contract.md)은 소유자가 다른 하위 트리의 쓰기·이동·삭제를 거부하고 소유권 이전을 초기 범위에서 제외한다. 이를 공개 계약으로 채택할지와 진단을 정한다.
3. **동기 의미와 스레드:** 성공한 트리 변경은 같은 JavaScript 실행 흐름의 후속 조회에서 보여야 한다. GPU 장면 반영은 프레임 경계에서 비동기로 처리할 수 있으며, 레이아웃·렌더러는 부분 변경이 아닌 일관된 커밋 revision만 읽어야 한다. JS·Rust 트리의 소유 스레드, 변경 직렬화와 렌더러로의 revision 전달을 정하고 OS 입력 스레드를 불필요하게 기다리게 하지 않는다. 레이아웃 측정 API는 별도 동기화 계약 없이는 노출하지 않는다.
4. **객체 수명:** 삭제되거나 분리된 노드의 JavaScript 래퍼 객체가 언제까지 유효한지, 같은 Rust 노드 ID가 래퍼 객체 정체성에 어떻게 대응하는지, GC·앱 재시작·OTA 뒤 ID가 재사용되는지 정한다.
5. **값 변환·컬렉션·오류:** JavaScript 문자열의 DOMString 변환, NodeList 계열의 라이브 여부, 잘못된 계층 변경의 예외 종류·이름, 잘못된 태그·속성 진단을 명세한다.
6. **CSS 연동:** `id`·`class` 변경의 선택자 재평가와 화면 무효화, `style` 속성의 지원 범위, CSSOM 제외 여부를 명세한다.
7. **프레임워크 경로:** 프레임워크 호스트 어댑터와 직접 DOM 호출의 변경이 한 문서 트리로 수렴하는 적합성 사례를 만든다.

이 관문이 닫히기 전에는 DOM 지원 API를 `지원`으로 등록하지 않는다. 첫 목표 범위와 구현 상태는 [범위·적합성 명세](0001-conformance.md) 및 [공식 상태 대장](STATUS.md)에서 따로 관리한다.

## 최소 적합성 시나리오 후보

- `<div>` 아래에 텍스트와 다른 요소를 번갈아 넣고, 웹과 모바일에서 자식 순서와 `textContent`를 비교한다.
- 부모가 있는 노드를 다른 부모로 옮기고, 같은 노드를 자기 자신 또는 자손 아래에 넣으려는 잘못된 변경을 비교한다.
- `appendChild()` 직후 `parentNode`, `firstChild`, `nextSibling`, `textContent`를 읽어 논리 트리가 동기화돼 있는지 확인한다.
- `textContent`와 `Text.data`를 읽고 쓸 때 문자열 변환, 하위 텍스트 순서와 화면 갱신을 확인한다.
- 지원하는 `id`·`class` 값을 바꿨을 때 선택자 결과와 다음 GPU 프레임의 스타일이 갱신되는지 확인한다. `style` 속성은 별도 지원 판정이 있기 전까지 이 시나리오에 포함하지 않는다.
- 잘못된 `removeChild()`에 다른 부모의 자식을 전달했을 때 웹과 모바일의 오류 종류·이전 트리 보존을 비교한다. 여러 앱 문서나 크로스 문서 노드를 지원한다면 채택 동작도 별도 사례로 추가한다.
- 프레임워크 어댑터로 만든 노드와 DOM 호환 계층으로 만든 노드가 같은 트리에서 충돌 없이 조회·표시되는지 확인한다.

이 시나리오의 예상 결과와 웹·Android·iOS 원본 실행 근거가 생긴 뒤에만 버전별 지원 표에 적합성 판정을 추가한다.

동작 기준은 [WHATWG DOM Standard](https://dom.spec.whatwg.org/)에서 선택한 API와 노드 트리 동작으로 삼는다. 이 참조는 표준 전체 구현을 목표로 한다는 뜻이 아니다.

S03.2에서는 `document` 앱 루트, `Document`·`Element`·`Text` 제한 wrapper, 동기 관계·텍스트·속성 조회와 Rust `HostDocument` 변경을 내부 시제품으로 연결한다. 현재 제공 표면·오류·한도·미구현 항목은 [0020 내부 인터페이스](internal/0020-s03-dom-facade.md), 고정 Chromium 비교 시나리오는 [S03.2 비교 기록](internal/evidence/s03-dom-facade-precomparison-2026-10-04.md)에 있다. 이 연결은 J10/S03 또는 전체 DOM 호환 완료가 아니다. J11에서 [라이브 NodeList](internal/0137-dom-collections.md)를 추가했다. J10에서 [textContent 대입](internal/0139-text-content.md)과 [노드 상수·루트·순서 조회와 예외 번호](internal/0146-node-order.md)를 추가했다. 초기 시제품의 범위에는 selector, 문서 파싱, 스타일 invalidation과 GPU 표시가 없다.
