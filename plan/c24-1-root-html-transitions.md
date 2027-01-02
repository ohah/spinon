# C24.1 · 기본 HTML의 전환

기본 HTML에서 `transition`을 쓰면 시간이 0이 아닌 값에서 문서 전체를 거부했다. 계산값이 바뀐 요소가 정한 시간 동안 중간값을 거치게 한다. 기준은 Chrome 159와 [CSS Transitions](https://drafts.csswg.org/css-transitions/)다.

- `transition-property`, `transition-duration`, `transition-delay`, `transition-timing-function`, `transition-behavior`와 줄임 속성을 받는다. 계산값을 보간할 수 있고 이 화면에 그리는 속성이면 배치와 그리기를 가리지 않는다.
- 이벤트(`transitionend` 등), `@keyframes`와 `animation`, `@starting-style`, `getAnimations()`는 이 범위에 넣지 않는다.

## 비교 방법

[사례 77가지](../tests/fixtures/css/c24/root-html-transitions.json)를 [Chrome에서 먼저 읽었다](../tests/fixtures/css/references/root-html-transitions.json). 전환을 멈추고 `currentTime`을 직접 지정해, 기기의 속도와 관계없이 같은 시각의 계산값과 상자를 얻는다. 문서를 바꾸는 시각과 읽는 시각은 사례마다 정한다.

- 시간 함수(베지어, `steps()`, `linear()`)와 양수·음수 지연, 시간이 0인 경우, 목록의 반복과 겹친 지정.
- 되돌리기와 다시 되돌리기, 다른 값으로 바꾸기, 같은 값을 유지하는 변경, 끝난 뒤의 변경, 취소.
- 처음 나타난 요소와 `display:none`에서 돌아온 요소. 견줄 값이 없어 전환하지 않아야 한다.
- 0보다 작거나 1보다 큰 값을 내는 시간 함수. 불투명도와 크기, 글자 굵기, Grid의 트랙처럼 범위가 정해진 값은 Chrome처럼 끝에서 멈추고, 문서를 거부하지 않아야 한다.
- 길이와 백분율, `calc()`, `em`, 상속한 색, Flex와 Grid의 배분, 밀려나는 형제, 가상 요소, 등록한 사용자 지정 속성.

상자는 0.02px, 숫자는 0.0002, 색은 채널마다 1까지 차이를 허용한다. 변환 행렬은 0.001, 그림자의 투명도는 256단계의 한 칸, 줄의 높이는 1/64px, 글자의 굵기는 0.15다. 글자의 굵기는 엔진이 1/64, Chrome이 1/4 단위로 반올림한다.

`inherit-nested`는 부모와 자식이 같은 상속 속성을 각각 전환하는 사례다. Chrome은 부모의 중간값이 바뀔 때마다 자식의 전환을 다시 시작해서 중간값이 읽은 시각에 따라 달라진다. 처음과 끝만 비교한다.

## 화면과 입력

- 게시한 화면만 다음 전환의 출발점이 된다. 계산하는 동안 문서가 다시 바뀌어 버린 결과는 쓰지 않는다.
- 장면을 그린 뒤에만 다음 프레임을 요청한다. 계산이 밀려도 요청이 쌓이지 않고, 전환이 끝나면 요청을 멈춘다. 전환만 진행 중이면 JS를 부르지 않는다.
- 같은 문서에서 시각만 다른 장면은 모두 현재 장면이다. 전환 중에 누른 버튼과 JS의 조회를 오래된 장면으로 거부하지 않는다.
- 멈춰 있는 가운데 화면의 색을 웹과 Android, iOS에서 비교하고, 프레임마다 읽은 값이 한 방향으로 이어지는지 확인한다.

[실행 결과](../spec/internal/evidence/c24-transitions-2027-01-02/README.md)
