# 0161 · 문서의 스타일시트와 최상위 규칙

0.1.0-draft · C29, X16 · 2026-12-31 · [계획](../../plan/c29-stylesheet-list.md) · [앱과 문서 세션](evidence/c29-stylesheet-list-2026-12-30/README.md)

## 연결과 교체

모바일 V8에서 document.styleSheets는 문서마다 하나인 StyleSheetList다. 조회할 때마다 연결된 HTML style 요소 중 [CSS로 처리하는 요소](0033-c04-runtime-author-stylesheets.md)를 문서 순서로 찾는다. 미디어 조건이 거짓이어도 목록에 남는다. HTMLStyleElement의 sheet는 연결되지 않았거나 type이 CSS 이외의 데이터인 경우 null이다. title, type, media는 문자열 속성을 반영한다.

```js
const sheets = document.styleSheets
const element = document.createElement("style")
element.textContent = "p { width: 20px }"
document.head.appendChild(element)
const first = element.sheet
const rule = first.cssRules.item(0)
console.log(sheets[sheets.length - 1] === first, rule.selectorText) // true, p
element.textContent = "p { width: 24px }"
console.log(first.ownerNode, rule.cssText) // null, p { width: 20px; }
console.log(element.sheet === first) // false
```

위 예제는 DOM 소유 문서에서 실행한다. 렌더러 소유 앱에서 속성·자식 변경은 기존 권한 검사를 거친다. 클래스 변경이나 화면 재제출은 시트의 연결을 바꾸지 않는다. 같은 본문 또는 type의 재대입, 요소나 조상의 분리와 재연결은 기존 연결을 끝낸다. 이전 시트의 ownerNode는 null이고 읽어 둔 규칙의 parentStyleSheet는 이전 객체다. 실패한 문서 변경은 연결을 끝내지 않는다.

## 읽기 범위

