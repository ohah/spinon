# C10.3.12 · Flex 안의 Grid 셀 기준선 정렬

- 대상은 [Flex 정렬 계획](c10-3-flex-order-alignment.md) 중 기본 HTML의 가로 LTR Flex 아래 고정 px 열·행 Grid입니다. 행별로 `align-items`와 셀의 `align-self`에서 선택한 첫 기준선과 마지막 기준선을 맞춥니다.
- [CSS Grid의 기준선 규칙](https://www.w3.org/TR/css-grid-2/#grid-baselines)에 따라 첫 점유 행과 마지막 점유 행에서 해당 정렬에 참여한 셀을 우선하고, Chrome에서 같은 행의 반대편 그룹만 있으면 그 줄을, 정렬 그룹이 없으면 기존 셀 순서를 쓰는지 비교합니다.
- 열 너비에 따라 줄 수가 바뀌는 글자, 정렬에서 빠진 셀, 한 셀만 참여하는 경우, 위아래 여백과 여러 행을 Chrome의 Ahem 좌표와 비교합니다. 바깥 Flex의 정렬을 바꿔도 내부 정렬이 유지되는지 확인합니다.
- 기존 Grid의 입력 제한, 숨긴 항목과 자동 배치, 다른 정렬 축에 회귀가 없는지 확인합니다. 모바일에서는 같은 HTML과 각 OS의 시스템 글꼴을 사용해 캡처에서 글자가 차지하는 행을 비교합니다.
- 자동 트랙과 RTL, 일반 Grid 전체의 지원 여부는 별도로 판정합니다.

## 판정 기준

[기본 입력](../tests/fixtures/css/c10/flex-grid-groups.html)은 Chrome 159에서 360 × 650 CSS px, DPR 1로 열고 고정 글꼴 Ahem을 적용합니다. 첫 열 28 → 72 → 28px에서 모든 박스와 글자 기준선이 일치해야 합니다. [보조 입력](../tests/fixtures/css/references/flex-grid-groups.json)의 각 행과 Grid, 두 셀, 바깥 글자는 세로 위치와 높이를 대조합니다.

Android 에뮬레이터와 iOS 시뮬레이터에서는 기본 입력의 여섯 행을 확인합니다. 같은 기준선으로 정렬한 H의 아래쪽은 물리 1px 이내여야 합니다. 선택되지 않은 다른 줄도 함께 확인합니다. 이 화면으로 실기기 성능을 판단하지 않습니다.
