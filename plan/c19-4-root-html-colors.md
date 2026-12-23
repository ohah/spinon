# C19.4 · 기본 HTML의 색

기본 HTML의 배경은 불투명한 8비트 sRGB만 받는다. `rgba(255,255,255,.7)`처럼 반투명한 카드, `oklch()`로 정한 색, 글자의 색을 따르는 `background-color:currentColor`를 쓰면 화면 전체가 오류가 된다. 글자의 색도 8비트로 나누어떨어지지 않으면 거부한다. `hsl(200 80% 40%)` 같은 흔한 값이 여기에 걸린다.

## 구현 전 비교 모델

- Chrome 159에서 [HTML](../tests/fixtures/css/c19/root-html-colors.html)과 [변경 코드](../tests/fixtures/css/c19/root-html-colors-update.js)를 사용한다. 옅은 페이지 배경 위에 `oklch()` 상자와 비치는 카드, 서로 겹친 반투명한 칸, `currentColor`로 만든 테두리와 배경을 놓는다. 카드를 더 투명하게 바꾸면 뒤의 색이 비치고, 상자는 움직이지 않아야 한다.
- 색 57가지를 흰색, 검은색, 옅은 녹색 바탕에 배경, 글자, 테두리, 밑줄로 칠하고 [픽셀의 색](../tests/fixtures/css/references/painted-colors.json)을 읽는다. 채널마다 차이가 1 이내여야 한다.
- `html`과 `body`에 배경을 준 페이지 15가지에서 `body`의 안쪽과 바깥쪽 픽셀을 읽는다. 어두운 `color-scheme`도 넣는다. 섞는 순서가 정해져 있으므로 채널마다 차이가 0.6 이내여야 한다.
- 모바일 화면은 글자를 뺀 모든 픽셀을 같은 배율의 Chrome 화면과 비교한다. Chrome은 화면의 색 프로필을 sRGB로 고정해서 띄운다.

## 구현 전 관찰

- sRGB로 나타낼 수 없는 색에서 Chrome은 채널을 0과 1 사이로 자른다. `oklch(45% .31 264)`의 색조를 지키려고 채도를 낮추는 [CSS Color 4의 방법](https://www.w3.org/TR/css-color-4/#gamut-mapping)과 다르다. 스타일 엔진이 옮긴 색을 쓰면 배경의 색이 달라진다.
- `rgba()`와 `hsla()`처럼 오래된 형식의 alpha는 8비트로 반올림한다. `oklch()`와 `color()`의 alpha는 그대로 쓴다.
- 반투명한 페이지 배경은 흰색 위에, 어두운 화면에서는 `#121212` 위에 한 번만 칠한다.

## 칠하는 규칙

- 배경, 글자, 테두리, 밑줄은 같은 방법으로 sRGB로 바꾼다. `currentColor`와 `color-mix()`, 상대 색은 요소의 `color`로 계산한다.
- 배경이 페이지로 번지면 그 요소의 상자에는 다시 칠하지 않는다. `html`의 배경이 투명하면 `body`의 배경이 번진다. `html`에 배경이 있으면 `body`는 자신의 상자에 칠한다.
- 반투명한 상자는 GPU의 기본 혼합으로 그린다. 시험용 화면의 정밀 합성은 상자마다 화면 전체를 복사하므로 상자가 많은 문서에 쓰지 않는다.

## 제외한 범위

- `ButtonFace`, `CanvasText` 같은 시스템 색의 값과 어두운 화면의 기본 글자색. 글자색은 [C19.5](c19-5-root-html-color-scheme.md)에서 다룬다.
- sRGB보다 넓은 색을 그대로 보여 주는 화면
- `opacity`, 그러데이션과 배경 그림
