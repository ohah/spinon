# C12.7 · 기준 상자와 화면에 붙인 상자

기본 HTML 화면에서 `position: absolute`나 `fixed`를 쓰면 화면 전체가 오류로 끝난다. 사진 위의 배지, 펼친 메뉴, 화면 아래의 단추를 만들 수 없다.

## 구현 전 비교 모델

- Chrome 159에서 [HTML](../tests/fixtures/css/c12/root-html-absolute.html)과 [변경 코드](../tests/fixtures/css/c12/root-html-absolute-update.js)를 사용한다. 메뉴를 펼쳐도 다른 상자는 움직이지 않고 아래의 글을 덮어야 한다.
- [절대 위치 상자 318가지](../tests/fixtures/css/references/absolute.json)의 픽셀과 입력을 비교한다. 블록과 Flex, Grid 안에서 네 방향의 위치와 크기, `auto` 여백, 최소·최대 크기, 자르는 상자를 섞는다. 이 가운데 90가지는 [배율 2.625](../tests/fixtures/css/references/absolute-2.625.json)에서도 비교한다.
- [위치를 정하지 않은 상자 868가지](../tests/fixtures/css/references/absolute-boxes.json)가 글 사이에서 원래 있던 자리에 놓이는지 비교한다. 줄바꿈과 정렬, 들여쓰기, 인라인 요소의 여백, 오른쪽에서 왼쪽으로 쓰는 글을 넣는다. 화면을 기준으로 놓은 상자 59가지의 자리와 입력, `html`, `body`의 위치 8가지도 비교한다.
- 모바일 화면은 글자를 뺀 모든 픽셀을 두 상태에서 같은 배율의 Chrome 화면과 비교한다.

## 구현 전 관찰

- 절대 위치 상자의 기준은 `position`을 정한 가장 가까운 조상의 안쪽 여백 상자다. 없으면 화면이다. `fixed`의 기준은 언제나 화면이다.
- 위치를 정하지 않으면 원래 있던 자리에 놓인다. 원래 인라인이던 상자는 앞 글자의 바로 뒤에, 블록이던 상자는 그 줄의 아래에 놓인다. 이때의 `display`는 절대 위치 때문에 블록으로 바뀌기 전의 값이다.
- 줄 끝의 공백이나 문단의 마지막 낱말이 줄에 들어가지 않으면 그 뒤의 자리는 다음 줄이다.
- 자르는 범위는 부모가 아니라 기준 상자를 따라 물려받는다. 그래서 기준 상자와 자신 사이의 `overflow: hidden`은 절대 위치 상자를 자르지 않는다.
- Flex와 Grid에 직접 넣은 절대 위치 상자는 `order`를 0으로 보고 쌓는다. 층을 이룬 다른 항목은 놓인 순서가 아니라 `order`를 적용한 문서의 순서로 쌓는다.

## 배치하는 방법

- 기본 HTML에서는 `position`을 Taffy에 그대로 넘긴다. 기준 상자를 찾고 크기와 여백을 정하는 일은 Taffy가 한다. 다른 프로필이 쓰던 두 번의 배치는 하지 않는다.
- 글 사이에 있던 상자는 문단을 나누지 않는다. 문단을 배치한 뒤 글줄에서 자리를 찾아 Taffy에 넘긴다.
- `sticky`와 인라인 요소의 `relative`는 계속 거부한다. 각각 [C12.9](c12-9-root-html-sticky.md)와 [C12.10](c12-10-root-html-inline-relative.md)에서 다룬다.
