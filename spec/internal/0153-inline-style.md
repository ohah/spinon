# 0153 · 인라인 스타일 선언

2026-12-29 · 0.1.0-draft · C29, X06 일부 · [계획](../../plan/c29-inline-style.md) · [근거](evidence/c29-inline-style-2026-12-29/README.md) · [계산 스타일](0142-layout-read.md) · [작성 권한](0085-react-button-host.md)

## 사용과 범위

```js
const node = document.createElement('div')
const style = node.style
style.setProperty('width', '32px', 'important')
style.height = '18px'
console.log(style.getPropertyPriority('width'), style.height)
node.setAttribute('style', 'color: red')
console.log(style.width, style.color, style === node.style)
```

처음에는 important와 18px를 읽는다. style 속성을 직접 교체하면 같은 객체에서 width는 빈 문자열, color는 red다. 해당 요소를 사용 중인 동안 선언 객체를 공유한다. [기존 조회](0142-layout-read.md)의 getComputedStyle은 매번 새 읽기 전용 객체를 만든다.

- 웹은 브라우저를 사용한다. 모바일은 [요소 선언](../../native/v8/src/spinon_dom_inline_style.inc)과 [속성 메서드](../../native/v8/src/spinon_dom_layout.inc)를 V8의 CSSStyleDeclaration에 연결한다. 확인한 범위는 HTML 요소의 cssText, length, item, 숫자 위치 조회, parentRule의 null, getPropertyValue, getPropertyPriority, setProperty와 removeProperty다. 이 객체를 직접 생성할 수 없다.
- display, position, boxSizing, width, height, fontFamily, fontSize, color와 일부 여백·색·글자 속성은 이름으로도 읽고 쓴다. 하이픈이 있는 CSS 이름과 등록된 JS 이름을 구별해 연결한다. 미등록 이름의 대괄호 대입은 CSS 선언을 만들지 않는다. 선언 파서가 받아들이는 속성이라도 모바일 렌더러가 해당 값을 배치·표시한다고 보장하지 않는다.
- 비어 있는 값 또는 null은 선언을 제거한다. 우선순위는 빈 문자열 또는 ASCII 대소문자를 무시한 important만 받는다. 잘못된 우선순위, 알 수 없는 이름, 허용되지 않는 값은 기존 선언을 유지한다. 전체 cssText와 style 대입은 선언 전체를 다시 읽는다. 일반 선언 뒤에 중요 선언을 놓고, 개별 속성 대입에서는 기존 순서를 유지한다. removeProperty는 일반 속성의 이전 값을 돌려주고 없는 속성과 확인한 축약 속성 margin은 빈 문자열을 돌려준다.
- 직접 setAttribute와 removeAttribute를 실행한 다음 읽기에서는 현재 속성 문자열을 읽는다. 인라인 스타일로 바꾼 선언 순서 표시는 JS 요소 객체의 약한 키에 둔다. 모든 래퍼가 수집된 뒤 새로 만든 객체나 비공개 직접 변경 묶음은 기존 순서 보존 대상에서 제외한다. CSS 변수는 대소문자를 구분한다. 속성 안 URL의 기준 주소, 모든 축약·논리 속성, 브라우저별 직렬화 차이, CSS 스타일시트와 규칙 편집은 별도다.

## 경계와 오류

[문서 조회](../../crates/spinon-runtime/src/host/document/query.rs)의 종류 11은 주어진 요소의 현재 style 속성에서 [Stylo 0.22.0](../../crates/spinon-style/src/inline_style.rs)으로 값을 읽고 변경 후보를 만든다. 기존 조회 ABI의 index 하위 값과 UTF-16 문자열을 사용한다. 0은 이름 조회, 1과 2는 일반·중요 대입으로 이름과 값 두 문자열의 JSON 배열을 받는다. 3은 이름 제거, 4는 전체 대입이다. 비트 마스크 8은 직전 CSSOM 직렬화 순서 보존을 요청한다. 전체 대입은 항상 새로 정렬한다.

