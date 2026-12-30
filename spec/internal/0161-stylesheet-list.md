# 0161 · 문서의 스타일시트와 최상위 규칙

0.1.0-draft · C29, X16 · 2026-12-30 · [계획](../../plan/c29-stylesheet-list.md) · [앱과 문서 세션](evidence/c29-stylesheet-list-2026-12-30/README.md)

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
- CSSRule의 type, cssText, parentStyleSheet, parentRule과 CSSStyleRule의 selectorText를 읽는다. 최상위 규칙의 parentRule은 null이다. 원본 스타일을 Stylo로 읽고 직렬화한다. 잘못된 규칙은 파서의 복구 동작을 따른다. 외부 import를 가져오지 않는다. 다른 엔진과의 전체 문자열 일치, 중첩 규칙 탐색, 선언 편집, insertRule, deleteRule, 직접 만든 시트와 disabled 변경은 범위 밖이다.

## 내부 조회

[문서 조회](../../crates/spinon-runtime/src/host/document/query.rs)의 종류 19는 [시트 연결](../../crates/spinon-runtime/src/host/document/sheets.rs)을 조회한다. 노드와 필드가 모두 0이면 문서 순서의 외부 키 JSON 배열을 반환한다. 양수 노드의 필드 0은 연결 번호의 십진 문자열, 필드 1은 규칙별 유형·문자열·선택자 또는 null의 세 항목을 담은 JSON 배열이다. 문서 버전이 그대로여도 연결이 바뀔 수 있다. 연결이 없으면 exists가 거짓이다. 알 수 없는 키나 필드, 잘못된 UTF-16과 번호 소진은 오류다. 길이 조회 후 다시 읽을 때 같은 연결 번호를 사용한다.

[모바일 객체](../../native/v8/src/spinon_dom_sheets.inc)는 처음 시트를 읽을 때 규칙도 함께 읽는다. 큰 문서에서 목록을 여러 번 순회하거나 분리된 과거 객체를 보관하면 조회·메모리 비용이 늘 수 있다. 동일 객체 여부와 소유 관계는 제출한 계산값을 기다리지 않고 확인한다. 화면의 계산값은 [제출 시점](0142-layout-read.md)을 따른다.

웹은 브라우저의 CSSOM을 사용한다. Chrome 159에서 type의 공백과 매개변수 처리 차이가 있어 두 입력의 웹 호환 판정을 보류한다. Android AVD 및 iOS Simulator에서 검증했다. 실기기 수명·성능과 첫 공식 릴리스의 공개 범위는 미정이다.
