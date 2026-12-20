# C10.3.21 · Flex 안의 Grid minmax() 행

[Flex 정렬 계획](c10-3-flex-order-alignment.md)의 가로 LTR Flex에서 직접 자식인 Grid와 중간 블록 안의 Grid에 명시한 행의 최소·최대 크기를 적용한다.

- [Grid 트랙 크기](https://www.w3.org/TR/css-grid-2/#track-sizing), [행 크기 계산](https://www.w3.org/TR/css-grid-2/#algo-track-sizing), [Flex 기준선](https://www.w3.org/TR/css-flexbox-1/#flex-baselines)을 비교 기준으로 삼는다. px·%·내용·자동 하한, fr을 포함한 상한, 뒤바뀐 상하한, 비율이 0인 행과 여러 행을 차지하는 셀을 비교한다. 열에서 관찰한 크기를 행의 정답으로 대체하지 않는다.
- [공통 입력](../tests/fixtures/css/c10/flex-grid-minmax-rows.html)을 Chrome 159에서 360 × 780 CSS px, DPR 1과 Ahem으로 연다. PNG를 불러온 뒤 Flex 너비를 176 → 304 → 176px로 바꾼다. 기준선 표식이 배치를 바꾸거나 처음과 마지막의 위치와 캡처가 다르면 비교값을 쓰지 않는다. Rust의 상자 위치·크기와 첫 줄·마지막 줄 기준선의 허용 오차는 1/64 CSS px다.
- 고정 높이와 자동 높이에서 여유 공간의 분배, 백분율 기준 결정, 줄 수 변화, 이미지와 주변 항목의 위치, 고정 행보다 내용이 큰 경우를 확인한다. 암시 트랙이나 지원 범위 밖의 조합과 유한 범위를 넘는 값이 잘못된 결과를 내지 않는지도 확인한다.
- Android API 37 에뮬레이터와 iOS 26.2 시뮬레이터에서 기본 앱으로 두 너비를 실행한다. 시스템 글꼴의 줄 수를 따로 재고, 행과 셀의 위치·글자와 그림 하단·후속 막대는 물리 1px, 그림 내부의 색은 RGB 채널당 2 이내로 비교한다. 복원한 기본 앱에 비교 HTML과 Ahem 바이트가 남지 않았는지 확인한다.
