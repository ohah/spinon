# C10.3.15 · Flex 안의 Grid 비율 행

[Flex 정렬](c10-3-flex-order-alignment.md)에서 너비와 높이를 지정한 가로 LTR Grid에 px, 백분율과 fr 행을 조합한다. Flex의 직접 자식과 중간 블록을 거친 Grid를 확인한다. 기존 고정 행에서는 높이 생략을 계속 허용한다.

- [CSS Grid의 비율 단위](https://www.w3.org/TR/css-grid-2/#fr-unit)와 [기준선 정렬](https://www.w3.org/TR/css-grid-2/#alignment)에 따라 간격, 트랙 크기, 셀의 자동 최소 크기, 첫 줄과 마지막 줄을 구별한다. fr의 몫보다 큰 글자나 그림이 있는 입력도 비교한다.
- [실행 입력](../tests/fixtures/css/c10/flex-grid-rows.html)을 Chrome 159에서 360 × 780 CSS px, DPR 1로 열고 Ahem과 PNG가 준비되면 Grid 높이를 104 → 124 → 104px로 바꾼다. 요소별 좌표와 크기, 문단 양 끝의 기준선, 뒤따르는 블록을 측정한다. 기준선 표식이 배치를 바꾸거나 처음 값이 복원되지 않으면 사용하지 않는다.
- Rust는 같은 글꼴로 Chrome과 1/64 CSS px 이내에서 비교한다. 두 행에 걸치는 셀, 일부만 채우는 fr, 백분율 합과 간격이 넘치는 경우, 최소 크기 때문에 다음 행이 밀리는 경우를 점검한다. 높이가 없는 비율 행과 Flex 밖 Grid의 기준선 정렬은 계속 거부한다.
- 두 높이에서 Android 에뮬레이터와 iOS 시뮬레이터의 기본 앱 경로로 화면을 확인한다. 시스템 글꼴의 획과 이미지 하단, 색상으로 구별한 셀 위치는 물리 1px, PNG 내부 RGB는 채널별 2 이내로 비교한다. 검증 뒤 두 앱을 기본 HTML로 다시 빌드해 입력과 비교용 글꼴이 제외되는지 확인한다.