- CSSStyleSheet는 StyleSheet를 상속한다. type은 text/css, href, parentStyleSheet, ownerRule은 null, disabled는 false다. title은 제목이 비면 null이다. cssRules와 rules는 같은 CSSRuleList를 가리킨다.
- 두 목록은 length, 숫자 프로퍼티, item과 반복을 제공한다. item은 부호 없는 32비트 번호로 변환한다. 범위 밖이면 item은 null, 대괄호는 undefined를 돌려준다. item의 인수 누락, Symbol 번호, 잘못된 수신자와 직접 생성은 TypeError다.
- CSSRule의 type, cssText, parentStyleSheet, parentRule과 CSSStyleRule의 selectorText를 읽는다. 최상위 규칙의 parentRule은 null이다. 원본 스타일을 Stylo로 읽고 직렬화한다. 잘못된 규칙은 파서의 복구 동작을 따른다. 외부 import를 가져오지 않는다. 다른 엔진과의 전체 문자열 일치는 범위 밖이다. 직접 만든 시트의 수명은 [생성한 시트와 문서 적용](#생성한-시트와-문서-적용)을 따른다.

## 규칙 편집과 비활성화

0.1.0-draft · [기준](../../plan/c29-rule-edit.md) · [삽입과 삭제](evidence/c29-rule-edit-2026-12-30/README.md)

```js
const element = document.querySelector("style")
const sheet = element.sheet
const list = sheet.cssRules
const source = element.textContent
const index = sheet.insertRule("#box { width: 93px }", list.length)
const rule = list[index]
console.log(element.textContent === source, rule.parentStyleSheet === sheet) // true, true
sheet.disabled = true
console.log(element.disabled, sheet.cssRules === list) // true, true
element.disabled = false
sheet.deleteRule(index)
console.log(rule.parentStyleSheet, rule.cssText) // null, "#box { width: 93px; }"
```

- insertRule의 기본 위치는 맨 앞이다. 번호를 생략하거나 undefined를 주면 0이다. 기존 길이까지 삽입할 수 있고 삽입 위치를 반환한다. deleteRule은 유효한 기존 번호 하나를 받아 undefined를 반환한다. 인수는 문자열과 부호 없는 32비트 번호 순서로 변환한다. 변환 중 다른 코드가 현재 연결을 교체하면 호출을 받은 과거 시트만 편집한다.
- 필수 인수 누락과 잘못된 수신자에는 TypeError, 범위 밖 번호에는 IndexSizeError를 낸다. 구문 검사는 번호 검사 뒤에 한다. 두 규칙이나 잘못된 구문은 SyntaxError, 이름공간보다 앞선 일반 규칙은 HierarchyRequestError다. 일반 규칙이 있는 시트에 이름공간을 추가하거나 기존 이름공간을 제거하면 InvalidStateError다. 외부 import는 지원하지 않는다. 현재 시트의 표기와 새 입력을 감싼 JSON 또는 변경 본문과 연결 번호가 각각 UTF-16 코드 단위 1,048,576개를 넘으면 QuotaExceededError다.
- 규칙의 삽입과 삭제는 같은 CSSRuleList에서 즉시 보인다. item의 번호 변환 도중 목록이 바뀌면 변환 후의 목록에서 조회한다. 나머지 규칙은 번호가 바뀌어도 같은 객체다. 지운 규칙의 parentStyleSheet는 null이고 이미 읽은 표기와 선택자를 보존한다. style 원문, 자식과 속성은 유지된다. 원문 재대입, 요소 재연결, DOM 복제는 편집한 규칙을 이어받지 않는다.
- HTMLStyleElement.disabled와 StyleSheet.disabled는 동일한 연결에서 함께 바뀐다. 시트가 없는 요소에서는 false를 읽고 대입은 무시한다. 비활성 시트는 목록에 남지만 계산 대상에서 빠진다. 분리된 시트의 활성 상태와 규칙은 새 연결에 영향을 주지 않는다.
- 두 모바일 환경에서는 DOM 소유와 렌더러 소유의 연결된 style에 같은 규칙 편집을 허용한다. 렌더러 소유 요소의 본문과 속성에 대한 기존 쓰기 제한은 유지한다. 화면 너비는 후속 제출에서 확인하며 웹은 브라우저의 CSSOM을 따른다. 규칙 전체를 직렬화해 반영하므로 비용은 시트 크기에 따라 달라진다. 파서의 정규화로 원래 공백·주석과 표기가 다를 수 있다. 스타일 계산이 지원하는 CSS 범위는 기존 렌더링 프로필을 따른다.

## 규칙의 선언과 선택자

0.1.0-draft · [사전 판정](../../plan/c29-rule-declaration.md) · [변경 전후 결과](evidence/c29-rule-declaration-2026-12-30/README.md)

```js
const sheet = document.querySelector("style").sheet
const index = sheet.insertRule("#box { width: 91px }", sheet.cssRules.length)
const rule = sheet.cssRules[index]
const declaration = rule.style
declaration.width = "82px"
rule.selectorText = "#box, .other"
declaration.setProperty("width", "67px", "important")
console.log(rule.cssText) // #box, .other { width: 67px !important; }
sheet.deleteRule(index)
declaration.width = "5px"
console.log(rule.parentStyleSheet, declaration.parentRule === rule) // null, true
```

- 최상위 CSSStyleRule의 style은 항상 같은 CSSStyleDeclaration이다. [요소의 선언](0153-inline-style.md)과 같은 파서로 cssText, 번호·순회, 속성별 읽기·쓰기, 우선순위와 제거를 처리한다. rule.style에 문자열을 대입하면 같은 객체의 cssText가 바뀐다. 선언의 parentRule은 소유 규칙이고, 인라인 선언과 계산값의 parentRule은 null이다.
- selectorText를 대입하면 시트에 등록된 이름공간을 적용해 선택자 목록 전체를 파싱한다. 목록에 잘못된 선택자, 선언 블록이나 알 수 없는 접두어가 있으면 이전 값이 유지된다. 변환 중 발생한 예외는 전달한다. 다른 수신자를 사용하거나 필수 인수를 빠뜨리면 TypeError다.
- 번호가 바뀌어도 선언과 규칙은 그대로다. 삭제한 규칙은 선언의 부모로 남고 이후의 작성은 해당 규칙에만 보인다. 원문을 다시 대입해 시트가 교체되면 기존 규칙의 편집은 이전 시트에만 보인다. 입력을 문자열로 바꾸는 중에 연결이 교체되거나 규칙이 삭제되어도 같은 원칙을 따른다.
- [모바일 구현](../../native/v8/src/spinon_dom_rule_style.inc)은 연결된 규칙의 변경을 현재 시트에 한 번 제출한다. 성공 뒤에만 규칙의 문자열과 선언을 갱신한다. style 요소의 원문과 렌더러 소유권은 유지한다. 시트가 비활성 상태여도 선언은 수정할 수 있고 화면의 계산 결과에는 재활성화 뒤 반영된다. 웹은 브라우저의 CSSOM을 사용한다.
- 기존 규칙을 처음 읽을 때 파서가 돌려준 선언 순서를 유지한다. 전체 대입은 인라인 선언과 같이 일반 선언 뒤에 중요 선언을 정렬한다. 중첩 부분은 부모 선언의 교체나 제거 뒤에도 보존한다. 모든 선택자·속성의 렌더링과 브라우저별 직렬화 완전 일치는 판정하지 않았다.

## 중첩 규칙과 그룹

0.1.0-draft · [비교 계획](../../plan/c29-nested-rules.md) · [앱과 문서의 변경 전후](evidence/c29-nested-rules-2026-12-30/README.md)

```js
const sheet = document.querySelector("style").sheet
const parent = sheet.cssRules[sheet.insertRule("#box {}", sheet.cssRules.length)]
const group = parent.cssRules[parent.insertRule("@media all {}")]
const child = group.cssRules[group.insertRule("&.next { width: 57px }")]
child.style.width = "62px"
console.log(child.parentRule === group, parent.cssText.includes("62px")) // true, true
parent.deleteRule(0)
console.log(child.parentRule === group, child.parentStyleSheet) // true, null
group.deleteRule(0)
console.log(child.parentRule) // null
```

- CSSStyleRule과 CSSGroupingRule의 cssRules는 같은 CSSRuleList를 유지한다. 앞쪽에 규칙을 삽입해 번호가 바뀌어도 기존 객체와 선언 참조는 유지된다. CSSStyleRule과 CSSGroupingRule의 메서드는 각자의 수신자를 검사한다. 매체·지원 여부·컨테이너 그룹은 CSSConditionRule이며 conditionText를 읽을 수 있다. 레이어 블록은 name을 읽을 수 있다. 시작 스타일과 범위 규칙도 자식 목록을 갖는다.
- insertRule은 문자열과 부호 없는 번호를 차례로 변환하고 그 뒤의 목록에서 위치를 검사한다. 생략한 번호는 0이고 끝 위치에도 삽입할 수 있다. deleteRule은 기존 번호만 받는다. 시트의 삽입·삭제와 같이 범위 초과는 IndexSizeError, 잘못된 문법은 SyntaxError, 금지된 규칙 배치는 HierarchyRequestError다. 오류가 발생하면 변환 중 사용자 코드가 이미 확정한 변경은 남는다.
- 스타일 규칙이나 그 안의 조건 그룹에서 새 선택자는 부모를 기준으로 해석한다. 예를 들어 b, > i의 표기는 & b, & > i다. 부모 기호가 이미 있는 선택자에는 다시 붙이지 않는다. 문자열의 &는 부모를 가리키지 않는다. 시트에 선언한 이름공간을 적용한다.
- 중첩 규칙 뒤에 이어지는 선언과 스타일 규칙 안에 insertRule로 넣은 선언은 CSSNestedDeclarations의 style로 편집한다. 부모의 style과 구별하며 선언을 비워도 목록의 객체는 남는다. cssText에는 빈 선언의 본문을 출력하지 않는다.
- [모바일 규칙 트리](../../native/v8/src/spinon_dom_nested_rules.inc)는 최상위 규칙에서 시트를 찾는다. 부모를 지우면 그 아래 트리는 내부 연결을 유지하며 parentStyleSheet는 모두 null이다. 자식 하나를 지우면 그 규칙의 parentRule도 null이다. 시트 자체가 교체되면 이전 규칙은 기존 시트에 남는다. 분리된 트리의 수정은 새 연결에 영향을 주지 않는다.
- 변경할 때마다 후보로 전체 시트를 직렬화하고 기존 문서 변경을 한 번 확정한 뒤 목록 또는 속성을 갱신한다. style 원문과 요소 소유권은 유지한다. [파서 설정](../../crates/spinon-style/src/stylo_dom/cascade/device.rs)은 시트를 읽거나 편집하는 동안 컨테이너, 범위, 시작 스타일과 필터가 있는 자식 순번 구문을 보존하고 종료할 때 복원한다. 화면은 기존 렌더링 프로필을 따른다. 두 단계까지의 너비 변화는 매체 조건 all에서 비교했다. 범위와 시작 스타일의 렌더링, 키프레임 전용 API, 모든 그룹의 표기와 성능은 이번 판정에 포함하지 않는다.

## 컨테이너 조건과 범위의 세부 조회

2026-12-31 · 0.1.0-draft · C29 · [변경 전 비교](../../plan/c29-group-fields.md) · [실행 기록](evidence/c29-group-fields-2026-12-31/README.md)

```js
const sheet = new CSSStyleSheet()
sheet.replaceSync('@container panel (min-width: 200px) {p{}} @scope to (.stop) {p{}}')
const [group, scope] = sheet.cssRules
console.log(group.containerName, group.containerQuery) // panel, (min-width: 200px)
group.conditions[0].name = "other"
console.log(group.containerName, group.conditions[0].name) // panel, other
console.log(scope.start, scope.end) // null, .stop
```

- [CSSContainerRule](../../native/v8/src/spinon_dom_nested_rules.inc)의 containerName과 containerQuery는 단일 조건의 이름과 질의를 CSS 문자열로 반환한다. 생략한 값은 빈 문자열이다. 조건이 여러 개면 두 값은 모두 빈 문자열이다. conditions는 입력 순서의 고정 배열이다. 항목의 name은 이스케이프를 해제한 이름이고 query는 질의 문자열이다. 예를 들어 이름이 `c\)ard`이면 containerName은 역슬래시를 보존하고 항목의 name은 `c)ard`다.
- 같은 규칙에서 conditions를 다시 읽으면 같은 배열과 항목을 얻는다. 배열에 추가하거나 항목을 교체할 수 없다. 각 항목의 name과 query는 수정할 수 있지만 규칙의 조건, 직렬화와 화면 계산에는 반영되지 않는다. 규칙을 제거해도 참조 중인 배열과 변경한 항목은 남는다.
- CSSScopeRule의 start와 end는 각각 시작과 끝의 선택자 목록을 둘러싼 괄호 없이 반환한다. 생략한 쪽은 null이다. [규칙 파서](../../crates/spinon-style/src/stylesheet_registry/cssom/tree.rs)가 구분한 경계를 보존하므로 문자열 속 괄호와 함수 안 쉼표는 경계를 나누지 않는다.
- 위 속성과 CSSConditionRule의 conditionText는 읽기 전용이다. 잘못된 종류의 객체로 접근자를 호출하거나 엄격 모드에서 값을 대입하면 TypeError가 발생한다. Reflect.set은 false를 반환한다. CSSMediaRule의 조건은 media를 통해 변경할 수 있다.
- [규칙과 인라인 선언](0153-inline-style.md#컨테이너-선언)을 수정할 때 컨테이너 이름과 종류, 크기 단위를 유지한다. 계산 결과는 [기준 상자의 내용 크기](0157-container-size.md)를 따른다. 스타일 질의의 표기와 실제 적용은 별개다. 범위 규칙의 화면 적용, 모든 컨테이너 문법과 실기기 성능은 이번 비교에서 판정하지 않는다.

## 생성한 시트와 문서 적용

0.1.0-draft · [비교 계획](../../plan/c29-constructed-sheets.md) · [Chrome과 두 모바일에서의 실행](evidence/c29-constructed-sheets-2026-12-31/README.md)

```js
const sheet = new CSSStyleSheet({media: "screen"})
const rules = sheet.cssRules
sheet.replaceSync("#box { width: 88px }")
const first = rules[0]
const sheets = document.adoptedStyleSheets
sheets.push(sheet)
await sheet.replace("#box { width: 77px }")
console.log(rules === sheet.cssRules, first.parentStyleSheet) // true, null
console.log(rules[0].style.width) // 77px
sheets.pop()
```

- 생성 시트의 ownerNode, ownerRule, parentStyleSheet, title, href는 null이다. 초기 규칙 목록은 비어 있다. disabled의 기본값은 false이며 생성 옵션과 대입 값을 참·거짓으로 변환한다. 옵션 객체의 alternate, disabled, media 순서로 읽는다. 제목에 따른 대체 시트 선택은 지원하지 않는다.
- replaceSync는 즉시 교체하고 undefined를 돌려준다. replace는 같은 시트로 이행하는 Promise를 돌려준다. 이 구현에서는 반환 시 새 규칙을 읽을 수 있다. 인수 부족, Symbol과 잘못된 수신자는 TypeError다. 사용자 변환 중의 예외는 유지한다. 요소에서 생긴 시트는 분리 후에도 교체할 수 없고 NotAllowedError가 발생한다. replace의 오류는 Promise의 거부로 전달한다.
- 교체는 파서의 복구 규칙을 따르며 @import를 가져오지 않는다. 생성 시트에서 @import를 insertRule로 넣으면 SyntaxError다. 잘못된 삽입 번호에는 먼저 IndexSizeError를 낸다. 교체 후에도 기존 CSSRuleList를 유지한다. 같은 문자열을 다시 넣어도 예전 규칙의 parentStyleSheet는 null이 되고 그 자식의 parentRule은 유지된다. 예전 규칙은 독립적으로 편집할 수 있다.
- [문서의 시트 배열](../../native/v8/src/spinon_dom_constructed.inc)은 같은 객체를 유지한다. 대입할 때 반복 가능한 객체의 원소들을 먼저 CSSStyleSheet로 변환한다. 변환에 실패하면 TypeError가 발생하고 기존 목록이 유지된다. 요소가 소유한 시트가 섞여 있으면 그 앞까지 적용한 후 NotAllowedError가 발생한다. 변환 중 이미 확정된 사용자 변경은 유지한다.
- 번호 대입, push, pop, splice, reverse, 길이 줄이기와 중복을 지원한다. 중간 번호의 직접 삭제, 번호 건너뛰기와 길이 늘리기는 거절한다. 원소별로 동작하는 배열 메서드는 앞선 원소 변경이 이미 반영됐을 수 있다. 배열과 연결한 시트는 document.styleSheets나 DOM 자식 수를 바꾸지 않는다.
- 요소 시트 뒤에 활성 상태인 생성 시트를 배열 순서대로 적용한다. 같은 시트의 규칙, 선언, disabled나 매체 조건이 바뀌면 중복된 모든 위치에 반영한다. 일반 노드 변경 없이 시트만 바뀌어도 [전체 스타일을 다시 계산](../../crates/spinon-runtime/src/session/ua_cascade/invalidation.rs)한다. CSSOM은 즉시 바뀌고 계산 너비는 [장면 제출 후](0142-layout-read.md)에 읽는다.
- 생성한 시트와 CSSMediaRule의 media는 같은 [MediaList](../../native/v8/src/spinon_dom_media.inc)를 재조회한다. mediaText, 문자열 변환, length, item, 번호와 반복, appendMedium, deleteMedium을 지원한다. 옵션으로 받은 목록은 내용만 복사한다. mediaText에 null을 대입하면 비운다. 여러 조건을 한 번에 추가하거나 삭제하지 않으며 중복 추가는 무시한다. 삭제는 일치하는 모든 조건을 지우며 없는 단일 조건은 NotFoundError다. CSSMediaRule의 조건 변경은 conditionText에도 반영된다.
- Chrome 159, Android 17 AVD와 iOS 26.2 Simulator에서 비교했다. 웹은 해당 브라우저 동작을 따른다. 모바일은 생성 시트의 print와 screen 전환을 화면에서 검증했다. HTML style의 조건은 [요소 시트의 매체 목록](#요소-시트의-매체-목록)을 따른다. 조건부 시트 안의 모든 규칙 조합, 다른 문서와의 공유, Shadow DOM, 네트워크 로딩과 실기기 비용은 이번 판정에서 제외했다.

## 요소 시트의 매체 목록

2026-12-31 · 0.1.0-draft · C29 · [비교 계획](../../plan/c29-element-media.md) · [앱과 문서 검사](evidence/c29-element-media-2026-12-31/README.md)

```js
const el = document.createElement("style")
el.media = "PRINT"
el.textContent = "#box { width: 76px }"
document.head.appendChild(el)
const list = el.sheet.media
list.appendMedium("screen")
console.log(list.mediaText, el.media) // "print, screen", "PRINT"
el.media = "PRINT"
console.log(el.sheet.media === list, list.mediaText) // true, "print"
```

- 이 예제는 DOM이 소유한 문서에서 실행한다. [StyleSheet의 media](../../native/v8/src/spinon_dom_sheets.inc)는 시트마다 같은 MediaList를 반환한다. media에 대입하면 목록의 mediaText가 바뀐다. 잘못된 수신자는 TypeError다. 목록의 조회와 편집 방법은 생성 시트와 같다.
- 시트에서 편집한 조건은 HTML 속성과 본문, 규칙 객체, disabled에 영향을 주지 않는다. HTML 속성을 다시 쓰거나 존재하는 속성을 삭제하면 시트도 그 조건을 따른다. 속성값이 전과 같아도 마찬가지다. 없는 속성 삭제나 상태가 그대로인 toggleAttribute 호출은 시트 조건을 유지한다. 문자열 변환 도중 예외가 나면 변환 중에 완료한 쓰기만 남는다.
- 연결이 교체되면 이전 목록은 이전 시트에 남는다. 새 시트와 복제한 요소는 HTML 속성에서 시작한다. media가 거짓인 시트도 document.styleSheets에 남아 있고 규칙을 편집할 수 있다. 렌더러 소유 요소에서도 목록만 편집할 수 있다. 예제처럼 렌더러 소유 head의 자식을 직접 변경하면 기존 쓰기 권한 검사가 적용된다.
- [현재 화면의 매체 조건](0033-c04-runtime-author-stylesheets.md)을 기준으로 시트별로 적용 여부를 결정한다. 빈 조건은 적용한다. 잘못된 단일 조건은 not all로 처리한다. 매체 목록은 즉시 읽을 수 있고 화면의 계산값은 변경 후 장면을 제출한 뒤 읽는다. 모바일에서는 인쇄와 화면, 너비 조건, 잘못된 조건, 비활성화와 복원을 대조했다. 웹은 해당 브라우저의 동작을 따른다. 모든 매체 기능, 인쇄 출력, 외부 시트와 실기기 비용은 확인 범위에서 제외한다.

## 내부 조회

[변경 12](../../crates/spinon-runtime/src/host/document/callback.rs)는 DOM 발신자의 단일 명령이다. node_id는 시트 요소의 키, name은 현재 연결 번호, value는 정규화한 조건이다. parent_id, before_id, 이름공간의 길이는 0이다. 연결 번호와 조건을 합쳐 UTF-16 코드 단위 1,048,576개까지 받는다. 모바일에서는 초과 시 QuotaExceededError가 발생한다. 연결 교체, 잘못된 UTF-16, 다른 발신자나 혼합 명령은 거절한다. 거절된 쓰기는 직전 목록과 규칙, 사용량을 바꾸지 않는다.

[SetStyleSheetMedia](../../crates/spinon-core/src/document/types.rs)의 media가 None이면 HTML 속성을 사용하고, 빈 문자열을 가진 Some은 속성에 관계없이 항상 적용한다. 조건 변경은 [전체 재계산](../../crates/spinon-runtime/src/session/ua_cascade/invalidation.rs)을 요청한다. [문서 사용량](../../crates/spinon-runtime/src/host/document/sheets.rs)은 편집한 규칙과 매체의 길이를 따로 센다.

[문서 조회](../../crates/spinon-runtime/src/host/document/query.rs) 23과 24는 노드·번호가 모두 0이다. 입력은 UTF-16 코드 단위 1,048,576개 이하의 CSS 원문이다. 23은 생성 시트를 조회 19의 필드 2와 같은 규칙 트리로, 24는 매체 목록을 개별 조건 문자열 배열로 반환한다. 출력 재요청은 문서 상태를 바꾸지 않는다.

[변경 11](../../crates/spinon-runtime/src/host/document/callback.rs)은 DOM 발신자의 단일 명령으로만 받는다. 노드와 위치, 이름과 이름공간의 길이는 모두 0이며 value는 적용할 시트 본문의 JSON 배열이다. 빈 본문과 비활성 위치는 보내지 않는다. 빈 조건과 all, screen을 제외한 생성 시트의 조건은 @media로 감싼다. 적용 순서와 중복을 유지하며 다른 시트와 본문을 합치지 않는다. 이 배열의 직렬화와 단일 입력에는 기존 변경 묶음의 1,048,576 단위 한도가 적용된다. [문서 전체 사용량](../../crates/spinon-runtime/src/host/document/sheets.rs)에는 반영하는 각 시트의 UTF-16 길이를 포함한다. 초과하면 QuotaExceededError가 발생하고 거절된 변경의 목록과 규칙은 이전 상태를 유지한다.

[문서 조회](../../crates/spinon-runtime/src/host/document/query.rs)의 종류 19는 [시트 연결](../../crates/spinon-runtime/src/host/document/sheets.rs)을 조회한다. 노드와 필드가 모두 0이면 문서 순서의 외부 키 JSON 배열을 반환한다. 양수 노드의 필드 0은 연결 번호의 십진 문자열, 필드 1은 규칙별 유형·문자열·선택자 또는 null의 세 항목을 담은 JSON 배열이다. 필드 2는 [중첩 목록](../../crates/spinon-style/src/stylesheet_registry/cssom/tree.rs)을 부모부터 순서대로 전달한다. 각 행의 처음 다섯 항목은 깊이, CSSRule 유형 번호, 규칙 종류, 선택자·조건·이름 또는 일반 규칙 표기, 선언 본문이다. 두 종류만 여섯 번째 항목을 추가한다. container는 조건마다 CSS 이름, 원래 식별자, 질의 순서로 세 문자열을 담은 배열의 목록이다. scope는 start와 end 순서로 문자열 또는 null을 담은 두 칸짜리 배열이다. 조회 22와 23의 규칙 행도 같다. 깊이 0은 최상위 규칙이다. 필드 3은 현재 매체 원문으로, 시트에서 편집한 조건이 있으면 그 조건을, 없으면 HTML 속성이나 빈 문자열을 반환한다. 필드 1·2의 정수 결과에서 하위 비트는 비활성, 다음 비트는 규칙 편집 여부를 나타낸다. 문서 버전이 그대로여도 연결이 바뀔 수 있다. 연결이 없으면 exists가 거짓이다. 알 수 없는 키나 필드, 잘못된 UTF-16과 번호 소진은 오류다. 길이 조회 후 다시 읽을 때 같은 연결 번호를 사용한다.

[조회 20](../../crates/spinon-runtime/src/host/document/query/css.rs)은 노드 0, 삽입 위치, 현재 규칙의 문자열과 새 규칙 문자열을 순서대로 담은 JSON 배열을 받는다. Stylo의 단일 규칙 파서로 유형·표기·선택자 배열 또는 오류 이름을 돌려준다. 이 조회는 입력을 확정하지 않는다.

[조회 21](../../crates/spinon-runtime/src/host/document/query/css.rs)은 노드 0과 문자열 둘을 담은 JSON 배열로 변경 후보를 계산한다. 입력의 합계는 JSON 표기를 포함해 UTF-16 코드 단위 1,048,576개까지다. 초과하면 QuotaExceededError다.

- 번호 0~4는 현재 선언 본문과 인수를 받는다. 순서대로 조회, 일반 대입, 중요 대입, 제거, 전체 대입이며 기존 순서를 유지할 때는 비트 8을 더한다. 결과는 인라인 선언과 같은 cssText, names, value, important, write다.
- 번호 5는 시트의 이름공간 규칙과 새 선택자를 받아 직렬화한 선택자나 null을 돌려준다. 6은 이름공간 규칙과 기존 스타일 규칙 전체를 받아 선언 문자열 및 중첩 부분을 돌려준다. 중첩 부분이 있으면 닫는 중괄호를 포함한다. [파서](../../crates/spinon-style/src/stylesheet_registry/cssom.rs)는 한 번에 스타일 규칙 하나를 분리한다.
- 번호 7과 15는 각각 스타일 규칙과 범위 규칙의 문맥에서 번호 5와 같은 선택자 조회를 수행한다.

[조회 22](../../crates/spinon-runtime/src/host/document/query/css.rs)는 노드 0, 삽입 위치, 세 문자열을 담은 JSON 배열을 받는다. 첫 문자열은 현재 시트 또는 자식 삽입에 필요한 이름공간 규칙이다. 두 번째는 새 규칙, 세 번째는 sheet, constructed, group, style, scope 중 하나다. constructed는 생성 시트에만 사용한다. 최상위 번호는 현재 시트에서, 자식 번호는 모바일의 살아 있는 목록에서 확인한다. 결과는 필드 2와 같은 행 배열 또는 오류 이름이다. 조회 21과 같은 입력 상한을 적용한다. 모바일의 삽입은 새 규칙의 자식도 읽을 수 있는 이 경로를 사용한다.

[변경 10](../../crates/spinon-runtime/src/host/document/callback.rs)은 DOM 발신자의 단일 명령만 허용한다. node_id는 대상, name은 연결 번호, parent_id와 before_id는 각각 비활성 여부와 편집 여부의 0 또는 1이다. value는 편집한 CSS다. 편집하지 않은 빈 입력과 모든 규칙을 삭제한 빈 입력을 구별한다. [문서 변경](../../crates/spinon-core/src/document/mutation.rs)은 연결이 유효한 style의 별도 상태를 갱신한다. 변경 실패 시 이전 목록, 사용량과 스냅샷을 유지한다. 원문과 별도로 편집한 CSS도 문서 총량에 포함한다. 연결 교체는 같은 묶음에서 이전 편집을 해제한다. [무효화](../../crates/spinon-runtime/src/session/ua_cascade/invalidation.rs)는 시트가 다른 요소에도 영향을 주므로 전체 스타일을 다시 계산한다.

[모바일 객체](../../native/v8/src/spinon_dom_sheets.inc)는 처음 시트를 읽을 때 규칙도 함께 읽는다. 큰 문서에서 목록을 여러 번 순회하거나 분리된 과거 객체를 보관하면 조회·메모리 비용이 늘 수 있다. 동일 객체 여부와 소유 관계는 제출한 계산값을 기다리지 않고 확인한다. 화면의 계산값은 [제출 시점](0142-layout-read.md)을 따른다.

웹은 브라우저의 CSSOM을 사용한다. Chrome 159에서 type의 공백과 매개변수 처리 차이가 있어 두 입력의 웹 호환 판정을 보류한다. Android AVD 및 iOS Simulator에서 검증했다. 실기기 수명·성능과 첫 공식 릴리스의 공개 범위는 미정이다.
