# C22.7 · 그러데이션 배경

배경에 `linear-gradient()`를 쓴 화면은 지금 모르는 값이라며 오류로 끝난다. 카드와 단추의 배경, 진행 막대, 원 그래프, 형광펜처럼 그은 글에 흔히 쓰므로 Chrome과 같은 색으로 칠한다.

## 구현 전 비교 모델

- 카드와 문서의 픽셀을 Chrome 159와 비교한다. [모양과 색의 자리](../tests/fixtures/css/references/gradient-shapes.json) 240가지, [놓는 자리와 되풀이](../tests/fixtures/css/references/gradient-places.json) 240가지, [줄 안의 요소](../tests/fixtures/css/references/gradient-inlines.json) 120가지, [자주 쓰는 방법과 드문 크기](../tests/fixtures/css/references/gradient-uses.json) 65가지, [페이지의 배경](../tests/fixtures/css/references/gradient-pages.json) 85가지다. 배율 2.625에서는 차례대로 60, 60, 60, 65, 40가지를 비교한다.
- 기준이 커지지 않게 몇 행과 몇 열마다 한 픽셀만 저장한다. 새 무작위 카드를 비교할 때는 모든 픽셀을 본다.
- [HTML](../tests/fixtures/css/c22/root-html-gradients.html)과 [변경 코드](../tests/fixtures/css/c22/root-html-gradients-update.js)를 사용한다. 사용량과 페이지의 색을 바꿔도 상자와 글은 제자리에 있어야 한다.

## 구현 전 관찰

명세와 같은 것은 적지 않는다. 다음은 명세가 정하지 않았거나 Chrome이 다르게 하는 동작이다.

- 색은 불투명도를 곱한 뒤 섞는다. 화면에는 한 단계 안에서 점묘를 섞는다.
- 가운데 색의 자리를 정하면 그 사이를 색 아홉 개로 나눈다.
- 그림을 놓는 자리와 크기는 픽셀에 맞춘 상자에서 재고, 크기는 1/64픽셀 단위로 버린다.
- 소수 크기의 그림을 되풀이하면 정수 개의 칸으로 그려 두고 이웃한 칸을 섞어 늘어놓는다. 칠할 자리와 반 픽셀 안에서 크기가 같으면 자리에 맞춘다. 그림의 모서리에 걸친 칸은 팔각형처럼 깎인다.
- 반지름이 없는 원을 되풀이하면 색을 모두 섞은 한 가지 색이 된다. 이때는 불투명도를 곱하지 않고 섞는다.
- 둥근 상자는 배경색과 층, 테두리를 합친 다음 바깥 곡선에서 한 번만 섞는다. 줄 안에 놓인 요소는 층마다 따로 섞는다.
- `html`이나 `body`에서 번진 그림의 자리는 언제나 `html` 상자에서 잰다. `body`의 여백과 `background-clip`, 두 요소의 `visibility`와 `body`의 `opacity`는 영향을 주지 않는다.
- 여러 줄에 걸친 인라인 요소에서는 줄마다 나뉜 조각을 한 줄로 이어 붙인 상자에 그림을 놓는다. 안쪽 상자로 자르는 층은 `border-radius`의 백분율도 이어 붙인 상자에서 잰다.

## 그리는 방법

- 장면에 층의 목록을 두고 상자가 자기 층의 범위를 가리킨다. 자리와 색은 플랫폼과 관계없는 식으로 정하고, 검사용 그림과 셰이더가 같은 식을 쓴다.
- 셰이더는 픽셀마다 한 상자의 층을 모두 합친 색을 구한다. 층과 색은 텍스처 하나에 차례로 담아 읽는다. 색의 수를 제한하지 않는다.
- sRGB가 아닌 색 공간에서 섞으면, 이웃한 색을 sRGB에서 곧게 이어도 차이가 보이지 않을 때까지 두 색 사이를 나눈다.
- 인라인 요소의 층은 문단의 글자 사이에 끼워 그린다.
- 스크롤하면 다시 계산하지 않고 정수 픽셀만큼 옮긴다.

## 포함하지 않는 것

- `url()` 같은 배경 그림, `background-attachment:fixed`, `background-clip:text`, `background-blend-mode`
- `border-image`와 `mask-image`, `list-style-image`에 쓴 그러데이션
- 접두사가 붙은 옛 문법, `min()`이나 `max()`로 백분율과 길이를 비교하는 자리
