# 0158 · 사용자 데이터 속성

2026-12-29 · 0.1.0-draft · J11, R01 일부 · [비교 계획](../../plan/j11-data-attributes.md) · [입력과 결과](evidence/j11-data-attributes-2026-12-29/README.md)

## 문서 작성

```jsx
<div data-user-id="7" data-active={active ? '' : undefined} />
```

- 모바일의 [공통 렌더러](../../packages/renderer/src/document.mjs)는 React·Vue·Svelte 문서의 기존 허용 요소에서 data- 뒤에 영문 소문자, 숫자, 밑줄, 하이픈, 마침표, 콜론이 한 글자 이상인 이름을 받는다. 접두어 포함 1,024자까지다. 문자열과 빈 문자열을 구분 없이 전달한다. null과 undefined는 생략하거나 있던 속성을 제거한다. 잘못된 이름과 문자열 이외의 값은 TypeError로 거부한다.
- data-spinon-으로 시작하는 이름은 일반 속성으로 전달하지 않는다. [뒤로 가기](../api/router.md#android-시스템-뒤로-가기), 소스 위치, 뷰포트와 로컬 페이지 등은 각 기능의 기존 조건을 따른다. 이 구분은 문서 어댑터의 입력 검사다. 신뢰하지 않는 코드를 격리하는 수단으로 쓰지 않는다.
- 웹 앱은 브라우저와 각 프레임워크의 웹 렌더러를 쓴다. 이름·문자열 변환과 작성 권한은 모바일과 다를 수 있다.

## 속성 읽기와 변경

```js
const note = document.createElement('p')
const values = note.dataset
values.userId = 7
note.getAttribute('data-user-id') // '7'
note.setAttribute('data-user-id', '8')
values.userId // '8'
delete values.userId
```

[DOMStringMap](../../native/v8/src/spinon_dom_dataset.inc)은 같은 요소에서 같은 객체를 반환한다. 값의 별도 사본을 보관하지 않는다. 이름은 [속성의 등록 순서](0154-dom-copy.md#속성-목록)를 따른다. 사본에는 독립된 객체가 생긴다.

- data-를 떼고 하이픈 바로 뒤 영문 소문자만 대문자로 바꾼다. 그 하이픈도 뺀다. data-first--key는 first-Key가 된다. 반대로 쓰면 대문자마다 하이픈과 소문자로 바꾼다. 키에 하이픈과 소문자가 연속하면 SyntaxError다. 변환한 이름이 [일반 HTML 속성의 쓰기 조건](0154-dom-copy.md#html-속성-이름)을 벗어나면 InvalidCharacterError다. 예를 들어 dataset.한글Key는 data-한글-key를 읽고 쓴다. 키가 빈 문자열이면 data- 자체를 뜻한다. 직접 DOM을 다루는 이 규칙과 프레임워크의 작성 범위는 다르다.
- JS 대입은 숫자·null·undefined도 문자열로 바꾼다. Symbol 값은 TypeError다. 삭제는 해당 속성만 지운다. 작성 권한이 없는 렌더러의 속성에 대한 변경은 [기존 속성 변경](0020-s03-dom-facade.md)과 마찬가지로 거부한다. 별도 DOM 작성자가 프레임워크가 소유한 노드의 값을 직접 바꿀 수 없다.
- constructor와 __proto__도 데이터 키로 쓸 수 있다. 상속 프로퍼티와 구별하려면 Object.hasOwn을 쓴다. 심벌 키는 JS 객체에서만 유지한다. 직접 생성은 TypeError다. 확장 금지와 설정 불가로 고정하는 문자열 속성 정의는 지원하지 않는다. Chrome 159는 명시한 configurable 값이 false여도 문자열을 기록했지만 모바일의 프록시는 기록 전에 거부한다. 전체 Web IDL 속성 정의 규칙을 지원하는 것으로 보지 않는다.
