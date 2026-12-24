# C07.5 · 글의 방향을 따르는 크기와 여백

`margin-inline: auto`나 `padding-block: 8px`, `inline-size: 50%`를 쓰면 화면 전체가 오류로 끝난다. 이런 논리 속성은 글이 시작하는 쪽과 끝나는 쪽으로 크기와 여백, 테두리를 정한다.

## 구현 전 비교 모델

- Chrome 159에서 [HTML](../tests/fixtures/css/c07/root-html-logical-properties.html)과 [변경 코드](../tests/fixtures/css/c07/root-html-logical-properties-update.js)를 사용한다. 같은 스타일에서 글의 방향만 바꾸면 여백과 테두리가 좌우로 뒤집혀야 한다.
- 논리 속성과 물리 속성을 아무 순서로나 섞은 [상자 180개](../tests/fixtures/css/references/logical-properties-1.json)를 배율 1과 [2.625](../tests/fixtures/css/references/logical-properties-2.625.json)에서 그려 픽셀을 비교한다. 두 방향의 글, `!important`, 계산식과 백분율, `var()`, `auto`, 음수 여백을 넣는다.
- 같은 뜻의 물리 속성으로 쓴 요소와 계산한 스타일이 완전히 같아야 한다.
- 모바일 화면은 글자를 뺀 모든 픽셀을 두 방향에서 같은 배율의 Chrome 화면과 비교한다.

## 구현 전 관찰

- 논리 속성은 요소 자신의 `direction`으로 방향을 정한다. 부모의 방향과 다를 수 있다.
- 논리 속성과 물리 속성은 같은 값을 정하는 다른 이름이다. 나중에 쓴 선언이 이긴다.
- `inset-inline`은 `position`이 `static`이면 아무것도 바꾸지 않는다. `top`과 `left`도 같다.

## 계산하는 방법

- 스타일 엔진이 계산한 값은 이미 물리 속성이다. 테두리 너비와 계산식은 원래의 선언을 다시 읽으므로, 이때 선언을 요소의 방향에 맞는 물리 속성으로 바꾼다.
- 지원하는 속성인지는 물리 속성의 이름으로 확인한다. `position`이 `static`인 요소의 위치 값은 받고 무시한다.
