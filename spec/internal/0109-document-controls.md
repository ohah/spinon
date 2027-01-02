# 0109 · 문서 앱의 편집·스크롤과 접근성

**계약 버전** `0.1.0-draft` · U05~U09·U11·E03 · 개발용 문서 앱

[모바일 GPU 화면](0108-react-gpu.md)에 기본 한 줄 편집기를 덧붙인다. [예제](../../packages/cli/examples/form/App.jsx)는 검색어 대신 입력 자체를 출력하고 [피드](../../packages/cli/examples/feed/App.jsx)는 같은 값을 제목 필터로 쓴다.

```jsx
const [query, setQuery] = useState('');
return <input type="text" value={query} placeholder="검색" aria-label="제목 검색"
  onChange={event => setQuery(event.currentTarget.value)} />;
```

## 편집기와 이벤트

- 웹은 React DOM, Android는 EditText, iOS는 UITextField를 쓴다. 모바일은 앱 렌더러 소유이며 type이 생략되거나 text인 input과 `display: block`, 명시한 너비와 높이가 있는 평면 상자를 대상으로 한다. 다른 일반 HTML 경로의 입력 제한은 유지한다. 배경·테두리는 GPU에서 그리고 내부 글자·선택·조합과 키보드는 OS에 맡긴다. 편집기 글꼴·안쪽 여백·색상은 플랫폼 기본값과 호스트 설정을 쓴다.
- 같은 노드에는 같은 편집기를 유지한다. 연속 편집은 직렬 큐로 보내고 UI에는 최신 응답만 적용한다. 값이 같거나 조합 중이면 다시 쓰지 않는다. 편집 가능한 한 줄 입력에서는 제어 값이 달라도 조합 범위를 먼저 보존한다. 변환 전후 글자별 선택 위치 매핑, 다중 행·암호, 중첩 클립·겹침·회전된 편집기, 키보드로 가려진 입력의 자동 스크롤은 보장하지 않는다.
- [문서 어댑터](0102-react-document.md)는 [버튼·링크의 클릭 이벤트](0144-button-click.md#내부-링크와-처리기-인자)와 UTF-16 전체 편집값 전달을 구분한다. [입력 이벤트](#편집-이벤트-전달)를 처리하는 동안 target과 currentTarget은 같은 입력 요소다. 빈 문자열도 변경이다. 분리·비활성·교체된 대상과 읽기 전용 입력의 편집을 처리하지 않는다. 앱이 직접 보낸 이벤트로 편집을 요청할 수 없다. composition 이벤트와 키 단위 취소는 제공하지 않는다.

## 요소별 DOM 객체

2026-12-31 · 0.1.0-draft · R01·J10 · [앱 예제와 타입 목록](../api/html-observations.md#요소별-dom-타입) · [비교 계획](../../plan/r01-element-types.md) · [Chrome·모바일 실행](evidence/r01-element-types-2026-12-31/README.md)

- [생성자 표](../../native/v8/src/spinon_dom_html_elements.inc)는 HTML 이름공간의 로컬 이름을 정확하게 비교한다. createElement는 먼저 ASCII 대문자를 소문자로 바꾼다. createElementNS는 철자를 유지하므로 HTML 이름공간에서 LI는 li와 달리 HTMLLIElement로 분류하지 않는다. 지원하는 타입이 없는 HTML 요소에는 HTMLElement를 사용한다. HTMLUnknownElement는 아직 제공하지 않는다.
- [문서 객체](../../native/v8/src/spinon_dom_facade.inc)는 기존 노드의 이름공간을 확인한다. nodeName이 지원하는 태그의 대문자 표기와 같으면 로컬 이름도 읽는다. 기존 객체가 있으면 같은 객체를 반환한다. [복제](../../native/v8/src/spinon_dom_clone.inc)와 같은 문서 안의 importNode는 새 객체를 만들며, 깊은 복제에서 나중에 읽는 자손에도 같은 규칙을 적용한다.
- 전역 타입 이름은 바꿀 수 있지만 내부 등록은 유지된다. 입력의 선택과 유효성, 이미지 크기와 style 시트에는 기존 구현을 사용한다. 타입을 추가한 일곱 요소에 개별 전용 프로퍼티가 모두 구현된 것은 아니다.

## 요소별 속성 변환

2026-12-31 · 0.1.0-draft · R01·J10 · [사전 비교](../../plan/r01-html-attributes.md) · [앱 예제](../api/html-observations.md#요소별-속성-읽기와-쓰기) · [관찰 기록](evidence/r01-html-attributes-2026-12-31/README.md)

[접근자](../../native/v8/src/spinon_dom_reflection.inc)는 [생성 시 저장한 타입](../../native/v8/src/spinon_dom_facade.inc)을 변환 전에 확인한다. 같은 이름이라도 다른 타입의 프로퍼티에는 서로 다른 규칙을 적용한다. DOM 속성 이름은 프로퍼티를 ASCII 소문자로 바꾼 값이다. 키워드는 공백을 제거하지 않고 ASCII 대소문자를 구분하지 않는다. 조회할 때만 소문자와 기본값을 적용한다.

| 요소 | 프로퍼티 | 읽기와 대입 |
|---|---|---|
| button | name, value, formTarget | 문자열이며 누락 시 빈 문자열 |
| button | disabled, formNoValidate | 속성이 있으면 참이다. 거짓을 쓰면 제거한다. |
| button | type | button, reset, submit. 누락·미지원 값은 command나 commandfor 속성이 있으면 button, 그 외에는 submit |
| button | formEnctype, formMethod, popoverTargetAction | 앞의 두 값은 입력과 동일하다. 마지막은 show, hide, toggle이며 기본값은 toggle |
| a | target, download, ping, rel, hreflang, type, coords, name, rev, shape, charset | 누락 시 빈 문자열. ping 대입은 짝 없는 서로게이트를 U+FFFD로 바꾼다. |
| img | useMap, sizes, srcset, name, align, border | 문자열이며 누락 시 빈 문자열. border에 null을 쓰면 빈 문자열 |
| img | decoding, loading, fetchPriority | 각각 sync·async, lazy·eager, high·low와 auto를 읽는다. 기본값은 auto |
| img | crossOrigin, isMap | crossOrigin은 use-credentials나 anonymous로 읽고 누락 시 null이다. null이나 undefined를 쓰면 제거한다. isMap은 존재 여부다. |
| a, img | referrerPolicy | 알려진 8개 키워드를 읽는다. 누락·미지원 값은 빈 문자열이다. |
| ul, li | type | 문자열이며 누락 시 빈 문자열 |
| ul | compact | 존재 여부 |
| div, p | align | 문자열이며 누락 시 빈 문자열 |
| li | value | 부호 있는 32비트 정수 |
| img | hspace, vspace | 0부터 2147483647까지의 정수 |

정수 속성은 앞의 ASCII 공백과 선택적 부호 다음의 연속된 10진 숫자만 읽는다. 해석할 수 없거나 범위 밖이면 0이다. 프로퍼티 대입은 먼저 32비트 정수로 변환한다. 이미지의 두 간격은 부호 없는 정수로 변환한 결과가 상한을 넘으면 0을 기록한다. 값 변환 자체가 실패하면 기존 속성을 보존한다.

## 링크의 관계와 본문

2026-12-31 · 0.1.0-draft · R01·J10·J11 · [사용 예](../api/html-observations.md#링크-관계와-본문) · [실행 결과](evidence/r01-link-relations-2026-12-31/README.md)

- HTMLAnchorElement의 relList는 같은 링크에서 같은 DOMTokenList를 반환한다. rel의 원문을 읽고 [classList와 같은 토큰 연산](0138-class-list.md)을 제공한다. 두 목록은 서로 다른 속성을 변경한다. supports는 Chrome 159와 대조한 이름 중 noopener, noreferrer, opener만 ASCII 대소문자를 무시해 인식한다. contains는 대소문자를 구분한다. supports가 거짓이어도 문자열을 저장할 수 있다.
- text는 자손의 텍스트를 문서 순서대로 합친다. 문자열을 대입하면 자식을 한 번에 교체한다. 빈 문자열은 자식을 모두 제거한다. null과 undefined는 각각 "null"과 "undefined"로 변환한다. 공개 textContent 접근자를 덮어써도 이 동작을 유지한다.
- 다른 종류의 수신자와 Symbol 변환은 TypeError다. 렌더러가 소유한 링크에 직접 rel을 쓰면 InvalidCharacterError, 자식 본문을 교체하면 InvalidStateError가 발생한다. 직접 만든 사본에는 이 제한이 없다. 본문의 길이와 변경 묶음 한도는 textContent와 같다.

## HTML 공통 속성과 입력 속성

2026-12-31 추가 · 0.1.0-draft · [비교 기준](../../plan/u06-input-properties.md) · [사용 예](../api/html-observations.md#입력-프로퍼티와-속성) · [실행 기록](evidence/u06-input-properties-2026-12-31/README.md)

[모바일 DOM](../../native/v8/src/spinon_dom_facade.inc)은 HTML 이름공간의 요소에 Element를 상속한 HTMLElement를 사용한다. [요소별 타입](#요소별-dom-객체)과 HTMLStyleElement가 그 아래에 있다. 기존 문서에서 처음 찾은 노드는 이름공간을 확인한다. 같은 이름의 다른 이름공간 요소는 Element다. HTML 전용 생성자는 앱에서 직접 호출할 수 없다.

[프로퍼티 구현](../../native/v8/src/spinon_dom_reflection.inc)은 이름공간 없는 실제 속성을 읽고 쓴다. JS 객체에 별도 값을 저장하지 않는다. 아래 표의 프로퍼티는 열거와 재정의가 가능하다. 문서 속성 이름은 defaultChecked의 checked와 defaultValue의 value를 제외하면 프로퍼티 이름의 ASCII 소문자다.

| 대상 | 프로퍼티 | 변환 |
| --- | --- | --- |
| HTMLElement | title, lang, accessKey | 문자열 원문, 누락 시 빈 문자열 |
| HTMLElement | dir, inputMode, enterKeyHint | ASCII 대소문자를 구분하지 않고 일치하는 키워드만 소문자로 반환한다. 공백을 제거하지 않는다. 누락과 미지원 값은 빈 문자열이다. |
| HTMLElement | autofocus | 속성의 존재 여부 |
| HTMLInputElement | defaultValue, name, placeholder, accept, alt, dirName, pattern, min, max, step, formTarget | 문자열 원문, 누락 시 빈 문자열 |
| HTMLInputElement | readOnly, disabled, required, multiple, formNoValidate, defaultChecked | 속성의 존재 여부 |
| HTMLInputElement | type | HTML 입력 종류를 소문자로 읽고 누락과 알 수 없는 값은 text로 읽는다. |
| HTMLInputElement | formMethod, formEnctype | 누락 시 빈 문자열이다. 잘못된 값은 각각 get과 application/x-www-form-urlencoded로 읽는다. |
| HTMLInputElement | minLength, maxLength, size | HTML 정수 속성을 읽고 각각 부호 있는 32비트 길이 또는 부호 없는 32비트 크기로 변환해 쓴다. |

- 문자열 쓰기는 변환한 원문을 유지한다. 불리언 쓰기는 참이면 빈 문자열로 속성을 만들고 거짓이면 삭제한다. 잘못된 수신자는 변환 전에 TypeError를 낸다. setter를 인수 없이 직접 호출하면 dir, type, formMethod, formEnctype와 정수 세 가지는 undefined를 변환하며 나머지는 TypeError다. 변환 코드가 예외를 던지면 추가 대입은 없다.
- 정수는 앞쪽 HTML 공백과 부호 다음의 연속 십진 숫자를 읽는다. 음수이거나 2147483647을 넘거나 숫자가 없으면 길이는 -1, size는 20으로 읽는다. size의 0도 20으로 읽는다. 대입 시 정수 변환 뒤 길이가 음수거나 size가 0이면 IndexSizeError로 기존 속성을 보존한다. size가 2147483647을 넘으면 20을 쓴다.
- 렌더러가 소유한 입력의 변경은 [공통 렌더러](../../packages/renderer/src/document.mjs)의 속성 검사를 거친다. 실제 속성을 직접 변경하려는 경우 기존 DOM의 setAttribute와 removeAttribute와 같이 권한 거절을 InvalidCharacterError로 보고한다. 같은 객체로 앱이 교체하거나 지운 속성을 읽을 수 있다. 일반 DOM으로 복제한 입력의 변경은 원본에 영향을 주지 않는다.
- DOM에 기록한 키워드와 앱이 OS에 넘길 수 있는 값은 구분한다. 예를 들어 inputMode의 none은 DOM에서 읽을 수 있지만 앱의 [키보드 힌트](#키보드-힌트)로 지원하지 않는다. type 프로퍼티의 기본값이 text여도 직접 지정한 문자열이 text와 다르면 기존 모바일 선택 API가 거절할 수 있다. 이 변경은 렌더러가 허용하는 속성, 편집 종류나 포커스 이동을 늘리지 않는다. defaultChecked는 초기 checked 속성이다. 실제 체크 상태, 폼 제출·유효성 검사, IME에서의 길이 제한과 화면 너비는 이 표의 판정 대상이 아니다.

## 사용자가 입력하는 길이

2026-12-31 추가 · 0.1.0-draft · [구현 전 비교](../../plan/u06-max-length.md) · [사용 예](../api/html-observations.md#한-줄-입력의-길이-제한) · [관찰값](evidence/u06-max-length-2026-12-31/README.md)

- 한 줄 텍스트 input에 maxLength 또는 maxlength를 한 번 지정한다. [문서 어댑터](0102-react-document.md)는 0부터 2147483647 사이의 정수나 같은 범위의 ASCII 십진 숫자 문자열을 받는다. 두 표기에 값을 함께 주거나 범위를 벗어나거나 다른 요소에 지정하면 TypeError다. 문자열의 앞쪽 0은 유지한다. null·undefined·생략은 제한을 제거한다.
- 실제 문서 속성 maxlength는 [HTML 정수 변환](#html-공통-속성과-입력-속성)을 거친다. [입력 설정](../../crates/spinon-ffi/src/runtime_gpu/ffi/controls/input.rs)은 유효한 경우에만 OS 편집기에 숫자 maxLength를 보낸다. 이 경로는 렌더러의 쓰기 권한이나 앱에서 보내는 전체 값의 길이를 바꾸지 않는다.
- 사용자 삽입과 교체 때 선택 범위 밖의 UTF-16 길이를 한도에서 뺀다. 남은 칸이 없으면 새 문자는 들어가지 않는다. 선택한 문자는 지울 수 있다. 여러 글자를 한 번에 넣으면 들어가는 앞부분만 반영하고 서로게이트 쌍 중 앞쪽만 남기지 않는다. 결합 문자나 여러 이모지로 된 한 글자의 경계까지 보장하지 않는다.
- [Android](../../packages/cli/native/SpinonActivity.java)는 EditText 필터와 조합 종료를, [iOS](../../packages/cli/native/ios.mm)는 UITextField의 삽입·교체·편집 승인과 조합 종료를 사용한다. 조합 중인 내용은 유지하고 확정할 때 해당 구간에서만 남는 부분을 지운다. 같은 값을 확정할 때 추가 변경을 보내지 않는다. Android에서 기존 값에 조합 표시만 설정했다가 지운 경우는 본문을 유지한다. 읽기 전용을 해제할 때는 최신 한도를 사용한다.
- 위 동작은 사용자 편집 경로에 적용한다. 앱이 보낸 전체 값을 자르거나 길이 위반을 판정하지 않는다. 실기기 입력기, 클립보드·자동 채우기, 실행 취소·다시 실행, 조합 도중 한도와 제어 값이 함께 바뀌는 순서는 이 검증 범위에 포함하지 않는다.

## 읽기 전용 입력

2026-12-30 추가 · 0.1.0-draft · [사용 예](../api/html-observations.md#읽기-전용-입력) · [관찰값](evidence/u06-readonly-2026-12-30/README.md)

- 모바일 공통 렌더러는 input의 readOnly 또는 readonly 하나에 불리언을 받는다. true이면 값이 빈 readonly 속성을 만들고 false·null·undefined 또는 생략이면 제거한다. Vue와 Svelte 어댑터는 소문자 빈 속성을 true로 바꾼다. 양쪽 표기를 동시에 값과 함께 쓰거나 문자열을 전달하거나 다른 요소에 적용하면 TypeError다.
- 앱이 지정한 값은 적용한다. 읽기 전용 동안 변경 처리기를 분리하고 해제하면 최신 처리기를 사용한다. 런타임은 표시한 장면과 현재 노드를 대조하며, 네임스페이스 없는 readonly 속성이 있으면 속성의 문자열 값에 관계없이 사용자 편집을 거부한다. disabled 처리는 독립적이다.
- Android는 같은 EditText에서 키 입력을 분리하고 선택을 허용한다. 입력 필터는 잠그기 전에 얻은 연결의 본문 변경도 막는다. 잠금을 풀 때 원래 필터와 키 처리를 복원하고 키보드 힌트를 적용한다. iOS는 UITextField의 사용자 편집과 잘라내기·붙여넣기·삭제 메뉴를 막고 선택과 복사를 허용한다.
- 잠글 때 남은 조합 표시와 보류한 편집기 갱신을 정리한다. 포커스 이동과 조합 종료의 순서, 실기기의 키보드와 클립보드 동작은 이 비교로 확정하지 않는다.

## 키보드 힌트

2026-12-29 추가 · [사용 예](../api/html-observations.md#키보드-선택) · [검증 기록](evidence/u06-keyboard-2026-12-29/README.md)

- 모바일 문서의 input은 inputMode나 inputmode 중 하나에 문자열을 받는다. null과 undefined는 생략이다. 중복 값, 공백을 붙인 값, none 등 지원하지 않는 키워드, 다른 요소와 비문자열은 TypeError로 거부한다. 웹은 브라우저 규칙을 따른다.
- [공통 렌더러](../../packages/renderer/src/document.mjs)는 원문을 보존한다. [플랫폼 전달부](../../crates/spinon-ffi/src/runtime_gpu/ffi/controls.rs)가 ASCII 대소문자를 구분하지 않고 허용된 값만 입력란의 inputMode로 전달한다. 직접 설정한 미지원 DOM 값과 속성 제거는 기본 키보드를 요청한다. 같은 노드의 편집기를 재사용하고 값이나 선택을 힌트 때문에 초기화하지 않는다.
- [Android](../../packages/cli/native/SpinonActivity.java)는 기존 문자열 입력 리스너를 유지하고 입력기 힌트를 바꾼다. [iOS](../../packages/cli/native/ios.mm)는 UITextField의 keyboardType을 바꾼다. 포커스가 있고 힌트가 바뀔 때만 입력기를 갱신한다. 조합 표시가 있으면 [조합 종료](#조합-종료)까지 미룬다. 편집이 끝났다는 앱 이벤트나 새로운 제출 동작을 추가하지 않는다.

| 힌트 | Android 입력기 | iOS 키보드 |
| --- | --- | --- |
| text 또는 생략 | 일반 문자열 | Default |
| numeric | 숫자 | NumberPad |
| decimal | 소수점 있는 숫자 | DecimalPad |
| tel | 전화 | PhonePad |
| email | 이메일 주소 | EmailAddress |
| url | URI | URL |
| search | 일반 문자열과 검색 키 | WebSearch 또는 [Enter 키 표시](#enter-키-표시)에 따른 Default |

## Enter 키 표시

2026-12-29 추가 · [사용 예](../api/html-observations.md#enter-키-표시) · [비교 범위](../../plan/u06-enter-key.md)

- 모바일 한 줄 입력에는 enterKeyHint 또는 enterkeyhint 중 한 이름으로 문자열을 지정한다. [HTML 키워드](https://html.spec.whatwg.org/multipage/interaction.html#attr-enterkeyhint) 일곱 가지의 ASCII 대소문자를 구분하지 않는다. 두 이름에 모두 값을 주거나 지원하지 않는 요소, 빈 문자열, 앞뒤 공백, 알 수 없는 값, 비문자열을 사용하면 렌더러가 TypeError로 거부한다. null과 undefined는 생략이다. 웹은 브라우저 규칙을 따른다.
- 문서에는 원문을 저장한다. [컨트롤 조회](#네이티브-경계)는 input에 알려진 값이 있을 때만 JSON의 enterKeyHint에 정규화한 소문자 문자열을 보낸다. 렌더러를 거치지 않은 속성도 대조한다. 유효한 값이 없으면 입력 모드의 기존 기본 동작을 사용한다.
- Android의 [EditorInfo](https://developer.android.com/reference/android/view/inputmethod/EditorInfo)는 명시한 힌트를 inputMode의 검색 동작보다 우선한다. 생략하면 검색 모드는 IME_ACTION_SEARCH, 나머지는 IME_ACTION_UNSPECIFIED를 지정한다. OS가 실제 입력기에 보내는 동작은 다를 수 있다.
- iOS의 [UIReturnKeyType](https://developer.apple.com/documentation/uikit/uireturnkeytype)에는 previous 전용 값이 없다. previous와 enter에는 기본 Return을 요청한다. 숫자 키보드처럼 Return이 없는 배열도 있다.
- iOS에서 inputMode가 search이고 유효한 Enter 키 힌트가 없거나 go이면 WebSearch를 쓴다. 그 밖의 유효한 Enter 키 힌트에는 Default 키보드를 써서 요청한 동작 표시를 우선한다. 이때 키보드의 마침표 전용 키가 사라지거나 열어 둔 숫자판이 문자판으로 바뀔 수 있다. 문서의 inputMode와 값은 그대로다. 생략 시 Return 설정이 기본값이어도 WebSearch가 이동을 표시할 수 있다. [키를 직접 탭한 기록](evidence/u06-keyboard-screen-2026-12-29/README.md)에서 이전 호스트와 비교했다.

| 속성 | Android IME_ACTION | iOS UIReturnKey |
| --- | --- | --- |
| enter | NONE | Default |
| done | DONE | Done |
| go | GO | Go |
| next | NEXT | Next |
| previous | PREVIOUS | Default |
| search | SEARCH | Search |
| send | SEND | Send |

같은 편집기의 입력 모드와 Enter 키 요청이 함께 달라져도 한 번만 입력기를 갱신한다. Android의 조합 범위와 iOS의 markedTextRange가 있는 동안은 갱신을 보류하고 조합이 끝난 뒤 최신 응답을 적용한다. 새 제출 이벤트나 앱이 구현한 포커스 이동은 없다. Android는 플랫폼의 편집기 동작을 따르고 iOS에서는 기존처럼 Return 처리 시 포커스를 해제한다. 키보드의 실제 글자·아이콘과 입력기별 동작은 보장하지 않는다.

## 제어 값이 달라질 때의 선택

2026-12-29 추가 · 0.1.0-draft · [사전 판정 기준](../../plan/u06-selection.md) · [입력과 화면](evidence/u06-selection-2026-12-29/README.md)

입력란의 값이 앱에서 돌아오면 OS 편집기의 **현재 문자열**과 비교한다. 사용자가 입력하기 전의 앱 상태와 비교하면 이미 입력한 문자를 다시 쓰면서 중간 커서가 사라질 수 있다.

- 편집기와 응답이 같으면 값을 대입하지 않는다. 글자 사이의 커서와 아직 교체하지 않은 선택 범위는 유지된다.
- 응답이 다르면 [HTML의 value 대입](https://html.spec.whatwg.org/multipage/input.html#dom-input-value)에 맞춰 선택을 해제하고 새 문자열 끝에 커서를 둔다. 새 값이 비어 있으면 위치는 0이다. 길이가 같은 치환에도 적용한다. 예를 들어 a💙c의 끝은 UTF-16 기준 4다.
- [조합 중](#조합-종료)에는 적용을 보류한다. 조합이 끝나면 마지막 유효 응답으로 같은 비교를 한다. 새 입력이 있거나 편집기가 교체되었으면 이전 응답을 적용하지 않는다. 커서 이동 자체는 앱에 편집을 보내지 않는다.
- [Android](../../packages/cli/native/SpinonActivity.java)는 EditText에 값을 쓴 뒤 실제 길이로 선택을 설정한다. [iOS](../../packages/cli/native/ios.mm)는 UITextField에 값을 쓴 뒤 문서 끝의 길이 0인 범위를 사용한다. 이 동작은 입력란에 포커스를 요청하지 않는다.
- 한 줄 제어 입력에서 확인한 동작이다. [앱의 선택 요청](#앱에서-선택-범위-지정)은 값 응답과 구분한다. 모바일 JS는 [편집기의 선택](#선택-위치의-관측)을 읽는다. 원문과 변환 결과의 글자별 대응 관계를 추정하지 않는다. 다중 행, 실기기 키보드별 조합 순서와 보조 기술의 발화는 별도다.

## 편집 이벤트 전달

2026-12-30 · 내부 0.1.0-draft · [사용 예](../api/html-observations.md#편집-중인-입력과-이벤트) · [사전 기준](../../plan/j12-editor-input.md) · [실행 기록](evidence/j12-editor-input-2026-12-30/README.md)

### 승인과 전파 순서

1. [Android](../../packages/cli/native/SpinonActivity.java)는 EditText의 조합 span을, [iOS](../../packages/cli/native/ios.mm)는 UITextField의 markedTextRange를 읽는다. 값과 위치, 조합 여부는 같은 편집 통지에서 복사한다. 앱이 다시 설정하는 값은 입력으로 보내지 않는다. Android는 같은 문자열에 조합 표시만 다시 붙인 경우도 보내지 않는다. 길이가 같은 다른 문자나 조합 중이 아닌 교체까지 제외하지 않는다.
2. [편집 진입점](../../crates/spinon-ffi/src/runtime_gpu/ffi/controls/selection.rs) spinon_runtime_gpu_host_editor_input의 인자는 host, node, text, length, anchor, caret, composing, timeout_ms, output, output_capacity다. UTF-16 두 위치는 각각 0 이상 length 이하다. 둘 다 -1이면 위치가 없다. composing은 0 또는 1이다. 이 밖의 값은 인수 오류다. 수명, 길이 한도, 대상 거절과 성공 후 draw는 [기존 편집 호출](#네이티브-경계)과 같다.
3. [문서 소유 스레드](../../crates/spinon-runtime/src/session/actor.rs)가 현재 장면, 노드의 소유권과 편집 가능 여부를 확인한다. 새 값과 위치를 해당 입력에만 보관한 뒤 [V8의 내부 전파 함수](../../native/v8/src/spinon_abort_facade.inc)는 실제 문서 wrapper로 input을 한 번 보낸다. [InputEvent](../../native/v8/src/spinon_input_events.inc)는 UIEvent를 상속한다. OS 경로의 isTrusted, bubbles, composed는 참이며 cancelable은 거짓이다.
4. 캡처와 대상의 DOM 리스너 뒤에 앱 처리기를 호출한다. onEvent의 첫 인자는 노드 번호, 둘째는 전체 문자열, 셋째는 undefined, 넷째는 같은 InputEvent다. 문서 캡처에서 전파를 막거나 대상에서 즉시 중단하면 앱 처리기는 실행되지 않는다. 처리기가 전파를 중단하면 문서 버블을 막는다. 전송이 끝나면 경로와 currentTarget을 지운다. 이전 호스트가 이벤트를 주지 않으면 세 어댑터는 기존 형식의 값 객체를 전달한다.

### 입력값과 요청한 선택의 수명

[입력값 조회](../../crates/spinon-runtime/src/host/document/query.rs) 17은 해당 편집을 처리하는 동안 새 문자열과 조합 여부를 제공한다. getAttribute('value')는 마지막 문서 변경에서 저장한 속성이다. 처리 도중 읽는 값과 다를 수 있다. 앱이 같은 노드의 새 값을 확정하면 그 값으로 바뀐다. [선택 요청](../../crates/spinon-runtime/src/host/document/selection.rs)은 새 문자열 길이 안으로 제한한다. 같은 값을 확정하는 변경 묶음 끝에 마지막 요청을 넣는다. 이미 문서와 같은 문자열을 편집할 때는 기존 단일 선택 연산을 사용한다.

다른 입력의 속성 변경이나 실패한 변경 묶음은 대기 중인 선택을 소모하지 않는다. 앱이 값을 변환하면 이전 요청을 버리고 새 값 끝에 커서를 둔다. 입력 처리가 끝날 때까지 받아들이지 않은 문자열과 요청은 폐기한다. 실패한 변경과 같은 값의 재입력은 [문서 테스트](../../crates/spinon-runtime/src/host/document/selection_tests.rs)에서 구분한다.

### 현재 값과 초기값

2027-01-01 추가 · 0.1.0-draft · [공개 예제](../api/html-observations.md#한-줄-입력의-초기값과-현재-값) · [실행 자료](evidence/u06-input-default-value-2027-01-01/README.md)

- [입력 상태](../../crates/spinon-core/src/document/input.rs)는 HTML의 value 속성과 별도로 현재 값을 보관한다. 별도 값이 없을 때 초기값을 읽고 CR과 LF를 제외한다. 직접 대입한 빈 값도 보관한다. value에 null을 쓰면 빈 문자열이 된다. defaultValue는 DOMString으로 바꾸므로 null은 네 글자다. 앱 렌더러가 소유한 입력의 현재 값과 초기값을 DOM에서 바꿀 수 없다.
- [조회 17](../../crates/spinon-runtime/src/host/document/query.rs)은 index 0일 때 현재 값과 함께 비트 1에 값 분리 방식인지, 비트 2에 현재 값과 초기값이 모두 없었는지를 담는다. index 1의 편집 중 플래그는 유지한다. index 2는 직접 대입한 값이 있으면 exists 1과 UTF-16 본문을 돌려준다. 직접 쓴 값이 없으면 exists 0이고 [주소 바깥 공백 보정](#입력-종류와-선택)은 value 1, [이메일 목록의 항목별 보정](#이메일-입력과-주소-목록)은 value 2를 함께 보낸다. [복제](../../native/v8/src/spinon_dom_clone.inc)는 이 값과 속성을 한 묶음으로 복사한다. 현재 편집 중인 임시 관찰, 선택 요청과 앱 오류는 복사하지 않는다.
- [변경 15](../../crates/spinon-runtime/src/host/document/batch.rs)는 위치 지정 없이 새 노드를 초기화하거나 일반 DOM 입력에 한 건만 대입한다. 선택 가능한 기존 입력에서는 같은 값일 때만 허용한다. 그 외 값과 선택은 [변경 13](#한-줄-범위-교체)으로 함께 처리한다. 속성과 현재 값은 UTF-16 보유량을 각각 차지한다. 거절된 묶음의 값과 선택, 문자열 비용은 공개하지 않는다.
- 지원 범위는 한 줄 텍스트 입력이다. 값과 속성을 분리하는 다른 유형에서도 이 저장 방식을 쓰며, text에서 number로 바꿨다가 돌아오는 유효한 숫자 문자열 한 건을 확인했다. [속성이 곧 값인 종류로 전환](#입력-종류를-바꿀-때의-값)하는 경우는 아래 규칙을 적용한다. 숫자는 [현재 값 보정](#숫자-입력의-현재-값)을 거친다. 날짜의 자체 문법과 보정, 실제 파일 선택과 폼 초기화는 별도 범위다. 일반 DOM 입력의 모바일 화면 표시 제한은 유지한다.

### 숫자 입력의 현재 값

2027-01-01 · 0.1.0-draft · [비교 기준](../../plan/u06-number-value.md) · [실행 기록](evidence/u06-number-value-2027-01-01/README.md) · [앱 예제](../api/html-observations.md#숫자-입력의-문자열과-숫자)

- [현재 값](../../crates/spinon-core/src/document/input.rs)은 유한한 십진수의 원문이나 빈 문자열이다. 소수와 지수 표기를 허용한다. 숫자 입력에서 value 속성을 새로 읽을 때는 줄바꿈을 제거하기 전에 판정한다. 이미 편집했으면 속성만 바뀐다. text, url 등에서 전환할 때에는 그때의 현재 값을 검사한다. hidden, file 등에서 넘어오면 속성 원문으로 판정한다.
- 초기값을 따르던 입력의 값이 비워진 뒤 text로 전환해도 사라진 문자를 복원하지 않는다. [조회](../../crates/spinon-runtime/src/host/document/query.rs)의 inputValue 보조 인수 2에서 직접 대입한 값이 없을 때 결과 0은 기본 처리, 1은 공백 제거, 2는 목록 항목별 공백 제거, 3은 숫자 판정에 따라 비워진 초기값이다. [복제](../../native/v8/src/spinon_dom_clone.inc)는 한 묶음 안에서 이 처리를 재현한다. 임시 속성 변경도 묶음 한도에 포함한다.
- [V8](../../native/v8/src/spinon_dom_facade.inc)은 valueAsNumber로 읽을 때 빈 문자열이면 NaN, 음수 0이면 양수 0을 돌려준다. 숫자 대입은 수신자 확인, 인수 변환과 무한대 거부, 변경된 종류 확인 순으로 처리한다. 유한한 수의 문자열이나 NaN에 해당하는 빈 값은 직접 대입한 현재 값이다. 공개 접근자를 다시 호출하지 않는다. 날짜·시각과 range는 별도 변환이 필요해 NotSupportedError로 남긴다.
- 직접 보낸 SetInputValue의 잘못된 숫자 문자열은 InvalidInputValue로 거부한다. [문서 보유량](../../crates/spinon-runtime/src/host/document/batch.rs)은 종류 변경에서 지워진 편집값의 UTF-16 단위만 반환하며 변경 묶음이 실패하면 원문, 선택과 보유량을 유지한다. 숫자 입력에서는 선택 위치를 제공하지 않는다.

### 입력 종류를 바꿀 때의 값

2027-01-01 · 0.1.0-draft · [비교 기준](../../plan/u06-input-modes.md) · [원본과 세션](evidence/u06-input-modes-2027-01-01/README.md) · [앱 예제](../api/html-observations.md#입력-종류-전환과-속성-값)

- [입력 상태](../../crates/spinon-core/src/document/input.rs)에서 종류가 hidden, button, submit, reset, image, checkbox, radio로 바뀌면 편집한 현재 값이 비어 있지 않을 때만 value 속성에 옮긴다. 속성이 이미 있으면 순서를 유지하고 없으면 끝에 붙인다. 빈 편집값이나 초기값을 따르던 상태에서는 기존 원문과 속성 유무를 유지한다. 두 경우 모두 별도 값과 선택 상태를 없앤다. 다시 text로 돌아오면 원문을 따라간다.
- [값 조회](../../crates/spinon-runtime/src/host/document/selection.rs)는 이 일곱 종류에서 속성의 UTF-16 원문을 돌려준다. 속성이 없으면 checkbox와 radio는 on이고 나머지는 빈 문자열이다. 명시한 빈 값은 모두 빈 문자열이다. 이 기본값은 속성을 만들지 않는다. 복제도 같은 규칙을 적용한다.
- file로 전환하면 이전 현재 값을 속성에 옮기지 않는다. 파일이 선택되지 않은 상태에서 속성 원문은 defaultValue로만 읽고 현재 값은 비어 있다. [V8 대입](../../native/v8/src/spinon_dom_facade.inc)은 인수 변환 뒤의 종류를 기준으로 file에서 비어 있지 않은 문자열을 InvalidStateError로 거부한다. 빈 문자열과 null은 원문을 바꾸지 않는다. 파일 선택과 FileList는 미지원이다.
- [문서 변경](../../crates/spinon-runtime/src/host/document/batch.rs)에서 속성으로 옮긴 문자는 한 번만 센다. 기존 value 속성 비용을 빼고 새 속성 이름과 내용까지 합산한다. 한도 초과나 뒤이은 명령 실패 시 값, 선택과 문자열 보유량을 모두 유지한다. 앱이 소유한 입력을 다른 작성자가 변경할 수 없다.

### 합성 이벤트와 제한

새 InputEvent를 만들 때 data, inputType과 isComposing을 복사한다. dataTransfer는 null, getTargetRanges()는 호출마다 새 빈 배열이다. 형식 이름 누락, 지원하지 않는 dataTransfer나 비어 있지 않은 targetRanges는 TypeError다. dispatchEvent로 보낸 이벤트는 신뢰되지 않는다. 앱 상태나 OS 편집값을 자동으로 바꾸지 않는다.

OS가 보낸 입력의 data와 inputType은 각각 null과 빈 문자열이다. 현재 전달하는 원문은 편집 후 전체 값이며 편집 의도는 확인할 수 없다. beforeinput, compositionstart·update·end, 키별 취소, 클립보드와 React SyntheticEvent 전체는 이 계약에 포함하지 않는다.

## 입력 사이의 포커스 이동

2026-12-30 · 0.1.0-draft · [비교 계획](../../plan/j12-editor-focus.md) · [처리기와 전파](../api/html-observations.md#한-줄-입력의-포커스) · [실행 근거](evidence/j12-editor-focus-2026-12-30/README.md)

- [Android](../../packages/cli/native/SpinonActivity.java)와 [iOS](../../packages/cli/native/ios.mm)는 한 UI 차례의 관찰을 모아 새 포커스를 가진 입력부터 전달한다. 두 입력을 오갈 때 해제부터 처리하면 이전 키를 잃는다. Android는 실제 활성 뷰를 읽는다. iOS는 편집을 시작한 필드를 약하게 보관하고 전송 직전에 첫 응답자인지 확인한다. 활성 입력과 기존 필드의 값·위치는 각각 [선택 관찰](#선택-위치의-관측)을 통과해야 한다.
- [문서 소유 스레드](../../crates/spinon-runtime/src/session/actor.rs)는 관찰 전후의 활성 키가 다를 때만 포커스 변경을 전송한다. 같은 위치라도 포커스 변경을 전송하며 한 관찰의 선택 알림은 별도 작업으로 예약한다. 관찰이 거절되면 이전 키를 유지한다. [문서 조회](../../crates/spinon-runtime/src/host/document/query.rs) 18은 node_id와 index가 0일 때 활성 입력의 외부 키를 반환한다. 활성 입력이 없으면 exists가 0이다. 다른 대상과 인덱스는 거부한다.
- [내부 진입점](../../native/v8/include/spinon_v8.h) spinon_v8_runtime_editor_focus는 소유 스레드에서 호출한다. from과 to는 이전·현재 외부 키다. 0은 해당 입력이 없다는 뜻이다. node_id는 새 입력의 키, 이탈이면 이전 입력의 키다. selection은 -1이 유지, 0이 커서 이동, 1이 범위 변경이다. 예를 들어 A의 키가 14이고 B가 41이면 위치가 그대로인 이동은 `spinon_v8_runtime_editor_focus(runtime, 41, 14, 41, -1)`이다. 음수 키, 중복 이동, 다른 node_id나 범위를 벗어난 selection은 -1로 거부한다.
- [문서 이벤트](../../native/v8/src/spinon_dom_events.inc)는 blur와 focusout을 전파하는 동안 새 활성 입력을 숨긴다. 진입 전 새 키가 남아 있는지 확인한다. 비활성화·분리·회수로 키가 사라지면 조회에서 제외한다. 이전 입력의 늦은 해제는 새 활성 키를 지우지 않는다. [FocusEvent](../../native/v8/src/spinon_input_events.inc)는 UIEvent를 상속한다. OS가 알린 이벤트는 isTrusted와 composed가 참이고 cancelable은 거짓이다.
- [공통 렌더러](../../packages/renderer/src/document.mjs)는 한 줄 입력의 onFocus와 onBlur에 함수나 빈 값을 받는다. 다른 타입은 TypeError다. 읽기 전용에서도 등록하고 disabled이면 해제한다. [전파](../../native/v8/src/spinon_abort_facade.inc) 중 대상의 처리기에서 네 번째 인자로 이벤트를 전달한다. 다른 이벤트와 구분하며 처리기 교체만으로 문서를 변경하지 않는다. [전환 이벤트](0081-c04-12-root-html-default-runtime.md#전환의-이벤트)는 대상에서 문서까지 올라가면서 요소마다 DOM 리스너 다음에 그 요소의 키와 이벤트를 같은 자리로 전달한다. `stopPropagation()`으로 멈춘다.
- 서로 다른 UI 차례에 포커스가 따로 빠지고 다시 들어오면 두 전환의 상대는 null이다. OS가 알려 주지 않은 이동 대상을 추정하지 않는다. 키보드·보조 기술의 포커스 이동, 강제 제거 시 알림과 모든 입력 종류의 동작은 검증 범위에 포함하지 않는다.

## 포커스에 따른 스타일

2026-12-30 · 0.1.0-draft · C20·U06 · [사용 예](../api/html-observations.md#포커스-선택자) · [비교 방법](../../plan/c20-editor-state.md) · [앱 화면](evidence/c20-editor-state-2026-12-30/README.md)

- [현재 문서의 사본](../../crates/spinon-core/src/document/snapshot.rs)에 검증된 편집기의 Focus와 FocusVisible을 반영한다. 입력 속성과 선택 요청은 덮어쓰지 않는다. [Stylo 일치 검사](../../crates/spinon-style/src/stylo_dom/selectors.rs)는 자신과 자손의 포커스를 확인한다. 이탈 처리기 안에서는 이전 입력과 다음 입력이 연결된 동안 공통 조상에만 FocusWithin을 표시한 [검색용 사본](0140-selectors.md)을 사용한다. 다음 입력이 없으면 일치하는 요소도 없다.
- [문서 스레드](../../crates/spinon-runtime/src/session/actor.rs)는 동기 이벤트 전파가 끝나면 이전 키를 지운다. 처리기에서 노드를 제거하거나 비활성화할 수 있으므로 최종 문서의 활성 입력을 다시 읽는다. 편집기 포커스 전환과 처리기의 동기 변경은 함께 제출한다. 진단의 editor_focus_changed=true는 포커스 이동을, host_document_changed는 문서 번호 변경 여부를 나타낸다.
- [스타일 계산](../../crates/spinon-runtime/src/session/ua_cascade.rs)은 포커스 전환마다 스타일 번호를 하나 올리고 조상과 형제까지 다시 계산한다. 이전 스타일 번호로 완성한 장면은 최신 문서의 결과로 쓰지 않는다. 스타일 사본을 접수하면 세션 잠금을 놓고 기존 호스트의 문서 갱신 함수를 깨운다. 포커스만으로 문서·렌더 트리 번호는 바뀌지 않는다. 선택 위치만 바뀌거나 동일한 포커스가 다시 오면 이 재계산을 요청하지 않는다.
- [레이아웃 회귀 검사](../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests/editor_focus.rs)는 일반 입력, 읽기 전용 입력, 복귀와 이탈에서 형제의 너비와 높이를 확인한다. 포커스 규칙이 없는 앱에서도 실제 이동은 스타일 계산을 요청한다. 스타일 의존성에 따른 생략, 다른 컨트롤과 키보드 탐색의 표시 규칙, OS의 포커스 표시 모양과 실기기 성능은 미검증이다.

## 필수 여부와 선택자

2026-12-31 · 0.1.0-draft · C20·U06 · [사용 예](../api/html-observations.md#필수-입력과-선택-입력) · [구현 전 비교](../../plan/c20-required.md)

- [공통 렌더러](../../packages/renderer/src/document.mjs)는 input의 required를 불리언으로 받고 참일 때만 빈 문자열 속성을 쓴다. Vue와 Svelte의 빈 속성은 먼저 참으로 바꾼다. 속성만 바꾸면 기존 편집기와 입력 처리기는 유지한다. 문서 조회와 스타일 계산은 같은 [폼 상태](../../crates/spinon-style/src/stylo_dom/form_controls.rs)를 사용한다.
- [Chrome 비교](evidence/c20-required-2026-12-31/README.md)에서 HTML input·textarea·select는 이름공간 없는 required 속성이 있으면 :required, 없으면 :optional에 해당했다. button 요소와 hidden, range, color, submit, image, reset, button 종류의 input은 속성 유무에 관계없이 :optional에만 해당했다. 종류는 ASCII 대소문자를 구분하지 않으며 잘못된 값은 텍스트 입력으로 판정한다. 다른 요소와 다른 이름공간의 요소는 두 선택자에 모두 해당하지 않는다.
- 선택자 판정은 같은 이름의 라디오 그룹에서도 해당 노드의 속성을 따른다. disabled와 readonly, 현재 입력값으로 필수 여부를 바꾸지 않는다. [배치 검사](../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests/required.rs)는 속성을 제거한 뒤 다시 넣을 때 문서 조회와 형제 너비를 매번 새로 계산한 결과와 대조한다.
- 여러 입력 종류는 스타일 엔진에서 비교했다. 앱 편집기와 화면은 한 줄 텍스트 입력으로 확인했다. 필수 값 누락에 대한 검사는 다음 절에서 다룬다. 폼 전송과 보조 기술의 필수 항목 안내는 별도 범위다.

## 유효성 조회와 검사

2026-12-31 · 0.1.0-draft · C20·U06·J10·J12 · [앱 계약과 예제](../api/html-observations.md#한-줄-입력의-유효성) · [구현 전 기준](../../plan/c20-validity.md) · [대조 자료](evidence/c20-validity-2026-12-31/README.md)

[스타일 엔진](../../crates/spinon-style/src/stylo_dom/form_controls.rs)의 text_validity는 HTML input에 대해 검사 대상 여부와 필수 값 누락, 주소 형식 오류, [숫자 입력의 범위와 간격](#숫자-입력의-범위와-간격), [앱이 지정한 오류](evidence/c20-custom-validity-2026-12-31/README.md)를 따로 구한다. :valid와 :invalid는 검사 대상만 선택한다. 검사 대상에서 오류가 없으면 :valid, 하나라도 있으면 :invalid에 일치한다. :required는 오류와 무관하다.

- 문서 앱은 한 줄 텍스트 입력을 사용한다. 스타일과 직접 만든 DOM은 text, search, tel, password, url, email, number, 종류를 생략했거나 알 수 없어 text로 처리하는 경우를 다룬다. number 이외에서 pattern이나 minlength가 있거나 위에 나열하지 않은 등록 종류이면 이 판정을 제공하지 않으며 두 선택자 모두 일치하지 않는다. OS 편집기 종류가 늘어나지는 않는다. 프로그램으로 긴 값을 지정해도 maxlength로 유효성 오류를 만들지 않는다. 편집기의 [입력 길이 제한](../api/html-observations.md#한-줄-입력의-길이-제한)은 별개로 동작한다.
- readonly, disabled, 비활성 fieldset 아래의 입력은 검사와 값 누락에서 모두 제외한다. 첫 legend의 자손은 기존 예외를 따른다. datalist 아래의 편집 가능한 필수 입력은 비어 있으면 값 누락이지만 검사 대상에서 제외한다. 이 경우 valid는 거짓이고 checkValidity()는 이벤트 없이 참이다.
- [문서 조회](../../crates/spinon-runtime/src/host/document/query.rs) 25번은 입력의 연결 키, 인덱스 0, 빈 이름을 받는다. 지원하는 입력이면 exists는 1이고 value의 비트 0은 검사 대상, 비트 1은 값 누락, 비트 2는 앱 오류, 비트 3은 형식 오류다. 비트 4~6은 숫자 범위와 간격 오류다. 결과 문자열은 없다. 26번은 같은 인수와 판정에 검사 대상인 입력의 앱 오류 문구를 더한다. 오류가 없거나 검사 대상에서 제외됐으면 빈 문자열이다. 지원하지 않는 요소나 조건이면 exists는 0이다. 잘못된 키와 인수는 거절한다. [조회 경로](../../crates/spinon-style/src/stylo_dom/query.rs)는 분리한 입력도 그 트리의 조상부터 읽는다. 편집 중인 노드에만 현재 값이 비었는지를 사용하며 문서나 선택을 쓰지 않는다.
- [입력 오류 변경](../../crates/spinon-runtime/src/host/document/custom_validity.rs) 14번은 DOM 작성자 0이 단독으로 보낸 노드와 UTF-16 문구를 받는다. 한 번에 1,048,576단위 이하를 받으며 CRLF와 단독 CR은 LF로 바꾼다. NUL과 짝 없는 서로게이트를 보존한다. 정규화한 길이를 문서의 총 16,777,216단위 안에 포함하고 교체·해제·노드 회수 때 반영한다. 실패하면 이전 상태를 유지한다.
- [문서 변경](../../crates/spinon-core/src/document/mutation.rs)은 현재 세대의 HTML input에만 적용한다. 기존 소유자의 권한으로 문구만 바꾸고 값, 선택과 속성은 유지한다. 같은 문구를 다시 설정하면 변경 번호가 증가하지 않는다. 오류가 생기거나 사라질 때 [스타일 갱신](../../crates/spinon-runtime/src/session/ua_cascade/invalidation.rs)은 해당 요소와 형제 선택자를 다시 평가한다.
- [V8 문서](../../native/v8/src/spinon_dom_validity.inc)는 입력과 ValidityState를 약한 키로 연결한다. 상태 객체가 살아 있으면 해당 입력도 유지한다. 검사 대상이고 값 누락, 주소 형식 오류 또는 앱 오류가 있는 checkValidity() 호출만 [이벤트 경로](../../native/v8/src/spinon_abort_facade.inc)를 통해 신뢰된 취소 가능 이벤트를 동기 전송한다. 앱이 덮어쓴 matches나 dispatchEvent는 호출하지 않는다. 이벤트 전송이 설치되지 않은 세션에서 실패를 통지하려 하면 NotSupportedError다.

### 숫자 입력의 범위와 간격

2027-01-01 · 0.1.0-draft · [사전 비교](../../plan/c20-number-validity.md) · [실행 기록](evidence/c20-number-validity-2027-01-01/README.md) · [앱 예제](../api/html-observations.md#숫자-입력의-범위와-간격)

- [숫자 제약](../../crates/spinon-style/src/stylo_dom/form_controls/number_input.rs)은 현재 값과 min, max, step, value 속성을 같은 문법으로 검사한다. 잘못된 경계는 버린다. 양끝은 포함한다. min이 max보다 크면 두 오류가 동시에 있을 수 있다. 비어 있는 값은 범위와 간격 오류가 없다.
- step이 ASCII 대소문자를 구분하지 않는 any이면 검사하지 않는다. 미지정, 변환 실패, 0 이하는 1로 처리한다. 최솟값이 유효하면 여기서 시작하며, 없으면 현재 값과 구별되는 value 속성 원문을 사용한다. 둘 다 없거나 잘못되었으면 0에서 시작한다.
- 기준 브라우저에 맞춰 십진 계수를 18자리로 제한한다. 부호 없는 정수부의 선행 0을 제외하고 자릿수를 센다. 기준과의 차이가 간격의 2^53배를 넘으면 간격 오류를 내지 않는다. 그 안에서 가장 가까운 배수와의 차이가 간격의 2^-24 이하면 허용한다. 모든 극단값에서 정밀도가 같다고 보장하지 않는다.
- [선택자 판정](../../crates/spinon-style/src/stylo_dom/selectors.rs)은 검사 대상에만 적용한다. 빈 값은 :in-range, 유효한 경계가 없는 비어 있지 않은 값은 양쪽 모두 불일치다. 경계가 있으면 그 안에서 :in-range, 범위를 벗어나면 :out-of-range다. 간격 오류는 :invalid에 영향을 주지만 경계 판정을 바꾸지 않는다.
- [문서 조회](../../crates/spinon-runtime/src/host/document/query.rs) 25·26의 비트 4, 5, 6은 각각 하한 미달, 상한 초과, 간격 오류다. 검사 대상에서 제외해도 이 값은 유지한다. [기본 문구](../../native/v8/src/spinon_dom_validity.inc)는 앱 오류, 값 누락, 경계 오류, 간격 오류 순으로 적용한다. OS 편집 중인 요소가 숫자 종류로 바뀌면 편집이 끝나기 전에는 유효성 판정을 제공하지 않는다.
- [HTMLFieldSetElement](../../native/v8/src/spinon_dom_html_elements.inc)의 disabled는 [불리언 속성](../../native/v8/src/spinon_dom_reflection.inc)을 반영한다. 복제한 요소는 별도의 속성을 가진다. 실제 수신자가 아닌 객체와 직접 생성은 TypeError다. 그룹의 다른 전용 API는 이 항목에서 다루지 않는다.

### 주소 형식 오류

2027-01-01 · 0.1.0-draft · [기준](../../plan/c20-url-validity.md) · [세션 비교](evidence/c20-url-validity-2027-01-01/README.md) · [앱 예제](../api/html-observations.md#주소-입력의-형식-확인)

- type이 ASCII 대소문자 구분 없이 url이면 줄바꿈 제거와 양 끝 HTML 공백 보정을 거친 현재 값으로 [주소 형식](../../crates/spinon-style/src/stylo_dom/form_controls/url_input.rs)을 검사한다. 비어 있으면 typeMismatch는 거짓이다. 이메일과 URL을 제외한 지원 문자열 입력도 거짓이다. 비어 있지 않은 주소는 기준 URL 없이 해석한다. 문자열을 덮어쓰거나 네트워크 요청을 보내지 않는다.
- Chrome 159에서 본 호스트 공백을 처리하기 위해 국제 도메인 이름 검사만 실패하면 일반 공백, U+00A0, U+3000과 %20을 밑줄로 바꾼 사본을 다시 파싱한다. 포트와 IP도 재검사한다. 계층 경로의 짝 없는 서로게이트는 오류다. 이 호환 처리는 유효성 조회에만 쓰며 이동·요청·허용 목록에 사용할 주소를 제공하지 않는다. 전체 브라우저의 URL 문법 일치는 미검증이다.
- 형식 오류가 있으면 valid는 거짓이다. 검사 대상이면 앱 문구가 우선하고 형식 오류만 남으면 기본 문구를 V8에서 반환한다. 검사에서 제외되면 형식 오류를 보존하되 두 선택자에서 빠지고 메시지도 숨긴다. 앱 렌더러의 OS 편집기는 계속 text만 받는다. 편집 중인 노드가 url로 바뀌어 새 값의 형식을 알 수 없는 동안은 미지원으로 처리한다.

## 이메일 입력과 주소 목록

2027-01-01 · 0.1.0-draft · [기준](../../plan/c20-email-validity.md) · [세션 비교](evidence/c20-email-validity-2027-01-01/README.md) · [앱 예제](../api/html-observations.md#이메일-주소와-목록-검사)

- [한 줄 입력](../../crates/spinon-core/src/document/input.rs)은 email에서 CR·LF를 제거하고 양 끝의 HTML 공백을 뺀다. multiple이 있으면 쉼표마다 같은 보정을 한다. 구분자는 유지한다. 변경 15는 보정이 끝난 값만 받는다. 문자 위치 선택과 OS 편집기 연결은 제공하지 않는다.
- [단일 주소](../../crates/spinon-style/src/stylo_dom/form_controls/email_input.rs)는 @ 앞에 ASCII 영숫자 또는 아래 기호가 한 글자 이상 있어야 한다. 뒤에는 점으로 구분한 1~63자의 ASCII 영숫자와 하이픈을 쓰며 하이픈은 각 부분의 양 끝에 올 수 없다. 하이픈, 점이나 @를 다른 유니코드 문자로 바꾸지 않는다. 도메인 조회와 국제화 주소 변환은 하지 않는다.

```text
.!#$%&'*+/=?^_`{|}~-
```

- [조회 25·26](#유효성-조회와-검사)의 형식 오류 비트는 비어 있지 않은 값에서 단일 주소 검사에 실패하면 켠다. 목록은 한 항목이라도 비었거나 틀리면 켠다. 빈 값 자체는 필수 여부로만 판정한다. 앱 오류를 우선하고 형식 오류 안내는 “이메일 주소를 입력하세요.”다. OS 편집 중 종류가 바뀌어 값을 확인할 수 없거나 pattern·minlength가 있으면 유효성을 제공하지 않는다.
- [변경 묶음](../../crates/spinon-runtime/src/host/document/batch.rs)에서 일반 DOM이 기존 이메일 입력의 multiple을 한 건 쓰거나 실제로 제거하면 보정된 현재 값을 기본값과 독립시킨다. 값과 속성 비용을 한 번에 검사한다. 초기 속성 묶음과 복제는 이 직접 편집이 아니다. 이미 편집한 값은 종류와 목록을 바꿀 때 실제 제거된 공백만큼 보유량에서 한 번만 뺀다.
- [현재 값 조회](../../crates/spinon-runtime/src/host/document/query.rs) 인덱스 2에서 exists가 0이면 value 0은 줄바꿈 처리만, 1은 바깥 공백 보정, 2는 항목별 보정을 뜻한다. [복제](../../native/v8/src/spinon_dom_clone.inc) 시 원래 종류와 multiple 유무를 복원한다. 복제 뒤에도 초기값을 따르는 상태를 유지한다. 다른 종류로 바꿀 때 이미 보정된 값은 유지하되 속성이나 파일 입력으로 전환할 때는 [종류별 규칙](#입력-종류를-바꿀-때의-값)을 적용한다.

## 편집 가능 여부와 안내 문구

2026-12-30 · 0.1.0-draft · C20·U06 · [사용 예](../api/html-observations.md#편집-가능-여부와-안내-문구) · [비교 기준](../../plan/c20-editor-eligibility.md) · [앱 실행](evidence/c20-editor-eligibility-2026-12-30/README.md)

- [폼 요소 판정](../../crates/spinon-style/src/stylo_dom/form_controls.rs)은 HTML 문서의 HTML 요소와 이름공간이 없는 속성을 본다. 한 줄 텍스트 입력은 비활성 상태나 readonly 속성이 있으면 읽기 전용이다. readonly의 문자열 값으로 참과 거짓을 정하지 않는다. 비활성 fieldset의 첫 legend 자손 예외도 기존 비활성 판정과 같다. `:read-only`는 `:read-write`의 여집합이다.
- [문서 조회](0140-selectors.md)는 입력 전파 중인 요소의 키와 값이 비었는지만 추가로 참조한다. 조합 중인 값도 같다. `:placeholder-shown`은 그 요소에만 편집 중인 값으로 판정한다. `[value]`와 다른 요소의 조회, 스타일 계산에 넘기는 문서 사본을 덮어쓰지 않는다. 입력이 끝나면 확정한 문서 값으로 돌아간다. [편집 폐기와 수락 검사](../../crates/spinon-runtime/src/host/document/query/editability_tests.rs)에서 두 입력을 비교한다.
- [스타일 검사](../../crates/spinon-style/src/stylo_dom/tests/editability.rs)는 입력 종류 전환, 초기 textarea 자식 텍스트, 가장 가까운 유효한 contenteditable 키워드, 이름공간과 비활성 조상도 다룬다. 이 검사는 다른 종류의 편집기 실행, 종류별 값 정규화 전체나 네이티브 HTML 편집 기능을 보증하지 않는다.
- 렌더러가 확정한 속성이 달라지면 문서와 스타일을 다시 계산한다. 안내 문구 표시 여부와 실제 사용 가능 여부는 독립적이다. 두 모바일의 접근성 트리에서 빈 입력의 값 자리에 안내 문구가 표시될 수 있으므로 웹 DOM의 빈 값과 구분해서 대조한다.

## 선택 위치의 관측

2026-12-30 추가 · 0.1.0-draft · [사용 예](../api/html-observations.md#한-줄-선택-읽기) · [판정 기준](../../plan/u06-selection-read.md) · [원본](evidence/u06-selection-read-2026-12-30/README.md)

[편집기 연결부](../../crates/spinon-ffi/src/runtime_gpu/ffi/controls/selection.rs)는 한 줄 입력의 controls에 실린 selectionSequence와 편집기 값, UTF-16 기준점과 커서를 사용한다.

- [모바일 호스트](../../packages/cli/native/app.h)는 글자를 바꾸면 위치와 조합 여부를 [함께 전달한다](#편집-이벤트-전달). 위치를 얻지 못한 경우 입력 직후의 새 위치를 보장하지 않는다. 이전 호출 spinon_runtime_gpu_host_edit_selected와 spinon_runtime_gpu_host_edit_text는 조합 여부를 거짓으로 전달한다.
- 모바일에서 선택이나 포커스가 바뀌면 spinon_runtime_gpu_host_observe_editor_selection을 사용한다. 마지막 인수 flags는 포커스가 있으면 1, 양끝을 문서 순서로만 전송하면 2를 비트 OR로 합친다. 예를 들어 포커스가 있는 iOS 필드는 3이다. 다른 비트가 있거나 문서 순서로 표시한 쌍이 역전된 경우, 위치가 값의 길이를 넘은 경우에는 ERR_ARGUMENT를 반환하고 기존 관찰을 유지한다. 기존 spinon_runtime_gpu_host_observe_selection은 포커스를 갱신하지 않고 위치 쌍만으로 방향을 판정한다. 렌더 큐에서 화면의 제출 여부와 순번, 상자를 대조한 다음 잠금을 놓고 문서 소유 스레드에 보낸다. 장면이 바뀌면 이전 요청은 폐기한다. 입력과 선택은 같은 text 작업 출처에 속한다. 위치만 관측하면 표시 순번, 문서 번호, 앱의 편집 횟수는 변하지 않는다. 포커스 변경은 [스타일 계산](#포커스에-따른-스타일)을 예약하므로 새 화면을 제출할 수 있다.
- [문서 소유 스레드](../../crates/spinon-runtime/src/host/document/selection.rs)는 문서 세대·번호, 연결 상태, 소유자, 입력 종류와 disabled, 값의 UTF-16 원문을 검사한다. 읽기 전용일 때도 선택을 관찰한다. 다른 노드나 이전 값에서 넘어온 범위는 쓰지 않는다. 입력 중인 위치는 해당 이벤트에서만 우선하고, 앱이 그 값을 받아들이면 커서를 유지한다. 앱이 다른 값으로 바꾸면 끝으로 옮긴다. 노드가 회수되면 저장한 범위를 버린다.
- [모바일 DOM](../../native/v8/src/spinon_dom_facade.inc)은 조회 종류 16의 index 0, 1, 2로 시작, 끝, 방향을 요청한다. 방향 값은 -1, 0, 1 순으로 backward, none, forward다. 위치와 방향 쓰기는 [선택 요청](#앱에서-선택-범위-지정)을 사용한다. 요청 때 저장한 방향과 포커스에 따라 앱이 읽는 방향을 구분한다. JS에서 UI 큐가 끝나기를 기다리지 않는다.
- [Android](../../packages/cli/native/SpinonActivity.java)는 선택 양끝이 차례로 움직일 수 있어 같은 UI 차례의 마지막 쌍을 전송한다. [iOS](../../packages/cli/native/ios.mm)는 selectedTextRange의 처음과 끝만 전달한다. 같은 값의 같은 범위에서 오름차순 응답만으로 forward와 none을 구별할 수 없으면 저장한 방향을 유지한다. Android는 실제 기준점 순서가 바뀌면 이를 우선한다. iOS는 같은 범위의 backward도 유지한다. 새 범위로 이동하면 기준점이 커서 뒤에 있는 경우에만 backward이고 그 밖에는 none이다. 조합 중 보류된 요청보다 편집기가 알려 준 범위가 우선하며 종료 뒤 최신 선택을 다시 관찰한다.
- [포커스별 방향](evidence/u06-direction-2026-12-30/README.md)은 편집기의 값과 위치를 검증한 뒤 적용한다. 커서만 있는 backward는 포커스를 가진 입력에서 forward로 노출하고 저장한 방향은 유지한다. 같은 편집기가 돌려준 위치와 방향이 앱에서 읽은 결과와 같으면 선택 이벤트를 다시 예약하지 않는다. 포커스는 값 반영과 선택 요청을 거쳐 유지하며 다른 입력으로 옮기거나 비활성화·분리·회수할 때 지운다. 다른 입력의 뒤늦은 포커스 해제로 새 포커스를 지우지 않는다.
- [현재 값과 초기값](#현재-값과-초기값)을 구분한다. 분리된 일반 DOM 입력의 초기값만 바꾸면 이전 선택을 읽는다. 길이를 넘긴 위치도 새 범위를 요청할 때는 현재 값 안으로 제한한다. 연결된 입력의 보정과 두 선택 이벤트의 상대 순서, 실기기별 동작은 별도 범위다.

## 선택 변경 알림

2026-12-30 추가 · 0.1.0-draft · [구현 전 기준](../../plan/u06-selection-events.md) · [사용 예제](../api/html-observations.md#선택-변경-알림) · [관찰 결과](evidence/u06-selection-events-2026-12-30/README.md)

- [입력 요소](../../native/v8/src/spinon_dom_facade.inc)는 select()를 전체 범위와 방향 none의 요청으로 처리한다. 지원하는 한 줄 입력의 양 끝과 방향을 변경 전과 반영 직후에 읽고 실제로 달라질 때만 알린다. 범위를 문자열 길이로 줄이면 원래 위치와 같아질 수 있다. 적용 번호를 다시 발급하는 동작과 알림 횟수를 분리한다.
- [편집기 응답](../../crates/spinon-runtime/src/host/document/selection.rs)은 대상·문서·값과 위치를 확인한다. 승인된 변경 중 커서 이동에는 selectionchange를, 비어 있지 않은 범위로 바뀌면 select도 예약한다. 같은 범위, 거부한 응답에는 예약하지 않는다. [입력 처리 중 조회](../../crates/spinon-runtime/src/host/document/query.rs)에서 17번 질의의 인덱스 1은 비트 0으로 조합 여부, 비트 1로 직전 확정 위치와의 차이를 전달한다. 입력으로 위치가 바뀌면 동기 input이 끝난 뒤 selectionchange를 전달한다.
- [모바일 전파](../../native/v8/src/spinon_abort_facade.inc)는 입력별로 대기 중인 selectionchange를 한 건으로 합친다. 보내기 전에 대기 표시를 해제하므로 리스너에서 바꾼 범위는 다시 알릴 수 있다. 앱의 각 변경 요청으로 예약한 select는 합치지 않는다. 두 이벤트는 Event이며 isTrusted와 bubbles는 참이고 cancelable과 composed는 거짓이다. 문서에 연결되면 캡처, 대상, 버블 단계를 거친다.
- 앱의 clearTimeout으로는 내부 작업을 취소할 수 없다. 작업 대기열이 가득 차면 오류를 보고한다. 이미 적용한 선택을 되돌리거나 누락된 알림을 재전송하지 않는다. 앱이 직접 만든 이벤트를 보내는 경우에는 신뢰 플래그를 부여하지 않는다.
- 전체 선택 시 포커스 획득과 두 이벤트 사이의 상대 순서는 Chrome과 같다고 보장하지 않는다. 값 속성 변경만으로 생기는 선택, 문서 전체 Selection, 여러 줄 입력과 실기기는 이 범위에 포함하지 않는다.

## 입력 종류와 선택

2027-01-01 추가 · 0.1.0-draft · [사용 예](../api/html-observations.md#종류별-입력-선택) · [사전 판정](../../plan/u06-input-kinds.md) · [실행 자료](evidence/u06-input-kinds-2027-01-01/README.md)

- [코어](../../crates/spinon-core/src/document/input.rs)는 HTML input의 이름공간이 없는 type을 판정한다. supports_input_selection은 text와 search, tel, password, url, 생략과 미등록 키워드에서 참이다. is_text_input은 생략과 text에서만 참이다. [문서 소유자](../../crates/spinon-runtime/src/host/document/selection.rs)가 일반 DOM일 때만 앞의 범위를 허용한다. 렌더러 입력은 읽기와 변경 모두 뒤의 제한을 적용한다. JS의 공개 type 접근자를 가려도 판정은 달라지지 않는다.
- [범위 교체](#한-줄-범위-교체)와 값 대입에서 인수 변환이 끝난 뒤 현재 종류를 읽는다. url은 CR·LF를 제외하고 양 끝의 탭, 폼 피드, 공백을 제거한다. 위치 이동량은 원래 교체 문자열의 UTF-16 길이로 계산하고 최종 문자열 안으로 제한한다. 변경 13과 15는 보정을 마친 값을 받는다. 주소에 양 끝 공백이 남은 명령은 거절한다.
- 선택 가능한 종류끼리 바꾸면 일반 DOM에서 마지막 선택을 유지한다. 주소 보정으로 길이가 줄면 끝으로 옮기고 방향을 none으로 바꾼다. 선택할 수 없는 종류를 거치면 다음 선택은 0부터 시작한다. 문자 종류 전환과 값 대입이 같은 내부 묶음에 섞인 경우와 다른 종류의 값 변환 전반은 이 규칙의 비교 범위 밖이다.
- 직접 쓴 값이 있으면 공백을 제외한 만큼 보유량을 줄인다. [묶음 작성](../../crates/spinon-runtime/src/host/document/batch.rs) 중에 계산하고 실패하면 기존 비용을 유지한다. 초기값을 따를 때는 별도 문자열을 저장하지 않는다. URL 보정 여부를 기록해 종류를 되돌려도 현재 값은 유지하고 초기값을 다시 쓰면 그 원문으로 갱신한다.
- [복제](../../native/v8/src/spinon_dom_clone.inc)는 초기값을 따르는 보정 상태를 복사할 때 같은 묶음 안에서 필요하면 type을 url로 설정하고 복원한다. 이때 추가한 명령과 문자열도 기존 한도에 포함한다. 속성 값이 그대로여도 이 보정 상태가 달라지면 [스타일](../../crates/spinon-runtime/src/session/ua_cascade/invalidation.rs)을 다시 계산한다. url의 안내 문구와 [주소 형식 오류](#주소-형식-오류)는 현재 값으로 판정한다.

## 한 줄 범위 교체

2026-12-31 추가 · 0.1.0-draft · [비교 기준](../../plan/u06-range-text.md) · [사용 예](../api/html-observations.md#선택한-글자-바꾸기) · [검증 기록](evidence/u06-range-text-2026-12-31/README.md)

- [모바일 DOM](../../native/v8/src/spinon_dom_facade.inc)의 일반 HTML input은 [문자 선택을 허용하는 종류](#입력-종류와-선택)에서 setRangeText를 지원한다. 문자열 하나만 넘기면 현재 선택을 교체한다. 시작과 끝을 명시하면 unsigned long으로 변환한 다음 두 위치를 비교한다. 역순이면 IndexSizeError다. 그 다음 기존 값의 UTF-16 길이로 각각 제한한다. 인수 변환 중 일어난 값과 선택 변경은 변환이 끝난 시점에 읽는다.
- 인수가 없거나 둘이면 TypeError다. 네 번째 인수는 select, start, end, preserve만 허용한다. 다른 문자열이면 TypeError다. 입력 종류가 지원 범위를 벗어나면 위치의 대소 관계를 확인하기 전에 InvalidStateError를 낸다. 성공하면 undefined를 반환한다.
- preserve에서는 교체 시작 이하의 위치는 그대로 둔다. 교체 끝보다 뒤에 있는 위치는 길이 차이만큼 옮긴다. 두 경계 사이와 교체 끝에 있던 시작점은 교체 시작으로, 끝점은 새 끝으로 옮긴다. 새 끝과 이동량은 교체 문자열 원래 길이로 계산한다. 결과값에서 CR과 LF를 제거하고 최종 위치를 그 길이 안으로 줄인다. 교체 뒤 방향은 none이다.
- value 프로퍼티에 쓸 때는 CR과 LF를 뺀 뒤 현재 값과 다르면 커서를 새 끝에 둔다. 이미 저장된 값과 같으면 기존 선택을 유지한다. 최초의 빈 문자열 대입과 같은 값의 반복 대입을 구분한다. 선택이 달라졌을 때만 [알림](#선택-변경-알림)을 예약한다. 직접 대입은 selectionchange를, 범위 교체는 select와 selectionchange를 요청한다. 이 경로에서는 사용자 편집 이벤트를 만들지 않는다.
- [V8 변경 경계](../../native/v8/include/spinon_v8.h)의 kind 13은 일반 DOM에서 한 건만 받는다. node_id는 입력 키, parent_id와 before_id는 새 값 안의 UTF-16 시작과 끝, value는 줄바꿈 없는 새 전체 값이다. [문서 콜백](../../crates/spinon-runtime/src/host/document/callback.rs)은 기존 값 쓰기 권한으로 현재 값과 선택을 한 번에 커밋한다. 위치 오류, 소유권 위반, 입력 종류와 용량 검사 실패 시 값과 선택을 모두 보존한다. 렌더러가 소유한 입력에는 [선택만 지정](#앱에서-선택-범위-지정)할 수 있다. 값을 바꾸려면 앱 상태를 갱신한다.

## 앱에서 선택 범위 지정

2026-12-30 추가 · 0.1.0-draft · [사전 비교](../../plan/u06-input-range.md) · [호출 예제](../api/html-observations.md#앱에서-선택-범위-지정) · [두 번들러와 두 편집기](evidence/u06-input-range-2026-12-30/README.md)

- [모바일 문서](../../native/v8/src/spinon_dom_facade.inc)는 input을 만들거나 다시 찾거나 복제할 때 HTMLInputElement를 반환한다. setSelectionRange(start, end, direction)는 수신 객체, 인수 개수, 시작·끝·방향 변환 순으로 처리한다. 위치는 unsigned long으로 변환한다. 변환 중 사용자 코드가 값을 바꿀 수 있으므로 변환 뒤의 값을 쓴다. 반환값은 undefined다.
- [V8 변경 경계](../../native/v8/include/spinon_v8.h)에서 kind 9는 DOM이 한 건으로 보낸 경우만 허용한다. node_id는 외부 노드 키, parent_id와 before_id는 음수가 아닌 UTF-16 시작·끝 위치다. 방향은 name에 forward, backward 또는 none으로 보낸다. JS는 32비트 부호 있는 정수의 상한으로 먼저 줄인다. 문서가 허용하는 입력 길이는 이보다 작다.
- [편집 요청 처리](../../crates/spinon-runtime/src/host/document/callback.rs)는 현재 노드 소유자의 선택 명령 하나만 만든다. 렌더러가 소유한 입력에도 적용할 수 있다. 다른 변경과 섞거나 알 수 없는 키, 잘못된 방향 또는 다른 요소를 지정하면 거부한다. [코어](../../crates/spinon-core/src/document/mutation.rs)는 문자열 길이에 맞춰 범위를 줄이고, 요청 전 문서 번호를 함께 저장한다. 같은 위치를 다시 요청해도 번호가 달라진다. 일반 DOM 속성과 복제 목록에는 선택이 나타나지 않는다.
- [편집기 정보](../../crates/spinon-ffi/src/runtime_gpu/ffi/controls.rs)의 selection에는 revision의 10진 문자열과 start, end, backward를 넣는다. [Android](../../packages/cli/native/SpinonActivity.java)와 [iOS](../../packages/cli/native/ios.mm)는 같은 편집기에 적용한 번호를 기억한다. 사용자가 선택을 옮긴 뒤 다른 문단이 바뀌어도 같은 번호를 다시 적용하지 않는다. 새 편집기에서는 현재 노드의 요청을 읽는다. 다른 노드의 요청을 복사하지 않는다.
- 렌더러 입력의 value나 type 속성이 달라지거나 제거되면 기존 요청을 지운다. 값을 바꾼 뒤 새로 요청하면 값을 반영하고 선택한다. 조합 중에는 적용을 보류하고 [조합 종료](#조합-종료) 시 아직 유효한 마지막 응답을 사용한다. Android는 뒤로 선택한 방향을 보존한다. UIKit의 selectedTextRange에는 문서 순서로 양끝을 넘긴다. UI 스레드에 대한 동기 조회와 모바일의 결합 문자 내부 위치 보정 및 다중 행은 확인 범위 밖이다.

## 선택과 화면 이동

[한 줄 입력 예제](../../packages/cli/examples/form/App.jsx)에서 7356을 쓰고 왼쪽으로 한 칸 옮겨 지우면 736이다. Shift와 왼쪽 키로 가운데 한 글자를 선택한 뒤 8을 입력하면 786이다. 선택만 바꿀 때 문서 값과 그 아래 GPU 출력은 유지된다. 선택 범위와 키보드 초점은 OS가 관리한다. 모바일 JS는 selectionStart와 selectionEnd에서 [최근에 전달받은 선택](#선택-위치의-관측)을 읽는다.

화면 끝의 Done을 누르면 입력이 화면 밖에 있어도 값은 Done으로 바뀐다. 위로 돌아와 편집기와 출력이 이를 반영해야 한다. Clear를 누르면 값은 빈 문자열이고 안내 문구와 Ready가 보인다. 스크롤로 보이지 않는 컨트롤은 모바일 의미 트리에서 제외하고 일부만 보이는 항목은 자른다. 웹은 화면 밖 DOM을 유지한다. Android에서 키보드 위의 드래그는 문서 스크롤로 처리하지 않는다. Enter가 키보드를 닫거나 플랫폼 사이에 초점이 똑같이 옮겨간다고 가정할 수 없다.

[통합 확인 결과](evidence/e03-editing-2026-12-29/README.md)는 Chrome과 가상 기기의 React 개발 앱을 대상으로 한다. [한글 조합](evidence/u06-document-controls-2026-12-28/README.md)과 키보드 범위 선택은 서로 다른 실행이다. 실제 보조 기술의 발화와 물리 키보드 장치 호환성은 별도다.

## 네이티브 경계

[C 선언](../../crates/spinon-ffi/include/spinon_ffi.h)과 [구현](../../crates/spinon-ffi/src/runtime_gpu/ffi/controls.rs)은 c04-runtime-gpu 사용 시 유효하다. 호스트, 표면, 렌더 큐와 오류 버퍼의 수명은 0108과 같다.

1. draw 성공 뒤 같은 큐에서 `spinon_runtime_gpu_host_controls(host)`를 호출한다. 방금 제출한 장면과 일치하는 문서가 없거나 실패하면 null이다. 성공하면 UTF-8 JSON 배열을 복사하고 원본을 `spinon_runtime_gpu_controls_free`로 한 번만 반환한다. 이 배열은 편집 중인 값을 담으므로 로그로 남기지 않는다.
2. 각 항목은 내부 노드 번호 id, kind, label, value, placeholder, disabled와 표면 기준 물리 픽셀 x·y·width·height를 담는다. 읽기 전용 입력에만 불리언 readOnly를 true로 추가한다. 일반 문서 순서로 input, button, a, img, p의 배치 상자를 찾고 [요소별 이름](#빈-이름과-대체-이름)을 선택한다. 변환된 상자와 면적 없는 상자는 제외한다. Android는 프레임의 시스템 여백, iOS는 안전 영역과 배율을 반영한다. 플랫폼 접근성 트리에 일반 뷰 또는 UIAccessibilityElement를 노출한다.
3. `spinon_runtime_gpu_host_edit_text(host, id, text, length, timeout_ms, output, capacity)`는 null이 아닌 UTF-16 버퍼와 유닛 수(0~1,048,576)를 받는다. 0인 제한 시간·용량, 잘못된 포인터·ID, 미제출·만료 장면, 소유권·종류·상태 불일치, JS 예외와 레이아웃 실패는 0 이외의 오류다. 호출 내내 읽기·쓰기 버퍼가 유효해야 한다. 한 장면은 편집과 탭 중 한 번만 소비한다. 성공(0)하면 새 draw와 컨트롤 조회가 필요하다. 실패한 이벤트는 재전송하지 않는다.
4. 표면에서 끌기를 시작하면 scroll_target_at으로 대상을 정하고 이후 scroll_by와 draw로 갱신한다. 드래그와 탭을 구분한다. Android 문서 모드는 회전과 크기 변경 때 같은 세션의 표면을 다시 연결한다. OS가 프로세스를 종료하면 앱을 새로 시작한다.

## 로컬 자료와 검증

문서 앱의 정적 PNG import는 Vite와 Rspack에서 data URL로 JS에 들어간다. 속성·커밋의 UTF-16 크기 제한과 [정적 PNG 디코드 제한](0061-u05-png-image-decode.md)이 그대로 적용된다. [원격 PNG](../api/network.md#원격-png를-읽어-표시하기)는 전송과 검증이 끝나면 같은 형식의 주소를 반환한다. 임의 파일 경로는 허용하지 않는다.

[계획](../../plan/u06-document-controls.md) 및 [동작 기록](evidence/u06-document-controls-2026-12-28/README.md)에 환경과 비교 절차를 남긴다. [관성과 긴 목록](0112-document-list.md)은 별도로 대조했다. 접근성 읽기 순서 전체와 보조 기술의 실제 동작, 실기기 검증은 남아 있다.

## Android 링크

문서 앱의 `a`는 GPU 표면에 보이는 링크와 같은 위치에 접근성용 TextView를 둔다. 이름 전체에 ClickableSpan 하나를 붙이고 같은 내용을 설명 속성에 중복하지 않는다. OS 텍스트 범위를 활성화하면 연결된 뷰의 클릭 경로를 거쳐 앱의 링크 처리기를 실행한다. 일반 터치는 계속 표면에서 좌표를 판정한다. [두 번들러의 동작과 화면](evidence/u08-android-link-2026-12-28/README.md)을 대조했다.

## 빈 이름과 대체 이름

2026-12-29 · 0.1.0-draft · [계산](../../crates/spinon-ffi/src/runtime_gpu/ffi/controls/names.rs) · [비교](evidence/u08-control-names-2026-12-29/README.md)

일반 문서의 button, a, img와 input에서 아래의 ID 참조 이름을 얻지 못하면 aria-label을 사용한다. aria-label이 없거나 비었거나 ASCII 공백 문자만 있으면 다른 이름을 찾는다. 그 밖의 명시적 이름은 원문을 유지한다. 이 규칙은 각 장면을 제출할 때 다시 적용한다.

| 요소 | 대체 이름 | 대체 이름도 비어 있을 때 |
| --- | --- | --- |
| button | 본문 | 버튼을 유지한다 |
| a | 본문 | 이름 없는 링크를 모바일 목록에서 제외한다 |
| img | alt | 그림을 모바일 목록에서 제외한다 |
| input | placeholder | 이름이 빈 편집기를 유지한다 |

예를 들어 `<a href="#help" aria-label="">안내 보기</a>`의 이름은 안내 보기다. 편집기 값은 이름에 들어가지 않는다. 그림의 alt와 입력기의 placeholder는 각자의 역할에서만 사용한다. 문단도 참조 이름이 없으면 기존의 aria-label, alt, placeholder, 본문 순서를 유지한다. 이름이 없어도 앱 오류를 발생시키지 않는다. 본문을 읽을 때 텍스트 노드를 이어 붙인다. 중첩된 이미지나 별도 레이블을 포함한 일반 이름 계산, 공백 정규화 전체, 읽기 프로그램의 발화는 검증하지 않았다.

## 다른 요소를 가리키는 이름

2026-12-30 · 0.1.0-draft · [ID 조회](../../crates/spinon-ffi/src/runtime_gpu/ffi/controls/references.rs) · [세 환경 비교](evidence/u08-labelled-by-2026-12-30/README.md)

문서의 아홉 요소에서 문자열 `aria-labelledby`를 설정하거나 지울 수 있다. 모바일은 button, a, img, input, p와 단순 목록의 ul, li를 만들 때 참조 이름을 먼저 찾는다. div와 span도 설명을 제공할 수 있다. 이 속성만으로 새 접근성 요소가 생기지는 않는다.

예를 들어 `<button id="action" aria-label="확인" aria-labelledby="action left">진행</button>`과 `<span id="left">예약</span>`이 있으면 버튼 이름은 ‘확인 예약’이다. left를 지우면 ‘확인’이 된다.

- 같은 제출에서 연결된 노드만 문서 순서로 조회한다. UTF-16 ID가 같으면 첫 요소를 쓴다. HTML 공백으로 나눈 참조를 순서대로 읽고, 없는 대상과 공백뿐인 결과를 건너뛴다. Chrome 159에서 같은 참조를 두 번 쓰면 이름도 두 번 나타났다.
- 참조 대상에서 다시 aria-labelledby를 따르지 않는다. 공백만 있는 aria-label을 제외한 명시적 이름, 그림의 alt 또는 아홉 요소의 본문을 읽는다. 다른 편집기의 value와 placeholder는 가져오지 않는다. 참조에서 나온 연속 ASCII 공백은 하나로 합치고 양 끝의 한 칸은 유지한다.
- 레이아웃 상자가 없는 설명을 직접 가리키면 숨긴 자손도 읽는다. 상자가 있는 설명에서는 상자가 없는 자손 요소를 생략한다. CSS 가시성 전반과 일반 중첩 컨트롤의 이름 계산은 범위 밖이다.
- 참조를 펼칠 때 방문할 노드와 읽는 UTF-16 단위를 합쳐 이름당 1,048,576, 제출당 16,777,216까지 쓴다. 한도를 넘긴 이름은 일부만 내보내지 않고 기존 대체 이름을 사용한다. 이 수치는 문서 브리지가 다루는 값 크기에 맞춘 내부 처리 한도다.

## 단순 목록

직접 자식이 li이고 각 행에 텍스트 또는 텍스트 문단 하나만 있는 ul은 목록과 행을 함께 노출한다. FFI의 목록에는 kind 값 ul과 items 배열이 있다. 행마다 id, label과 기존 표면의 물리 픽셀 좌표 x, y, width, height를 전달한다. 빈 목록은 읽기 대상을 만들지 않는다. 다른 요소가 섞여 있거나 행의 위치를 계산할 수 없으면 기존 문서 순회로 버튼과 입력기 등을 찾는다.

Android는 한 열의 ListView로 전체 행 수와 0부터 시작하는 행 번호를 알린다. iOS는 UIKit의 목록 컨테이너 안에 정적 텍스트 항목을 배치한다. 두 구현은 표면과 목록 영역에 맞춰 행을 자른다. [저장·재정렬·복원](evidence/u08-lists-2026-12-28/README.md)에서 iOS 전체 조회의 그룹과 좌표별 텍스트를 구분했다. 이동 중 보조 기술의 초점 유지와 실제 발화는 남아 있다.

## iOS의 접근성 활성화

2026-12-28 · 0.1.0-draft · [UIKit 경계](../../packages/cli/native/ios.mm) · [같은 위치의 새 버튼과 링크](evidence/s11-accessibility-lifetime-2026-12-28/README.md)

- 활성 앱의 창에 연결된 현재 버튼이나 링크에 accessibilityActivate를 요청하면 준비 여부와 입력 epoch, 컨트롤 결과 순번을 확인한다. 활성화할 수 있으면 잘린 영역의 중심을 사용하고 true를 반환한다. 이 반환은 요청 접수를 뜻하며 JS 실행이나 화면 표시 완료를 보장하지 않는다. 비활성 요소, 사라진 요소, 이전 결과의 객체는 false다.
- 입력 없이 타이머로 컨트롤 목록이 바뀌어도 이전 접근성 객체는 폐기된다. 현재 요소를 다시 조회해야 한다. 렌더 큐에서 순번이 이미 달라졌다면 JS 클릭, 링크 열기나 플랫폼 동작을 시작하지 않고 현재 컨트롤을 다시 전달한다. 일반 터치는 기존 입력 epoch를 사용한다.
- [예제](../../packages/cli/scripts/activation/App.jsx)는 직전 요소와 같은 크기의 새 요소를 만든다. 이 검사는 iOS 앱 안의 UIKit 경계에 한정한다. Android의 View 동작이나 브라우저의 DOM 이벤트, 실제 화면 읽기 프로그램의 포커스 이동은 별도다.

[일반 터치와 접근성 동작의 경로를 나눈 뒤 재검사](evidence/s11-late-action-2026-12-29/README.md)에서는 시험 대리자도 접근성 객체처럼 touch에 NO를 전달한다. 오래된 요청의 좌표가 현재 버튼 안에 있어도 일반 터치의 동일 버튼 예외를 적용하지 않는다.

## Android의 구조와 이름 갱신

Android에서 한 장면을 적용하는 동안 일반 접근성 뷰의 바뀐 contentDescription을 문서 순서대로 모은다. 화면에 포함할 뷰를 추가하고 사라진 뷰를 제거한 뒤 같은 UI 스레드 작업 안에서 이름을 적용한다. 같은 이름은 다시 설정하지 않는다. 링크의 클릭 범위나 로컬 페이지 내부의 의미 정보는 각각 기존 경로에서 적용한다.

[일곱 단계의 비교](evidence/s08-android-accessibility-transitions-2026-12-29/README.md)에서는 버튼의 추가·교체와 단계 문구가 함께 바뀌어도 첫 조회의 이름과 버튼 수가 일치했다. 앱 코드가 OS의 접근성 캐시를 지우거나 다음 프레임까지 이름을 지연하지 않는다. 별도 검사 앱에서 캐시를 비운 다음 얻은 결과와 최초 조회를 구분한다.

## 조합 종료

OS 편집기에 조합 범위가 있는 동안에는 현재 원문과 선택을 유지하고 앱이 돌려준 마지막 값, 입력 모드, Enter 키 요청을 함께 보관한다. 범위만 사라져도 적용할 기회가 있어야 한다. Android는 조합 표시가 사라지는 것을 SpanWatcher로 감지한다. iOS는 unmarkText와 편집·선택·종료 알림을 사용한다. 같은 조합 문자열을 확정한 UIKit 알림은 앱에 편집으로 한 번 더 보내지 않는다.

같은 입력 차례에 새 글자가 추가되거나 조합이 다시 시작될 수 있으므로 적용은 UI 큐에서 뒤로 미룬다. 같은 노드에 같은 편집기가 남아 있고 응답과 편집 원문이 유효하며 조합을 끝냈을 때만 적용한다. 값이 같아도 키보드 요청은 따로 갱신한다. 앱 응답이 늦으면 조합이 끝난 뒤 평소 컨트롤 갱신이 그 값을 적용한다. 종료 자체로 별도 JS 이벤트나 새 제출을 만들지 않는다.

[편집기 비교](evidence/u06-composition-end-2026-12-29/README.md)는 ㅎ과 한을 H와 K로 치환하는 한 줄 입력을 대상으로 한다. Android의 전용 연결과 iOS의 포커스된 편집기에서 종료·취소·이어 쓰기·필드 교체를 확인했다. 실제 키보드마다 조합을 확정하는 순서, 길이가 달라지는 임의 변환과 실기기 동작까지 보장하지 않는다.
