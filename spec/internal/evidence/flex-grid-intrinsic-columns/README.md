# Flex 안의 Grid 내용 기반 열

[계획](../../../../plan/c10-3-flex-grid-intrinsic-columns.md) · [기준선 계약](../../0053-c10-3-4-flex-baseline.md#flex-안의-grid-내용-기반-열) · [HTML](../../../../tests/fixtures/css/c10/flex-grid-intrinsic-columns.html) · [Chrome 좌표와 추가 입력](../../../../tests/fixtures/css/references/flex-grid-intrinsic-columns.json) · [화면 검사](../../../../tools/css-reference/flex-grid-intrinsic-columns.test.mjs)

## 열 크기와 줄바꿈

첫 열에는 정적 PNG, 둘째 열에는 `H H H`와 `H`를 넣었다. 주황색은 Grid 배경, 연두색은 글자 셀, 파란색은 Grid 옆의 Flex 항목이다. 아래 표는 Chrome 159에서 Ahem으로 측정한 두 열의 너비다. 열 사이의 8px는 제외했다.

| 열 정의 | Flex 176px | Flex 304px | 결과 |
| --- | --- | --- | --- |
| max-content min-content | 48 + 20 | 48 + 20 | 둘째 열이 한 글자 폭이라 세 줄로 나뉜다. |
| min-content max-content | 48 + 100 | 48 + 100 | 내용이 Flex를 넘어도 한 줄을 유지한다. |
| max-content auto | 48 + 48 | 48 + 100 | 넓어지면 한 줄에 필요한 만큼만 차지한다. |
| auto max-content | 76 + 100 | 76 + 100 | 너비 184px인 중첩 Grid의 첫 열이 남은 공간을 받는다. |
| min-content auto | 48 + 48 | 48 + 176 | flex-grow가 1이어서 한 줄 폭보다 넓어질 수 있다. |

| Flex 너비 | Chrome 159 · Ahem | Android API 37 · SwiftShader | iOS 26.2 · Metal |
| --- | --- | --- | --- |
| 176px | ![Chrome 176px](176/chrome.png) | ![Android 176px](176/android.png) [로그](176/android.json) | ![iOS 176px](176/ios.png) [로그](176/ios.json) |
| 304px | ![Chrome 304px](304/chrome.png) | ![Android 304px](304/android.png) [로그](304/android.json) | ![iOS 304px](304/ios.png) [로그](304/ios.json) |

176px 화면의 둘째·넷째 예제는 파란 항목이 흰색 영역 밖으로 나간다. 둘째 예제는 한 줄 폭을 유지하고, 넷째 예제는 Grid 너비가 184px로 고정되어 있다. 두 항목 모두 겹치지 않고 16px 간격을 유지한다.

## 검증 방법과 결과

- Chrome 159에서 뷰포트를 360 × 780 CSS px, DPR 1로 고정했다. Ahem과 PNG가 준비된 뒤 Flex 너비를 176 → 304 → 176px로 바꿨다. 처음과 마지막의 좌표와 화면 파일이 일치했다. Rust에서는 너비별로 새 문서를 생성했다. 37개 요소의 사각형과 15개 문단의 첫 줄·마지막 줄 기준선을 대조했다. 뒤따르는 막대는 각각 y=590px와 y=522px에서 시작했다.
- 추가 입력 493개의 `edgeCases[].scene`에서 `@png`에 기본 HTML의 첫 이미지 주소를 넣었다. Chrome의 `Range.getClientRects()`와 Ahem으로 구한 기준선을 기본 입력의 인라인 표식으로 확인했다. 여러 열에 걸친 셀, 빈 셀, 숨긴 셀, 고정·비율 트랙, 분산 정렬, 넘침을 포함해 좌표·크기·기준선 차이가 모두 1/64 CSS px 이내였다.
- 기본 정렬에서 자동 열이 늘어나지 않아 뒤의 셀이 최대 116px 왼쪽으로 밀렸다. 남는 공간을 자동 열에 배정한 후 명시한 시작 정렬에서는 늘어나지 않는지도 확인했다. 분산 정렬에서 간격을 소수 그대로 누적하면 493개 중 10개가 기준을 넘었다. 예를 들어 여백 140px를 세 곳에 나눌 때 46.65625px씩 적용해 두 번째 셀의 x 좌표가 165.33334px에서 165.3125px가 됐다.
- Android API 37 ARM64 에뮬레이터는 1080 × 2400, 배율 2.625이며 iPhone 17 Pro iOS 26.2 시뮬레이터는 1206 × 2622, 배율 3이다. 화면에서 측정한 한 단어와 한 줄의 너비는 각각 Android 42·152 물리 px, iOS 43·160 물리 px다. 셋째와 다섯째 예제의 첫 문단은 좁을 때 모바일에서 두 줄, Ahem에서 세 줄이었다. 넓을 때는 모두 한 줄이었다.
- 두 너비에서 글자 획과 정렬 대상 이미지 하단의 차이는 최대 Android 1 물리 px, iOS 0 물리 px였다. 그림마다 네 곳에서 읽은 RGB는 Chrome과 같았다. 각 화면은 상자 40개, 그림 10개, 문단 16개를 그렸다.
- 빌드용 복사본의 `examples/bootstrap/index.html`을 너비별로 교체했다. 기본 입력으로 복원해 두 앱에서 상자 세 개가 그려지는 것을 확인했다. Android 디버그 APK와 iOS 시뮬레이터 앱에 비교 HTML과 Ahem이 포함되지 않았고 Rust 테스트 실행 파일에서 기본 비교 HTML과 Ahem을 확인했다.
- 모바일 비교는 위 두 너비의 다섯 예제로 한정했다. 추가 493개 입력은 Chrome과 Rust에서 대조했다. 실기기 성능과 같은 런타임에서의 동적 변경은 측정하지 않았다.

```sh
cargo test --locked -p spinon-runtime --lib grid_intrinsic_columns
node --test tools/css-reference/flex-grid-intrinsic-columns.test.mjs
```
