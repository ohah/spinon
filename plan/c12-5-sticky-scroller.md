# C12.5 고정 블록 안에서 따로 스크롤하는 자식

[계약 0082](../spec/internal/0082-c12-5-sticky-positioning.md)의 검증용 고정 블록 아래에 일반 블록이 자체 스크롤 영역을 만드는 경우를 추가한다. 고정 블록 자체가 스크롤 영역인 경우와 안쪽 스크롤 영역에 다시 고정되는 요소는 별도로 검토한다.

## 비교 기준

[문서](../tests/fixtures/css/c12/position-sticky-scroller.html)를 Chrome 159에서 360×260, DPR 1로 연다. [비교 검사](../tools/css-reference/c12-5-sticky-scroller-precomparison.test.mjs)에 적힌 순서대로 `outer.scrollTop`, `inner.scrollTop`, `child.scrollLeft`, `child.scrollTop`을 바꾼다. 매번 두 프레임 뒤에 실제 이동량, 일곱 상자의 `getBoundingClientRect()`, 24곳의 `elementFromPoint()`를 읽는다. 독립 실행에서 [23개 상태의 관측값](../tests/fixtures/css/references/c12-5-sticky-scroller.json)과 마지막 화면이 같았다.

- 바깥 이동량 a, 안쪽 이동량 s에 대해 고정 상자의 상단 p는 `min(max(118 - s, 90), 200 - s) - a`다. 고정 전후와 해제 전후, 반대 방향과 원점 복귀를 포함한다.
- 자식의 테두리 상자는 (34, p)에서 144×50이다. 테두리 2px 안의 영역은 140×46, 콘텐츠의 스크롤 크기는 198×104다. 양 축 최대 이동량은 각각 58이다.
- 가로 x, 세로 y만큼 자식을 스크롤하면 손자의 원점만 (58 − x, p + 20 − y)로 바뀐다. 자식의 테두리와 잘림, 부모, 형제에 이 이동을 더하면 안 된다. 고정 블록의 오른쪽 경계는 164다.
- 마지막 (0, 96, 36, 10)에서 손자의 보이는 범위는 가로 [36, 164), 세로 [100, 138)이다. (35, 124)와 (52, 138)은 테두리, (164, 124)는 바깥 구역, (52, 140)은 형제의 입력이다.

## 구현과 판정

- [x] Chrome에서 측정하고 좌표식과 잘림의 교집합으로 상자 161개, 입력 552곳을 대조했다.
- [x] [Rust 호스트](../crates/spinon-style-to-render/src/stacking/tests/c12_5_sticky_descendants/scroller.rs)에서 일반 자손의 `overflow:auto`와 `overflow:scroll`을 허용한다. 고정 조상과 자손 사이에 추가된 스크롤 소유자가 실제 해당 하위 트리에 속하는지 확인한다. 잘림도 소유자의 바깥 스크롤만 적용한다. 무관한 분기와 누락된 소유자, 잘못된 잘림은 거부한다.
- [x] [Android 에뮬레이터와 iOS 시뮬레이터](../spec/internal/evidence/c12-5-sticky-scroller-2026-12-20/README.md)에서 V8을 통해 같은 상태를 실행했다. 상자별 각 좌표와 크기는 0.5 CSS px 이내, 입력 대상과 실제 이동량은 정확히 일치해야 한다. 마지막 화면에서 (52, 124)의 파랑과 (52, 145)의 주황을 PixelCopy와 Metal로 읽고 Chrome과 CSS 픽셀 중심을 비교한다. 기본 빌드에 검증 코드가 들어가지 않아야 한다.

실제 손가락으로 스크롤하는 제스처와 실기기 성능은 이 비교에서 판정하지 않는다.
