# 0138 · class 속성과 토큰 목록

2026-12-28 · 0.1.0-draft · J11 일부 · [계획](../../plan/j11-class-list.md) · [실행 기록](evidence/j11-class-list-2026-12-28/README.md)

웹에서는 브라우저의 DOM을 사용한다. 모바일 [문서의 토큰 목록](../../native/v8/src/spinon_dom_tokens.inc)은 같은 Element에 대해 하나의 DOMTokenList를 돌려준다. 다음 예제에서 첫 원문은 중복과 공백을 보존하고, toggle 뒤 원문은 '카드 선택'이다.

```js
const el = document.createElement('div')
const classes = el.classList
el.className = ' 카드  카드 '
console.log(classes.value, classes.length)
console.log(classes.toggle('선택', true), el.getAttribute('class'))
```

[링크의 relList](0109-document-controls.md#링크의-관계와-본문)는 별도의 목록이다. classList와 relList에 값을 대입하면 해당 목록의 value로 전달한다. 앱이 목록에 자체 value 설정 함수를 정의한 경우 그 함수가 변환 전 인수를 받는다. [대조 결과](evidence/r01-link-relations-2026-12-31/README.md)에 두 속성의 전달과 변경 사례가 있다.

- value와 문자열 변환은 class 원문을 반환한다. 속성이 없을 때는 빈 문자열이다. classList 대입은 value 대입처럼 원문을 쓴다. className, setAttribute와 removeAttribute도 같은 호스트 속성에 접근한다. 캐시한 토큰 집합을 따로 유지하지 않는다.
- 공백, 탭, LF, FF, CR로 나눈 뒤 빈 문자열을 버리고 처음 나온 순서로 중복을 뺀다. 대소문자를 구분한다. length, item, 숫자 인덱스, entries, keys, values, forEach, 반복을 지원한다. [자식 목록](0137-dom-collections.md)과 같이 없는 순번은 item으로 읽으면 null, 속성으로 읽으면 undefined다. contains는 빈 값이나 공백 포함 문자열에 false를 반환한다.
- add와 remove는 받은 인수를 모두 문자열로 변환한 후 검증한다. 기존 토큰을 읽어 한 번만 속성을 설정하고 undefined를 반환한다. 표준의 갱신 단계와 달리 Chrome 159처럼 속성이 없을 때 add()는 빈 속성을 만든다. 이때 remove()나 없는 토큰 제거는 속성을 만들지 않는다.
- toggle은 호출 후 존재 여부를 반환한다. 두 번째 인수를 생략하거나 undefined로 주면 반전하고 그 밖에는 불리언 변환한 값에 맞춘다. 이미 강제한 상태면 원문도 유지한다. replace는 기존 토큰이 없으면 false를 돌려주고, 있으면 교체해 true를 돌려준다. 둘이 이미 있으면 둘 중 첫 위치에 새 값 하나만 남긴다. 변경 시 토큰 사이는 공백 한 칸이다.
- 토큰 변경에서 빈 문자열은 SyntaxError, ASCII 공백 포함은 InvalidCharacterError인 DOMException이다. 인수 누락, Symbol 문자열 변환, 부적절한 수신자, 직접 생성, class 목록의 supports는 TypeError다. 변환 도중 사용자 코드가 바꾼 값은 유지한다. 자체 검증 실패나 호스트 거부 시 해당 변경을 부분 적용하지 않는다.
- 순번마다 속성을 다시 읽고 파싱하므로 긴 목록 전체 순회 비용은 토큰 수와 원문 길이의 곱에 비례할 수 있다. 화면 갱신과 스타일 재계산 시점, 실제 기기 성능은 이 조회 계약에 포함하지 않는다.
