# C12.8 · 요소의 앞뒤에 상자 덧붙이기

제목의 머리표, 목록의 점과 선, 꼬리표, 금액의 단위처럼 문서에 없는 장식은 보통 `::before`와 `::after`로 그린다. 지금은 이 선택자에 `content`가 있으면 화면 전체가 오류로 끝난다. Chrome과 같은 상자를 만든다.

## 구현 전 비교 모델

- [카드 462가지](../tests/fixtures/css/references/generated-content.json)의 픽셀과 입력을 받는 요소를 Chrome 159와 비교한다. 덧붙인 상자의 모양과 요소의 종류, 요소의 내용을 섞는다. [배율 2.625](../tests/fixtures/css/references/generated-content-2.625.json)에서는 80가지의 픽셀을 비교한다.
- [HTML](../tests/fixtures/css/c12/root-html-generated-content.html)과 [변경 코드](../tests/fixtures/css/c12/root-html-generated-content-update.js)를 사용한다. 배송 단계 하나를 끝내면 표시가 채워지고 꼬리표가 생기며, 속성을 바꾸면 거기서 읽은 글이 바뀌어야 한다.

## 구현 전 관찰

- 덧붙인 상자는 요소의 첫 자식 앞이나 마지막 자식 뒤에 놓은 `span`과 같다. 글은 이웃한 글과 이어져 줄을 나누고 공백을 합친다. Flex와 Grid에서는 항목이 된다.
- 선택자는 원래 문서에 맞춘다. 덧붙인 상자는 `:first-child`나 이웃 선택자의 결과를 바꾸지 않는다.
- `content`가 `none`이나 `normal`이면 상자를 만들지 않고, 빈 글이면 만든다. 빗금 뒤에 적은 글은 읽어 주기만 하고 그리지 않는다.
- 빈 글이나 공백만 있는 글도 flex와 grid 상자 안에서는 익명 항목이 된다. 크기가 없어도 상자의 기준선을 정하므로 `padding`이나 `align-items`가 있으면 실제 빈 요소와 다른 높이에 놓인다.
- 상자를 누르면 그 상자를 가진 요소가 입력을 받는다.
- 이미지와 줄바꿈에는 상자를 덧붙이지 않는다. 보통 요소에 쓴 `content`의 글은 효과가 없다.
- 글도 꾸밈도 없는 `display:table`은 크기가 없고 자식의 여백을 가둔다. `float`가 없으면 `clear`는 효과가 없다.

## 그리는 방법

- 요소의 스타일을 계산한 바로 뒤에 두 가상 요소의 스타일도 계산해서 요소에 함께 둔다.
- 배치하기 전에 문서의 사본을 만들어 상자와 글을 노드로 넣는다. 배치와 그리기는 이 사본을 읽으므로 새 규칙이 필요하지 않다. JavaScript가 보는 문서에는 넣지 않는다.
- 익명 항목은 상자의 스타일을 이어받기만 한 블록이다. flex와 grid 상자의 글이 비었거나 공백뿐일 때만 넣는다. 보통 글은 전부터 있던 규칙으로 항목이 된다.
- 덧붙인 노드의 번호는 요소의 번호로 만든다. 그래서 입력과 오류를 언제나 원래 요소로 되돌릴 수 있다.

## 포함하지 않는 것

- `counter()`와 `counters()`, `open-quote` 같은 따옴표, `url()` 그림
- `::marker`와 `::first-letter`, `::first-line`
- 줄 안에 놓인 상자의 `position:relative`와 `opacity`. 보통 인라인 요소와 함께 [C12.10](c12-10-root-html-inline-relative.md)에서 다룬다.
- 문단과 다른 `white-space`를 쓴 인라인 상자. [C15.10](c15-10-root-html-inline-white-space.md)에서 보통 인라인 요소와 함께 다룬다.
