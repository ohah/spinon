# Taffy 로컬 수정

MIT 라이선스의 공개 Taffy 0.15.0 소스를 vendoring했습니다. 현재 Spinon 후보는 모든 `spinon-layout` profile에서 이 로컬 의존성을 사용합니다. trace 출력만 opt-in이며 Taffy 버전 변경은 기존 layout profile에도 적용되므로 회귀 검증이 필요합니다.

- upstream: <https://github.com/DioxusLabs/taffy/tree/v0.15.0>
- registry checksum: `3c8480887e8803986d96a7173729565520d4bbb721ad6b7ad6941a22897207aa`
- 로컬 수정:
  - Grid의 크기 계산을 Chrome 159에 맞춥니다. [일반 Grid 비교](../../spec/internal/evidence/root-html-grid/README.md)를 참고합니다.
    - 트랙의 기본 크기를 구할 때 항목의 최소 기여 크기를 씁니다. 자동 최소 크기는 항목이 놓인 트랙의 최대가 모두 정해져 있을 때만 그 합으로 제한합니다. 백분율이 든 최소 크기는 기준이 정해지지 않았으면 `auto`로 봅니다.
    - 여러 트랙에 걸친 항목의 남는 크기는 늘어날 수 있는 양이 작은 트랙부터 나눕니다. 비율의 차이가 매우 커도 무한대가 되지 않습니다. 백분율과 `fr` 트랙의 몫은 1/64 CSS px 단위로 버립니다.
    - 최소와 최대가 같은 길이인 행만 열을 정할 때 높이를 아는 것으로 봅니다. 높이에 따라 너비가 달라지는 항목이 있으면 열과 행을 한 번 더 계산합니다. 백분율 행, 합이 1보다 작은 `fr` 행, 부모가 높이를 바꾼 Grid도 정해진 높이로 행을 다시 계산합니다.
    - 자동 반복 횟수는 최소·최대 크기까지 고려합니다. Flex가 항목의 기본 크기를 잴 때도 이 제한을 빼지 않습니다.
    - 내용으로 너비를 정하는 Grid는 최대 내용 너비가 남은 폭에 들어가면 그 너비를, 아니면 최소 내용 너비와 남은 폭 중 큰 값을 먼저 정하고 열을 나눕니다.
    - `LayoutGridContainer`를 구현한 쪽에서 익명 항목과 이미지, 비율이 있는 항목을 구분할 수 있습니다. 항목의 너비 키워드는 놓인 칸에서 다시 계산합니다. 늘어나지 않는 `auto` 너비도 `fit-content`와 같은 순서로 재므로, 행의 높이가 정해진 뒤 안쪽 Grid의 행 수가 바뀌어도 너비는 그대로입니다.
  - 이미지가 아닌 상자의 비율을 `CoreStyle::preferred_ratio`로 받습니다. `compute_with_preferred_ratio`는 상자의 너비와 높이를 비율로 정한 뒤 블록, Flex, Grid의 레이아웃 함수를 부릅니다. 내용 크기만 물어보는 요청에서 비율의 기준을 빼는 `SizingMode::ContentSizeWithoutRatioBasis`를 추가합니다. [상자의 비율 비교](../../spec/internal/evidence/root-html-aspect-ratio/README.md)를 참고합니다.
  - 측정 결과를 저장할 때 크기를 재는 방식과 부모의 크기를 함께 구분합니다. 전에는 방식이 바뀔 때마다 저장한 값을 모두 버려서, 자동 크기 상자를 깊이 겹치면 계산 횟수가 깊이의 지수로 늘어났습니다. 크기와 함께 위아래 여백도 저장하고, 한 상자가 저장하는 측정값을 9개에서 15개로 늘립니다. 기준선만 필요한 단계에는 `RunMode::MeasureBaselines`를 쓰고 결과를 따로 저장합니다.
  - Grid의 배치 준비와 마무리, 비율 계산을 재귀하지 않는 함수로 나눕니다. 개발 빌드에서 자동 크기 Grid를 1,022단계 겹칠 때 쓰는 스택이 8.5 MiB에서 5.5 MiB 이하로 줄었습니다. 배치한 트랙과 항목은 같은 이유로 힙에 둡니다.
  - Flex 컨테이너의 크기와 줄 정렬을 Chrome 159에 맞춥니다. [Flex 컨테이너 비교](../../spec/internal/evidence/flex-container-size/README.md)를 참고합니다.
    - 컨테이너의 최소·최대 너비를 항목마다 기여하는 너비로 구합니다. 줄을 나눈 세로 Flex는 줄마다의 너비를 더하며, 정해진 높이나 자신의 최대 높이 안에서만 줄을 나눕니다. 줄을 나눈 뒤 늘어나지 않는 자동 너비 항목을 줄의 너비에 맞춰 다시 측정합니다.
    - `stretch`와 `space-between`에서 항목이 넘치면 안전 정렬이 아닌 `flex-start`를 씁니다. Flex의 `last baseline`도 넘칠 때 시작하는 쪽으로 바꾸지 않습니다. 줄보다 큰 항목의 자동 여백은 0으로 둡니다.
    - 세로 Flex에서 `baseline`인 항목은 시작 쪽 여백을 기준으로 맞춥니다. 역방향 컨테이너는 `order`를 적용한 순서의 마지막 항목에서 기준선을 얻습니다. 넘친 내용을 숨기는 항목의 기준선은 방향과 관계없이 상자의 가장자리로 옮깁니다.
    - 늘어날 때 `flex-grow`가 0인 항목과 줄어들 때 `flex-shrink`가 0인 항목을 먼저 고정합니다. 비율의 합이 1보다 작으면 처음 남은 공간에 그 합을 곱하고, 항목 사이의 간격을 두 번 빼지 않습니다.
    - 컨테이너의 높이를 내용으로 정하는 동안 항목의 백분율 높이를 자동 높이로 다룹니다. 세로 Flex에서는 이미지의 너비를 남은 폭에 미리 맞추지 않습니다.
    - 항목이 놓인 줄의 번호를 트리에 알리는 `LayoutFlexboxContainer::set_flex_line`을 추가합니다. 기본 구현은 아무 일도 하지 않습니다.
  - 절대 위치 상자의 자동 너비를 최소·최대 너비로 바꾸면, 바뀐 너비로 높이를 다시 잽니다. 전에는 줄이기 전의 너비에서 잰 높이를 그대로 썼습니다. Flex 항목의 상대 위치에서는 내용으로 정한 컨테이너의 높이를 백분율의 기준으로 쓰지 않습니다. [기준 상자에 붙인 상자 비교](../../spec/internal/evidence/root-html-absolute/README.md)를 참고합니다.
  - 절대 위치 상자의 거리를 계산한 뒤 `LayoutContainingBlock::snap_inset`에 한 번 넘깁니다. 기본 구현은 값을 바꾸지 않습니다. 기본 HTML에서는 Chrome처럼 화면 픽셀의 1/64보다 작은 부분을 버리는 데 씁니다.
  - 부모의 너비를 모를 때 여백과 안쪽 여백을 0으로 두지 않고 백분율만 0으로 계산합니다. `calc(5% + 4px)`에서는 4px가 남습니다. 가로 Flex 항목의 기본 크기를 구할 때 안쪽 여백의 백분율에 컨테이너의 너비를 넘깁니다. 비어 있는 첫 자식의 여백이 블록 위로 나갔으면 같은 여백을 높이에 다시 더하지 않습니다. 음수 여백이 커도 내용의 높이는 0보다 작아지지 않습니다. [자동 여백과 백분율 여백 비교](../../spec/internal/evidence/block-auto-margin/README.md)를 참고합니다.
  - 여백이 접히는 빈 블록 뒤에 놓인 절대 위치 상자의 원래 자리에 그 블록의 아래 여백까지 넣습니다. [스크롤 범위 비교](../../plan/c13-7-root-html-page-scroll.md)에서 찾았습니다.
  - 블록이 내용 크기만 물어보는 요청에 답할 때는 자신의 최소·최대 크기를 적용하지 않습니다. 높이가 정해져 있어도 자식의 여백이 블록 밖으로 나갈 수 있으면 끝까지 계산해 부모에게 넘깁니다. 최소·최대 높이가 내용의 높이를 바꾸면 마지막 자식의 여백은 블록의 아래쪽 여백과 겹치지 않으며, 이렇게 정한 높이는 백분율 높이의 기준이 되지 않습니다. 줄이 없는 스크롤 컨테이너는 부모 블록에 기준선을 만들지 않습니다.
  - Flex 항목의 `Layout.order`에 CSS `order`로 정렬한 순서 대신 실제로 배치한 순서를 기록합니다. 역방향 축과 `wrap-reverse`에서 겹친 항목을 그리는 순서로 사용합니다. [그리는 순서 비교](../../spec/internal/evidence/paint-phases/README.md)를 참고합니다.
  - 스크롤 컨테이너인 Flex 항목이 부모의 내재 크기에 기여하는 값을 고칩니다. 가로에서는 `flex-basis` 대신 내용 너비를 사용하고, 늘어나지 않는 항목의 상한과 줄어들지 않는 항목의 하한으로만 `flex-basis`를 적용합니다. 세로에서는 `flex-basis`에 최소·최대 높이를 적용합니다. [낮은 상자와 `overflow:hidden` 비교](../../spec/internal/evidence/overflow-box-size/README.md)를 참고합니다.
  - 너비가 정해지지 않은 블록은 줄바꿈한 결과의 가장 긴 줄 대신 자식의 최소·최대 너비와 남은 폭으로 맞춤 너비를 정합니다. 그 뒤 자식의 백분율을 정해진 너비로 다시 해석합니다. 세로 Flex에서는 `min-content`와 `max-content` 너비를 확정한 다음 높이를 측정합니다. 이미지의 최소 너비를 구할 때는 지정한 너비를 그대로 쓰지 않고 백분율 상한까지 적용한 측정값을 사용합니다. [블록과 이미지 비교](../../spec/internal/evidence/block-intrinsic-size/README.md)를 참고합니다.
  - 가로 Flex에서 자식으로부터 알아낸 높이를 이미지의 백분율 최소·최대 높이에 다시 적용하지 않습니다. 높이가 확정된 경우와 값이 0인 경우는 구분해서 유지합니다. [부모 크기와 이미지 비율 비교](../../spec/internal/evidence/image-percent-limits/README.md)
  - Grid 대체 요소의 백분율 크기를 내재 크기 측정과 최종 배치에서 같은 정밀도로 계산합니다. 백분율 높이에 의존하는 열을 측정할 때는 행을 먼저 확정한 뒤 기존 재계산 경로를 사용합니다. [Grid 이미지 비교](../../spec/internal/evidence/grid-image-percent/README.md)를 참고합니다.
  - Grid 행의 자동 하한을 정할 때 기준선 보정량이 고정 상한에 중복해서 더해지지 않도록 합니다. 높이 기준이 아직 없는 비율 하한은 내용의 최소 높이를 고려하고, 여러 유연한 행을 차지하는 문단의 높이를 한 번만 나눕니다. [행 하한과 상한 비교](../../spec/internal/evidence/flex-grid-minmax-rows/README.md)를 참고합니다.
  - `minmax(%, fr)`에서 기준 너비가 정해지기 전의 내용 최소 너비를 반영합니다. 여러 유연한 열에 걸친 문단의 최대 너비를 두 번 나누지 않으며, `0fr` 트랙의 기본 크기는 유지하면서 해당 트랙만 차지하는 항목의 최대 내용 크기를 비율 계산에서 제외합니다. [열의 최소·최대 크기 비교](../../spec/internal/evidence/flex-grid-minmax-columns/README.md)를 참고합니다.
  - Grid 열과 행에서 `fit-content()`의 길이와 백분율 상한을 해석한 뒤 1/64 CSS px 단위로 내립니다. 기준 크기가 미정일 때의 무한대는 그대로 둡니다. [여러 열의 상한 비교](../../spec/internal/evidence/flex-grid-fit-columns/README.md)를 참고합니다.
  - 행의 최소 높이를 명시하면 `fit-content()`의 성장 한도에 자동 최소 높이를 다시 적용하지 않습니다. 여러 행의 합산 상한으로 제한한 내용은 각 행의 상한 안에서 분배합니다. 자동 최소 크기는 상한을 넘을 수 있습니다. [한 행과 여러 행 비교](../../spec/internal/evidence/flex-grid-fit-rows/README.md)를 참고합니다.
  - Grid의 분산 정렬에서 추가 간격을 매번 더하기 전에 1/64 CSS px 단위로 내립니다. 여러 트랙을 차지하는 셀의 간격 추정에도 같은 단위를 씁니다. [내용 기반 열 비교](../../spec/internal/evidence/flex-grid-intrinsic-columns/README.md)를 참고합니다.
  - 블록의 첫 기준선과 마지막 기준선을 따로 전달합니다. 내용 묶음의 정렬 이동은 양쪽에 반영하고 상대 위치 이동은 제외합니다. [중첩 블록 비교](../../spec/internal/evidence/flex-block-baseline/README.md)를 참고합니다.
  - Flex 행에서 첫 줄·마지막 줄 기준선 그룹마다 위아래 거리를 구해 줄 크기와 위치를 계산합니다. 교차축의 자동 여백을 제외하고 음수 거리와 줄 역방향을 반영합니다. 중첩 Flex 컨테이너에서는 양 끝의 기준선을 부모에게 전달합니다. [계약과 회귀 근거](../../spec/internal/0053-c10-3-4-flex-baseline.md)를 참고합니다.
  - Grid 항목이 여러 행을 차지할 때 첫 기준선은 시작 행에서, 마지막 기준선은 끝 행에서 그룹화합니다. 행의 최소 높이를 계산할 때도 최종 배치와 같은 그룹을 사용합니다. [비율 행 비교](../../spec/internal/evidence/flex-grid-rows/README.md)를 참고합니다.
  - Grid 트랙과 간격의 합, 셀 측정에 쓰는 너비와 최종 트랙 위치를 f64로 누적한 뒤 f32로 변환합니다. 2fr과 1fr 사이에 5px 간격이 있으면 중간 합을 f32로 저장할 때 100px 문단에 99.99999px가 배정되어 줄이 잘릴 수 있습니다.
  - Grid 항목이 자동 최소 크기를 가진 두 개 이상의 양수 fr 열에 걸치면 최대 콘텐츠 너비를 열의 최소 크기에 미리 나누지 않습니다. 뒤의 fr 계산에서 한 번만 분배해 열마다 다른 최소 너비를 중복 반영하지 않습니다. [자동 너비 비교](../../spec/internal/evidence/flex-grid-auto-width/README.md)를 참고합니다.
  - Grid track-sizing 단계 snapshot, track base/growth 상태, item min/max/minimum contribution 관찰값을 제한 trace로 기록합니다. 기존 style의 trace 기본값은 꺼져 있으며 trace buffer 예약 실패나 trace 예산 초과는 부분 진단 결과 대신 오류로 layout을 중단합니다.
  - Spinon compact Grid style의 trace opt-in flag를 `DetailedGridInfo`로 전달해 layout adapter에서 읽을 수 있게 합니다.
  - `content_size`를 쓰지 않는 debug printer도 `writeln!` 실패를 전파하도록 맞춰 인접 구현과 동작을 통일하고 사용하지 않는 `io::Result` 경고를 제거합니다.
  - 현재 Clippy가 요구하는 Grid placement boolean 단순화를 적용합니다.
  - 현재 Clippy가 요구하는 `BlockFormattingContext` 기본 구현을 derive로 바꾸고 선택적 float context도 `Default`로 초기화합니다.
  - Grid 자동 최소 크기에서 replaced item의 authored aspect ratio transferred-size suggestion을 계산합니다. 반대 축의 definite preferred size를 해당 축의 definite min/max로 먼저 clamp하고 비율로 변환한 뒤 대상 축 preferred/max cap과 fixed-track limit을 적용합니다. CSS Grid 최종 정렬에서도 padding/border의 최소 바닥값을 넣기 전에 authored min-size를 비율로 전달해 최종 replaced item 프레임이 자동 최소 기여와 일치하게 합니다. Spinon은 이 조합을 C11.4 직접 HTML image grid item으로 제한합니다.
  - Grid row/column span의 base-size minimum contribution이 현재 fit-content base를 다시 늘려야 할 때, beyond-limit 단계에서 fit-content 상한을 적용하지 않습니다. fit-content 인수는 max-content 성장에 적용되고, 겹치는 span의 intrinsic minimum 기여가 이미 그 상한을 넘은 base size를 더 늘릴 수 있어야 합니다. Maximum contribution의 fit-content 상한은 계속 유지합니다.

Taffy Grid 알고리즘의 내부 작업 buffer 일부는 여전히 infallible `Vec::reserve`와 `Vec::with_capacity`를 사용합니다. 이 할당 실패를 Spinon `LayoutError`로 바꾸지 않으며, 모든 내부 할당에 대한 전역 OOM 복구나 완전한 failure atomicity를 보장하지 않습니다.
