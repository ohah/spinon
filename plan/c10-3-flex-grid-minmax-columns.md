# C10.3.20 · Flex 안의 Grid minmax() 열

[Flex 정렬 계획](c10-3-flex-order-alignment.md)의 가로 LTR Flex 안에서 명시한 열의 최소·최대 크기를 함께 반영한다. 직접 자식과 일반 블록 아래 Grid를 모두 비교한다.

- [Grid 트랙 크기](https://www.w3.org/TR/css-grid-2/#track-sizing)와 [자동 최소 크기](https://www.w3.org/TR/css-grid-2/#min-size-auto)를 기준으로 비교한다. 상한이 하한보다 작으면 하한이 우선한다. px·%·내용 크기·자동 크기의 조합, fr 상한, 0과 자동 하한에서의 넘침, 자동 상한과 명시 정렬을 비교한다. fr 하한은 허용하지 않는다.
- [고정 입력](../tests/fixtures/css/c10/flex-grid-minmax-columns.html)을 Chrome 159에서 360 × 780 CSS px, DPR 1로 열고 Ahem과 PNG를 준비한 뒤 Flex 너비를 176 → 304 → 176px로 바꾼다. 표식이 배치를 바꾸거나 원래 위치로 돌아오지 않으면 비교값을 쓰지 않는다. 각 요소의 좌표·크기, 문단의 첫 줄·마지막 줄 기준선과 후속 막대를 Rust와 대조한다. 허용 오차는 1/64 CSS px다.
- 고정·자동 Grid 너비, 여러 열에 걸친 셀과 빈 열, `fit-content()`와 혼합한 경우, 백분율 기준이 나중에 정해지는 경우를 포함한다. 암시 트랙과 Flex 밖의 기존 제약을 유지하고 유한 범위를 넘는 값은 거부한다.
- Android API 37 에뮬레이터와 iOS 26.2 시뮬레이터에서 기본 앱을 두 너비로 실행한다. 시스템 글꼴로 측정한 줄 수와 그림 하단, 배경 경계·간격은 물리 1px, PNG 내부의 RGB는 채널당 2 이내로 확인한다. 기본 앱 복원과 비교 HTML·Ahem 바이트의 제외 여부도 검사한다.