반환 JSON은 cssText, names, value, important, write를 담는다. value와 important는 조회 또는 변경 전 값·우선순위다. 조회 중에는 문서가 변하지 않는다. 결과 버퍼가 작으면 원래 용량 협상 절차를 거친다. 단일 값은 단일 선언 파서에 전달한다. 쓰기가 필요하면 DOM 작성자의 기존 setAttribute 작업 한 건을 제출하며 실패 시 이전 선언을 유지한다.

- 렌더러 소유 요소에는 기존 권한 규칙을 적용한다. 실제로 값을 바꾸려 하면 InvalidStateError다. 렌더러가 높이를 바꾸면 살아 있는 style 참조가 그 값을 읽을 수 있다. 미제출 장면의 계산값·상자 조회는 InvalidStateError일 수 있다. 강제 동기 배치를 수행하지 않는다.
- 인라인 조회 입력은 JSON을 포함해 1,048,576 UTF-16 단위까지 받는다. 넘으면 QuotaExceededError다. 결과에 대해서도 기존 속성·묶음·문서 문자열 한도를 적용한다. 잘못된 수신자와 필수 인수 누락은 TypeError다. 계산 스타일 쓰기는 NoModificationAllowedError다. 계산 스타일의 전체 속성 열거는 제공하지 않는다.
- 계산 스타일은 [제출 장면이 제공하는 개별 속성과 축약형](0142-layout-read.md)만 조회한다. 인라인 조회는 바뀔 때마다 다시 파싱하며, DOM 읽기로 화면의 표시 완료를 추론하지 않는다.

## 글꼴 목록

2026-12-30 · 0.1.0-draft · [계산 목록](0142-layout-read.md#글꼴-목록) · [비교 기록](evidence/c29-font-family-2026-12-30/README.md)

```js
const s = document.createElement('div').style
s.fontFamily = '"Arial", Times New Roman, sans-serif'
s.setProperty('font-family', '"A,B", "serif", serif', 'important')
s['font-family'] = 'two, ,three'
console.log(s.getPropertyPriority('font-family'), s.removeProperty('font-family'))
```

웹은 브라우저가 선언을 파싱한다. 모바일은 Stylo가 파싱한 이름 목록에 [같은 표기 규칙](../../crates/spinon-style/src/standard_font.rs)을 적용한다. 첫 대입은 `Arial, "Times New Roman", sans-serif`로 읽힌다. 마지막 대입은 빈 항목이 있어 기존 값과 우선순위를 보존한다. 따라서 출력은 `important`와 `"A,B", "serif", serif`다. 삭제 후에는 빈 문자열이다. cssText도 같은 이름 표기를 사용한다. 사용자 지정 속성이나 아직 해석하지 않은 var()의 내용은 이름 목록으로 고쳐 쓰지 않는다.

## 컨테이너 선언

2026-12-31 · 0.1.0-draft · [그룹 규칙](0161-stylesheet-list.md#컨테이너-조건과-범위의-세부-조회) · [변경 전후](evidence/c29-group-fields-2026-12-31/README.md)

```js
const div = document.createElement("div")
div.style.cssText = "container: card / inline-size; height: 10cqw"
div.style.width = "60px"
console.log(div.style.getPropertyValue("container-name")) // card
console.log(div.style.height) // 10cqw
```

규칙과 인라인 선언은 단일 속성을 바꿀 때에도 현재 본문 전체를 다시 읽는다. 두 경로에서 [같은 문법 설정](../../crates/spinon-style/src/inline_style.rs)을 사용해 container-name과 container-type, 컨테이너 기준 단위를 유지한다. getPropertyValue와 setProperty, removeProperty에서 CSS 이름으로 접근한다. 단일 값으로 여러 선언을 보내면 변경하지 않는다. 파서 설정은 조회가 끝나면 복원한다. [레이아웃의 기준 상자](0157-container-size.md)와 인라인 선언을 수정할 수 있는 요소의 범위는 그대로다.
