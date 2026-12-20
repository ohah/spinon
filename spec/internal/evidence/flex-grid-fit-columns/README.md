# Flex 안의 Grid fit-content() 열

[계획](../../../../plan/c10-3-flex-grid-fit-columns.md) · [기준선 계약](../../0053-c10-3-4-flex-baseline.md#flex-안의-grid-열-상한) · [HTML](../../../../tests/fixtures/css/c10/flex-grid-fit-columns.html) · [Chrome 기준값과 추가 입력](../../../../tests/fixtures/css/references/flex-grid-fit-columns.json) · [화면 검사](../../../../tools/css-reference/flex-grid-fit-columns.test.mjs)

## 열에 상한을 지정한 경우

각 예제의 첫 열에는 48px와 24px 너비의 PNG가 하나씩 들어 있다. 둘째 열에는 첫 행에 `H H H`, 다음 행에 `H`가 들어 있다. 다음 값은 Chrome 159에서 Ahem으로 측정한 두 열의 너비다. 단위는 CSS px이며 열 사이 간격 8px는 별도다.

| 열 정의 | Flex 176px | Flex 304px | 관찰 결과 |
| --- | --- | --- | --- |
| max-content fit-content(0px) | 48 + 20 | 48 + 20 | 둘째 열이 한 글자 폭보다 작아지지 않는다. |
| min-content fit-content(60px) | 48 + 48 | 48 + 60 | 넓어지면 한 줄에 두 글자가 들어간다. |
| max-content fit-content(80px) | 48 + 48 | 48 + 80 | 여유가 있어도 상한을 넘지 않는다. |
| auto fit-content(64px) | 112 + 64 | 112 + 64 | 폭이 184px인 중첩 Grid에서 첫 열이 남는 공간을 받는다. |
| fit-content(12px) fit-content(40%) | 48 + 41.59375 | 48 + 92.796875 | 그림이 첫 열의 상한보다 크다. 둘째 열에는 Grid 내부 너비의 40%가 적용된다. |

| Flex 너비 | Chrome 159 · Ahem | Android API 37 · SwiftShader | iOS 26.2 · Metal |
| --- | --- | --- | --- |
| 176px | ![Chrome 176px](176/chrome.png) | ![Android 176px](176/android.png) [로그](176/android.json) | ![iOS 176px](176/ios.png) [로그](176/ios.json) |
| 304px | ![Chrome 304px](304/chrome.png) | ![Android 304px](304/android.png) [로그](304/android.json) | ![iOS 304px](304/ios.png) [로그](304/ios.json) |

연두색은 글자 셀, 주황색은 Grid, 파란색은 옆 Flex 항목이다. 넷째 예제의 고정 너비 184px는 좁은 Flex의 176px를 초과한다. 이때 파란 항목은 흰색 영역을 벗어나지만 앞의 Grid와 겹치지 않는다. 다섯째 예제는 옆 파란 항목이 글자 셀 끝이 아닌 Grid 끝에서 16px 떨어진다.

## 측정 방법과 경계 조건

- Chrome을 360 × 780 CSS px, DPR 1로 열고 Ahem과 PNG를 불러온 뒤 Flex 너비를 176 → 304 → 176px로 바꿨다. 처음과 마지막의 좌표와 캡처가 같았다. Rust에서는 너비별로 문서를 새로 구성했다. 37개 요소의 좌표와 크기, 문단 15개의 첫 줄·마지막 줄 기준선을 비교했다. 후속 막대는 각각 y=648px와 y=576px에서 시작했다.
- 추가 입력은 `edgeCases[].scene`의 `@png`에 기본 HTML의 첫 이미지 주소를 넣는다. Chrome의 `Range.getClientRects()`와 Ahem으로 얻은 기준선을 기본 입력의 인라인 표식과 대조했다. 고정·비율 상한, 혼합 트랙, 빈 셀, 화면에 표시하지 않는 셀, 명시 배치와 여러 열에 걸친 문단을 포함한 542개 입력에서 모든 요소의 좌표·크기·기준선 오차가 1/64 CSS px 이내였다.
- 두 단어 폭이 60px일 때 59.984375px에서는 한 줄, 59.96875px에서는 두 줄이 된다. Blink의 [줄바꿈 폭](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/core/layout/inline/line_breaker.h#L302-L308), [최소 단위 덧셈](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/platform/geometry/layout_unit.h#L314-L316)과 [소수점 6비트 단위](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/platform/geometry/layout_unit.h#L434)를 확인했다. 문단 줄바꿈 폭에만 1/64px를 더했다. 반복되는 열의 상한은 먼저 같은 단위로 내린다. 예를 들어 187px의 20.25% 상한이 연속된 경우 셋째 열의 x는 107.735px에서 107.71875px로 바뀌었다.
- 넷째 예제의 첫 행을 48px로 고정하면 기준선까지의 여백 14px와 두 줄 높이 48px의 합이 다음 행의 시작점 56px를 넘는다. 이 두 입력은 추가 비교에 두고, 기본 화면은 72px 행으로 두 셀 사이에 18px를 확보했다.

## 모바일 화면

- Android API 37 ARM64 에뮬레이터는 1080 × 2400, 배율 2.625다. iPhone 17 Pro iOS 26.2 시뮬레이터는 1206 × 2622, 배율 3이다. 두 너비 모두 상자 40개, 그림 10개, 문단 16개를 그렸다.
- 화면에서 측정한 한 단어와 한 줄의 너비는 Android 42·152 물리 px, iOS 43·160 물리 px다. 한 줄의 너비는 각각 약 57.90, 53.33 CSS px다. 둘째 예제에서 넓을 때는 양쪽 모두 한 줄에 들어가고, 좁을 때는 48px만 받아 두 줄이 된다. Ahem에서는 각각 두 줄과 세 줄이다. 전체 예제에서 글자 획과 정렬 대상 그림 하단의 차이는 최대 Android 1 물리 px, iOS 0 물리 px였다. 각 그림의 네 지점에서 읽은 RGB는 Chrome과 같았다.
- 빌드 복사본의 `examples/bootstrap/index.html`을 교체해 두 너비를 각각 실행했다. 기본 입력으로 복원한 뒤 양쪽에서 상자 세 개를 그렸다. Android 디버그 APK와 iOS 시뮬레이터 앱의 실행 파일에는 비교 HTML과 Ahem 바이트가 없었고, Rust 테스트 실행 파일에는 기본 비교 HTML과 Ahem이 있었다.
- 모바일에서는 위 다섯 예제를 두 너비에서 확인했다. 추가 542개 입력은 Chrome과 Rust에서 비교했다. 실기기 성능 및 동일 런타임의 동적 변경은 측정하지 않았다.

```sh
cargo test --locked -p spinon-runtime --lib grid_fit_columns
cargo test --locked -p spinon-text-layout --lib normal_wrap_uses_one_layout_unit
node --test tools/css-reference/flex-grid-fit-columns.test.mjs
```
