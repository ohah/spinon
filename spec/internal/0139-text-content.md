# 0139 · 자식 텍스트 교체와 입력 한도

2026-12-28 · 0.1.0-draft · J10 일부 · [계획](../../plan/j10-text-content.md) · [실행 기록](evidence/j10-text-content-2026-12-28/README.md)

웹은 브라우저 DOM을 사용한다. 모바일 [V8 문서](../../native/v8/src/spinon_dom_facade.inc)는 [HostDocument의 한 묶음](../../crates/spinon-runtime/src/host/document.rs)에 기존 자식 제거와 새 Text 생성·연결을 함께 요청한다. 아래 예제에서 목록은 새 자식 하나를 가리키고 이전 Text의 parentNode는 null이다.

```js
const box = document.createElement('div')
const children = box.childNodes
box.textContent = '한글'
const previous = box.firstChild
box.textContent = '한글'
console.log(children.length, children[0] === previous, previous.parentNode)
```

- Element의 textContent는 직접 자식을 모두 분리한다. 각 자식 아래의 트리는 유지한다. 빈 문자열이면 아무것도 넣지 않고 다른 값이면 이전과 같은 문자열이어도 새 Text 한 개를 넣는다. 반환할 JS 객체는 최초 조회에서 만든다. Text에 대입하면 해당 노드의 값만 바뀐다. Document에 대입해도 문서는 바뀌지 않는다.
- nodeValue는 Text에서만 값을 바꾼다. nodeValue와 textContent는 null과 undefined를 빈 문자열로 취급한다. Text가 [CharacterData](0151-dom-editing.md)에서 상속한 data는 null만 빈 문자열로 취급한다. createTextNode의 인수에는 일반 문자열 변환을 적용한다. 수신자 검사와 문자열 변환은 무시되는 대입에도 적용한다. Symbol은 TypeError다.
- 문자열 변환 중 앱에서 실행한 변경은 보존하고 그 후의 자식 순서를 읽는다. 자체 변경은 한 번만 커밋한다. 소유자 제한, 보존 문자열 한도와 기존 문서의 오류 규칙은 유지한다. 직접 자식 수에 비례해 제거 작업을 만든다. 대입 자체의 커밋이 거절되면 이전 자식이 분리되지 않는다.
- 모바일 내부 묶음 한도는 256개 작업이다. 비우기는 자식 256개까지, 새 Text 생성·연결을 동반하는 교체는 254개까지 허용한다. 초과하면 QuotaExceededError다. 개별 텍스트 입력은 UTF-16 코드 단위 1,048,576개까지다. 과대 텍스트는 QuotaExceededError, createElement에서 1,024단위 초과 이름은 InvalidCharacterError로 ID 예약 전에 거절한다. 브라우저에는 이 모바일 한도를 요구하지 않는다.
- 이 계약은 앱이 만든 노드의 논리 트리까지만 다룬다. 프레임워크 소유 트리의 임의 변경, 화면 반영 시점과 자동 회수 완료를 보장하지 않는다.
