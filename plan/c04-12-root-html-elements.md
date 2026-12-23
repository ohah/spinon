# C04.12 · 기본 HTML 요소의 기본 스타일

기본 HTML 화면은 `section`, `header`, `figure`, `pre`를 알지 못한다. 이런 요소가 하나라도 보이면 화면 전체가 오류가 된다. 문단 안에서는 `span`, `strong`, `b`, `em`, `i`만 쓸 수 있고 세 단계로 겹치면 오류가 된다. `hidden`과 `dir` 속성은 무시한다. 그래서 숨긴 알림이 화면에 나오고, 오른쪽에서 시작해야 할 글이 왼쪽에서 시작한다.

## 구현 전 비교 모델

- Chrome 159에서 [HTML](../tests/fixtures/css/c04/root-html-elements.html)과 [변경 코드](../tests/fixtures/css/c04/root-html-elements-update.js)를 사용한다. 화면은 360 × 780 CSS px, 글꼴은 고정한 Ahem과 Noto Sans KR이다.
- 제목과 날짜, 알림, 인용문, 그림 설명, 용어 설명, 코드, 연락처로 된 문서를 만든다. 알림의 `hidden`을 없애고 연락처에 `hidden`을 넣는다. 알림 아래의 요소는 알림의 높이만큼 내려가고 연락처는 사라져야 한다.
- 블록 요소 24종을 서로 하나씩 넣은 조합 576개와 인라인 요소 19종을 서로 하나씩 넣은 조합 361개를 비교한다. 요소마다 `hidden`, `dir`, Flex 상자로 바꾼 경우와 기본값을 지운 경우를 더한다. 글꼴이 `monospace`로 바뀌는 자리와 글자 크기의 조합, 40단계까지 겹친 `span`, 무작위 문서 600개도 넣는다. 크기와 부모 배치는 돌려 가며 섞는다.
- Chrome은 브라우저의 언어에 따라 6px나 10px보다 작은 글자를 키운다. 10px 이하인 글자가 있는 조건을 빼면 2,102개가 남는다.
- 조건마다 상자와 줄의 기준선, 텍스트 노드가 줄마다 차지하는 왼쪽 끝과 너비가 Chrome과 0.1 CSS px 이내로 맞아야 한다. 요소마다 글꼴의 모양과 굵기, 크기도 비교한다. 오류로 끝나는 조건도 실패로 센다.
- 모바일 화면은 플랫폼 글꼴을 쓰므로 글자의 좌표를 Chrome과 비교하지 않는다. 글자가 들어갈 줄에 글자가 있는지 확인하고, 글자가 없는 곳의 색은 Chrome과 비교한다.

## 구현 전 관찰

[두 상태의 좌표](../tests/fixtures/css/references/root-html-elements.json)와 [조건별 결과](../tests/fixtures/css/references/root-html-elements-cases.json)를 고정했다. 구현 전 제품 코드로 같은 조건을 배치하면 2,102개 가운데 234개만 일치한다.

| 결과 | 조건 수 |
| --- | ---: |
| 알지 못하는 요소가 있어 화면 전체가 오류 | 1,719 |
| 좌표나 크기가 다름 | 134 |
| 인라인 요소를 세 단계 이상 겹쳐 오류 | 8 |
| 굵은 글자를 겹쳐 오류 | 7 |

마지막 줄은 `<b><strong>`처럼 글꼴은 같고 요소만 다른 글자다. 텍스트 엔진이 이런 글자를 한 묶음으로 조판하는데, 배치 코드는 한 묶음에 요소가 하나뿐이라고 가정했다.

## 기본 스타일의 규칙

- Chromium의 [`html.css`](https://chromium.googlesource.com/chromium/src/+/main/third_party/blink/renderer/core/html/resources/html.css)에서 지원하는 요소의 규칙만 [별도 파일](../crates/spinon-style/resources/ua/root-html-v0.css)로 옮긴다. 작성자의 규칙이 언제나 이긴다.
- 글꼴이 `monospace` 하나뿐이면 글자 크기의 기본값은 16px가 아니라 13px다. `font-family:monospace, serif`처럼 다른 글꼴을 함께 쓰면 16px다.
- 인라인 요소의 위아래 여백은 줄의 위치에 영향을 주지 않는다. 오류로 보지 않고 무시한다.
- 인라인 요소는 512단계까지 겹칠 수 있다. Chrome의 HTML 파서가 만드는 문서의 최대 깊이와 같다.
- 기본 모양을 아직 그리지 못하는 요소와 속성은 화면에 보일 때 오류로 보고한다. 비슷한 모양으로 조용히 그리지 않는다.

## 제외한 범위

- 목록의 표시, 링크의 색과 밑줄, `u`·`s`의 줄([C16.4](c16-4-root-html-text-decoration.md)에서 다룬다), `mark`의 배경([C15.4](c15-4-root-html-inline-boxes.md)에서 다룬다), `sub`·`sup`의 위치, `br`([C15.5](c15-5-root-html-line-break.md)에서 다룬다), `hr`([C22.1](c22-1-root-html-border-shapes.md)에서 다룬다), 표와 폼 컨트롤
- `dir="auto"`, 인라인 요소의 `dir`, `bdi`, `bdo`, `hidden="until-found"`, `title`이 있는 `abbr`의 밑줄
- `margin`과 `padding`이 있는 인라인 요소가 줄의 처음에 올 때의 자리. [C15.4](c15-4-root-html-inline-boxes.md)에서 다룬다.
