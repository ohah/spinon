# C10.3.16 · Flex 안의 Grid 자동 높이

[Flex 정렬](c10-3-flex-order-alignment.md)에서 가로 LTR Grid에 픽셀 너비만 주었을 때 두 행에 필요한 높이와 첫 줄·마지막 줄의 기준선을 비교한다. 직접 자식과 중간 블록을 거치는 경우를 포함한다.

- [CSS Grid의 비율 단위](https://www.w3.org/TR/css-grid-2/#fr-unit)와 [남는 공간을 알 수 없는 경우](https://www.w3.org/TR/css-grid-2/#algo-flex-tracks)를 기준으로 글자 줄 수와 이미지 크기가 달라질 때의 fr, auto, min-content, max-content를 비교한다. 백분율은 계산된 컨테이너와 실제 행 크기를 따로 관찰해 넘침을 구분한다.
- [입력](../tests/fixtures/css/c10/flex-grid-intrinsic-rows.html)을 Chrome 159에서 360 × 780 CSS px, DPR 1로 열고 Ahem과 PNG가 준비되면 첫 이미지의 너비를 48 → 60 → 48px로 바꾼다. 요소별 좌표와 크기, 문단 양 끝의 기준선, 뒤따르는 블록을 측정한다. 기준선 표식이 배치를 바꾸거나 처음 값이 복원되지 않으면 사용하지 않는다.
- Rust는 같은 글꼴로 Chrome과 1/64 CSS px 이내에서 비교한다. 여러 행을 차지하는 셀, 글자 줄바꿈, 1보다 작은 fr, 행이 컨테이너를 넘어서는 경우를 확인한다. 높이 제약이나 종횡비로 기준이 달라지는 경우, Flex 밖의 기준선 정렬은 제외한다.
- 두 너비에서 Android 에뮬레이터와 iOS 시뮬레이터의 기본 앱 경로로 화면을 확인한다. 각 시스템 글꼴에서 글자 획과 이미지 하단, 셀 경계는 물리 1px, PNG 내부 RGB는 채널별 2 이내로 비교한다. 검증 뒤 앱을 기본 HTML로 다시 빌드해 입력과 비교용 글꼴이 제외되는지 확인한다.
