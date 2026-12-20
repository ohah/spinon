# C10.3.22 · Flex 안의 Grid fit-content() 행

[Flex 정렬 계획](c10-3-flex-order-alignment.md)의 가로 LTR Flex에서 직접 자식인 Grid와 중간 블록 안의 Grid에 명시한 행의 fit-content() 길이·백분율 상한을 적용한다.

- [Grid 트랙 크기](https://www.w3.org/TR/css-grid-2/#track-sizing), [행 크기 계산](https://www.w3.org/TR/css-grid-2/#algo-track-sizing), [Flex 기준선](https://www.w3.org/TR/css-flexbox-1/#flex-baselines)을 비교 기준으로 삼는다. 상한이 0이거나 글과 그림보다 작을 때 자동 최소 크기를 무시하지 않는지, 여유 공간을 상한까지 강제로 채우지 않는지, 여러 행에 걸친 셀의 높이와 기준선 보정량이 중복되지 않는지 확인한다.
- [공통 입력](../tests/fixtures/css/c10/flex-grid-fit-rows.html)을 Chrome 159에서 360 × 780 CSS px, DPR 1과 Ahem으로 연다. PNG를 불러온 뒤 Flex 너비를 176 → 304 → 176px로 바꾼다. 기준선 표식이 배치를 바꾸거나 처음과 마지막의 위치와 캡처가 다르면 비교값을 쓰지 않는다. Rust의 상자 위치·크기와 첫 줄·마지막 줄 기준선의 허용 오차는 1/64 CSS px다.
- 고정·자동 높이, 다른 종류의 트랙과 조합, 첫 줄과 마지막 줄 기준선, 내용 정렬, 양축 상한을 대조한다. 빈 행의 백분율 상한이 유한 범위를 넘거나 암시 행이 필요한 입력 등은 오류 속성과 결과 미생성을 함께 확인한다.
- Android API 37 에뮬레이터와 iOS 26.2 시뮬레이터에서 기본 앱으로 두 너비를 실행한다. 시스템 글꼴의 줄 수를 따로 재고, 행과 셀의 위치·글자와 그림 하단·후속 막대는 물리 1px, 그림 내부의 색은 RGB 채널당 2 이내로 비교한다. 복원한 기본 앱에 비교 HTML과 Ahem 바이트가 남지 않았는지 확인한다.
- 여러 행에 걸친 문단은 [추가 화면](../tests/fixtures/css/c10/flex-grid-fit-rows-span.html)으로 확인한다. 비교 입력 816·828의 자동 최소 높이와 1250·1298의 명시한 0을 대조한다. 문단이 배경 영역을 벗어날 수 있도록 예제 사이 간격을 두고, 첫 줄·마지막 줄의 획과 그림의 위치, 행 높이 합계, 둘째 행 시작점, 기준선 정렬과 뒤의 막대 위치를 물리 1px 허용 오차로 확인한다.
