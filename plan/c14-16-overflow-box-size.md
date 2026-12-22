# C14.16 · 낮은 상자와 `overflow:hidden`

[내재 크기 계획](c14-intrinsic-sizing.md)에서 상자가 내용보다 작은 경우를 다룬다. [C14.15](c14-15-button-content-alignment.md)를 비교할 때 두 가지 차이를 확인했다.

- 높이를 정하지 않은 글자 상자가 줄보다 낮아지면 화면 전체가 레이아웃 오류가 된다.
- `overflow:hidden`인 Flex 항목이 Chrome만큼 줄어들지 않고, 기준선도 상자 밖에 남는다.

크기만 고치면 줄어든 상자 밖으로 내용이 그대로 보인다. 기본 HTML 화면은 `overflow:hidden`이 요소 자신의 글자만 테두리 바깥에서 자르고 있어, 안쪽 블록과 이미지를 자르는 일까지 함께 다룬다.

## 구현 전 비교 모델

- Chrome 159에서 [HTML](../tests/fixtures/css/c14/overflow-box-size.html)과 [변경 코드](../tests/fixtures/css/c14/overflow-box-size-update.js)를 사용한다. 화면은 360 × 780 CSS px, 배율은 1이다. 영문은 Ahem, 한글은 Noto Sans KR이다.
- 높이가 48px인 세로 Flex에서 첫 카드의 `overflow`를 `visible`에서 `hidden`으로 바꾼다. 카드는 36px에서 24px로 낮아지고 아래 표식이 12px 올라가야 한다. 뒤의 행은 움직이지 않는다.
- `visible`인 상자가 줄보다 낮으면 상자의 크기는 지정한 대로 두고 글자를 아래로 넘치게 그린다. 글자에 맞춰 상자를 늘리거나 오류로 끝내면 실패다.
- `hidden`인 Flex 항목은 최소 내용 크기를 지키지 않고 줄어든다. 바깥 Flex의 크기를 내용으로 정할 때 가로에서는 내용 너비를 쓰되, 늘어나지 않는 항목은 `flex-basis`를 상한으로, 줄어들지 않는 항목은 하한으로 쓴다. 세로에서는 `flex-basis`에 최소·최대 높이를 적용한다. 기준선이 상자 밖에 있으면 상자의 가장자리를 기준선으로 쓴다.
- `hidden`은 글자, 안쪽 블록, 이미지를 테두리 안쪽에서 자른다. 여러 겹이면 범위를 모두 합친다. 상자의 테두리와 배경은 조상만 자를 수 있다. 잘린 곳은 입력도 받지 않는다.
- `html`의 `overflow`와, `html`이 `visible`일 때 `body`의 `overflow`는 화면에 적용된다. 이때 `body`는 내용을 자르지 않고 첫 자식과의 여백 겹침도 유지한다. 둘 다 `hidden`이면 `body`가 직접 자른다.
- 글자·블록·이미지·안쪽 Flex를 섞은 내용 9종과 이미지 자체, 크기 12종, 부모 배치 10종을 `visible`과 `hidden`에서 비교한다. 2,832개 조합의 상자와 부모, 모든 줄의 기준선이 0.1 CSS px 이내로 맞아야 한다.
- [잘림 문서](../tests/fixtures/css/c14/overflow-clip.html)에서는 앱 이름보다 위에 있는 466줄의 모든 픽셀 색과, 글자가 없는 위쪽 234줄의 모든 입력 대상을 Chrome과 비교한다. `html`과 `body`의 값을 바꾼 세 상태를 모두 확인한다.
- Android API 37 ARM64 에뮬레이터와 iOS 26.2 시뮬레이터에서는 상자가 Chrome 좌표에 배율을 곱한 위치와 1물리 픽셀 이내로 맞아야 한다. `visible` 카드의 글자는 아래 테두리 밖까지 보이고, `hidden` 카드의 글자와 안쪽 블록은 테두리 안쪽에서 끊겨야 한다.

## 구현 전 관찰

[브라우저 좌표](../tests/fixtures/css/references/overflow-box-size.json), [조합별 결과](../tests/fixtures/css/references/overflow-box-size-cases.json), [픽셀과 입력 대상](../tests/fixtures/css/references/overflow-clip.json)을 고정했다. 구현 전에는 새 검사 세 개가 모두 레이아웃 오류로 끝났다.

Taffy는 `overflow`가 `visible`이 아닌 Flex 항목의 최소 크기와 기준선을 이미 계산할 수 있다. 기본 HTML 화면이 이 값을 레이아웃에 넘기지 않아 항상 `visible`로 계산했다.

## 비교에서 제외한 조합

- Grid 컨테이너와 항목의 `overflow:hidden`은 지금처럼 거부한다. `clip`, `scroll`, `auto`도 기본 HTML 화면의 범위가 아니다.
- 너비를 내용으로 정하는 안쪽 Flex에서 늘어나거나 `flex-basis`로 높이를 정한 이미지는 너비가 Chrome과 다르다. `visible`에서도 같은 차이라 [C14.18](c14-18-flex-container-size.md)에서 고친다.
- Chrome은 다음 형제 블록의 배경 위에 앞 상자에서 넘친 글자를 그린다. 형제 사이의 그리기 순서는 [C14.17](c14-17-paint-phases.md)에서 맞춘다.
