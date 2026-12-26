# C04.13 · 초기화 CSS와 규칙 묶기

웹 페이지는 대개 초기화 CSS로 시작한다. 그런데 널리 쓰는 아홉 가지를 넣어 보면 일곱 가지가 오류로 끝난다. `button`에 쓴 `cursor:pointer`나 움직임 줄이기 조건, `textarea`에 쓴 `resize`처럼 읽지 못하는 것이 하나씩 들어 있기 때문이다. 이 파일들을 고치지 않고 쓰게 하고, Tailwind처럼 층과 조건으로 묶은 규칙도 받는다.

## 구현 전 비교 모델

- npm에 배포된 [초기화 CSS 아홉 가지](../tests/fixtures/css/resets/README.md)를 넣고 흔한 요소를 무작위로 늘어놓은 문서 [54가지](../tests/fixtures/css/references/reset-pages.json)에서 Chrome 159의 픽셀을 비교한다.
- 층과 중첩 규칙, `@media`, `@supports`, `cursor`, `pointer-events`, `isolation`을 무작위로 섞은 문서 [120가지](../tests/fixtures/css/references/reset-rule-pages.json)에서 픽셀과 입력을 받는 요소, 그 요소의 `cursor`를 비교한다.
- 픽셀은 배율 1과 2.625에서 본다. 글자의 가장자리가 아닌 픽셀은 채널 차이를 20보다 작게 제한한다.
- 스타일 엔진이 읽지 못하는 속성은 Chrome의 화면을 실제로 바꾸는지 [값마다 확인한다](../tests/fixtures/css/references/unread-properties.json).
- 알림 설정 화면을 담은 [HTML](../tests/fixtures/css/c04/root-html-resets.html)을 Android에서 실행해 Chrome과 비교하고, 마우스와 접근성 설정을 바꿔 본다.

## 규칙

- 선언을 조용히 무시하지 않는다. Chrome도 모르거나 지금 그리는 화면을 바꾸지 않는 것만 넘어간다. 화면을 바꾸는데 그리지 못하는 것은 자리와 이름을 밝혀 거부한다.
- 조건이 맞지 않는 규칙 안의 선언은 확인하지 않는다.
- `@supports`에는 스타일 엔진이 읽을 수 있는지가 아니라 이 화면에 그릴 수 있는지로 답한다.
- `@media`에는 Chrome과 같은 답을 한다. 앱에서 답을 정하지 않은 `display-mode`와 `device-posture`, `-webkit-transform-3d`는 거부한다. 움직임 줄이기는 기기의 설정을 따른다.
- `cursor`와 `pointer-events`는 눌린 자리의 가장 안쪽 요소를 기준으로 삼는다. 줄 안의 글을 감싼 요소도 여기에 든다.
- `isolation:isolate`는 새 쌓임 맥락을 만들고, `text-decoration-skip-ink:none`은 글자의 획 위로 밑줄을 잇는다.

## 구현하는 방법

- 스타일 엔진에 넘기기 전에 원문을 한 번 읽어, 엔진이 모르는 조건과 선택자를 뜻이 같고 길이도 같은 것으로 바꾼다. 줄과 열이 그대로여서 오류의 자리를 원문에서 찾을 수 있다.
- 엔진이 읽지 못한 선언은 이름과 값을 표에서 찾는다. 표는 Chrome에서 확인한 결과와 맞는지 검사한다.
- 글자의 입력 영역마다 가장 안쪽 요소를 함께 적는다. 영역은 그린 순서로 놓으므로 겹친 자리에서는 뒤에 있는 것을 고른다.
- 포인터의 모양은 C 함수로 묻는다. Android는 마우스가 움직이거나 화면을 다시 그린 뒤에 물어서 아이콘을 바꾼다.

## 포함하지 않는 것

- `@container`와 `@font-face`, `@import`, `@scope`, `@counter-style`.
- 폼 컨트롤과 표. 초기화 CSS에 있는 규칙은 받지만 요소가 화면에 있으면 지금처럼 거부한다.
- iOS에서 포인터의 모양을 바꾸는 일.
