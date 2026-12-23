# C07.4 · 기본 HTML 상자의 aspect-ratio

기본 HTML 화면에서 `aspect-ratio`는 이미지와, 글자만 있는 Grid 항목 일부에만 쓸 수 있다. 일반 블록이나 Flex 항목에 `aspect-ratio:16 / 9`를 지정하면 화면 전체가 오류가 된다. [C11.7](c11-7-root-html-grid.md)에서 Grid 전용 경로를 지우면 그 제한된 지원도 사라지므로 두 기능을 이어서 만들고 함께 올린다.

## 구현 전 비교 모델

- Chrome 159에서 [HTML](../tests/fixtures/css/c07/root-html-aspect-ratio.html)과 [변경 코드](../tests/fixtures/css/c07/root-html-aspect-ratio-update.js)를 사용한다. 화면과 글꼴은 C11.7과 같다.
- 너비가 144px인 첫 상자의 비율을 `16 / 9`에서 `4 / 3`으로 바꾼다. 높이가 81px에서 108px로 늘고 아래의 상자가 모두 27px 내려가야 한다.
- 비율 10종, 크기 20종, 부모 배치 10종의 모든 조합 2,000개를 비교한다. 내용 11종은 돌려 가며 섞는다. 비율을 넣은 무작위 문서 600개를 더한다. 절반은 Flex, 절반은 Grid가 중심이다.
- 2,600개 조건에서 상자와 부모, 안쪽의 모든 상자와 줄의 기준선이 Chrome과 0.1 CSS px 이내로 맞아야 한다. 오류로 끝나는 조건도 실패로 센다.
- 모바일 화면은 C11.7과 같은 방법으로 비교한다.

## 구현 전 관찰

[두 상태의 좌표](../tests/fixtures/css/references/root-html-aspect-ratio.json)와 [조건별 결과](../tests/fixtures/css/references/root-html-aspect-ratio-cases.json)를 고정했다. 구현 전 제품 코드로 같은 조건을 배치한 결과는 다음과 같다.

| 조건 | 일치 | 좌표 불일치 | 오류 |
| --- | ---: | ---: | ---: |
| 비율·크기·부모 조합 2,000개 | 117 | 0 | 1,883 |
| 무작위 문서 600개 | 69 | 0 | 531 |

일치한 조건은 비율이 `auto`이거나 0이어서 비율이 없는 것과 같은 경우다.

## 크기를 정하는 규칙

- 너비와 높이 가운데 하나만 정해지면 나머지를 비율로 구한다. 둘 다 정해지지 않으면 블록과 늘어나는 항목은 정해진 너비를 쓰고, 그 밖의 상자는 내용으로 너비를 정한다.
- `aspect-ratio:2`는 `box-sizing`이 가리키는 상자에, `aspect-ratio:auto 2`는 내용 상자에 비율을 적용한다. 이미지에 `auto`가 있으면 원래 비율을 먼저 쓴다.
- 비율로 구한 높이보다 내용이 높으면 내용만큼 늘어난다. `overflow:hidden`이거나 `min-height`를 지정했으면 늘어나지 않는다. 늘어나더라도 자식의 백분율 높이는 비율로 구한 높이를 기준으로 한다.
- 최소·최대 크기는 비율로 반대쪽 축에 옮겨 적용한다. 옮긴 값은 1/64px 단위로 버린다.
- 0이나 무한대로 계산되는 비율은 비율이 없는 것으로 본다.

## 비교에서 제외한 조합

- 비율로 높이를 정한 Grid에서 `align-content:space-evenly`나 `space-around`를 쓰면 Chrome 159는 행 사이의 공간을 두 번 더한다. 명세와 다른 동작이므로 따라 하지 않고 무작위 문서에서 뺐다.
- `width:stretch`, `flex-basis:content`, 최소·최대 크기의 `min-content` 같은 키워드는 비율과 상관없이 받지 않는다.
