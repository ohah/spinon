# C16.5 · 줄임 속성과 대소문자

스타일시트에 `font: 16px/1.5 sans-serif`를 쓰면 화면 전체가 오류로 끝난다. `style="background:#fff"`도 같다. 줄임 속성이 함께 초기화하는 하위 속성을 지원 목록에서 찾지 못하기 때문이다. `outline: none`이나 `transition: none`처럼 아무것도 바꾸지 않는 선언도 거부한다. `text-transform`은 어떤 값도 받지 않는다.

## 구현 전 비교 모델

- 줄임 속성은 Chrome 159에서 [HTML](../tests/fixtures/css/c16/root-html-font-shorthand.html)과 [변경 코드](../tests/fixtures/css/c16/root-html-font-shorthand-update.js)를 사용한다. 글꼴과 줄 높이, 배경을 줄임 속성으로 정하고 V8 코드로 한꺼번에 바꾼다.
- 결과를 바꾸는 값은 계속 거부한다. 같은 선언을 스타일시트와 `style` 속성에 차례로 넣어 받는지 거부하는지, 거부하면 어떤 요소의 어떤 속성인지 확인한다.
- 대소문자는 Chrome의 `innerText`에서 읽는다. 여러 언어의 낱말과 부호, 숫자를 섞고 요소가 낱말의 가운데를 나누는 [문단 834개](../tests/fixtures/css/references/text-transform.json)의 글이 모두 같아야 한다.
- 모바일 화면은 글자와 곡선을 뺀 모든 픽셀을 같은 배율의 Chrome 화면과 비교하고, 줄마다 글이 시작하고 끝나는 자리를 비교한다.

## 구현 전 관찰

- Chrome은 텍스트 노드마다 가장 안쪽 요소의 `text-transform`을 쓴다. `capitalize`는 UAX #29의 낱말마다 첫 글자를 바꾸는데, 글자 사이의 마침표와 쌍점, 한글과 로마자 사이에서도 낱말을 나눈다. 낱말 앞의 부호는 건너뛰고, 숫자나 기호로 시작하는 낱말은 바꾸지 않는다.
- 앞의 텍스트 노드가 글자로 끝나면 이어지는 첫 낱말은 바꾸지 않는다. 숫자나 부호로 끝나면 새 낱말로 본다.
- `ß`는 대문자에서 `SS`, 낱말의 처음에서 `Ss`가 된다. 그리스 문자 `Σ`는 낱말의 끝에서 `ς`가 된다.
- 목록의 표시와 버튼은 기본 스타일에 `text-transform: none`이 있어서 바깥의 값을 이어받지 않는다.

## 받는 선언을 정하는 방법

- 지원 목록에 없는 속성을 이름만 보고 거부하지 않는다. 스타일을 계산한 뒤 값이 초기값과 다른 요소가 있으면 거부한다. 그래서 `var()`를 넣은 줄임 속성과, 뒤의 선언이 초기값으로 되돌린 속성도 바르게 판단한다. 그리지 않는 `display:none` 요소는 확인하지 않는다.
- 짝이 되는 속성이 초기값이면 효과가 없는 속성은 확인하지 않는다. `outline-width`와 `transition-property`, `background-position`이 그렇다.
- 그리지 못하는 `::before`와 `::after`의 `content`, `::marker`, `::first-letter`는 거부한다. 뒤의 두 가지는 전에 조용히 무시했다.
