# Flex 안의 Grid 자동 너비

[계획](../../../../plan/c10-3-flex-grid-auto-width.md) · [기준선 계약](../../0053-c10-3-4-flex-baseline.md#flex-안의-grid-자동-너비) · [기본 입력](../../../../tests/fixtures/css/c10/flex-grid-auto-width.html) · [여러 열에 걸친 문단](../../../../tests/fixtures/css/c10/flex-grid-auto-width-span.html) · [Chrome 좌표와 추가 사례](../../../../tests/fixtures/css/references/flex-grid-auto-width.json)

## Flex 너비를 바꿨을 때

주황색은 Grid, 연두색은 글자 셀, 파란색은 Grid 옆의 Flex 항목이다. Chrome 159에서 Ahem으로 측정한 두 열의 너비다. 두 열 사이 간격 8px는 열 너비에 포함하지 않았다.

| 열 정의 | Flex 216px | Flex 304px | 관찰한 결과 |
| --- | --- | --- | --- |
| 1fr 1fr | 48 + 48 | 48 + 48 | 첫 열의 이미지에 맞춰 두 열이 같은 너비를 쓴다. |
| 50% 1fr | 72 + 64 | 116 + 108 | flex-grow가 1이어서 남는 공간을 받는다. |
| 72px 1fr | 72 + 64 | 72 + 140 | 오른쪽 셀의 H 네 글자가 두 줄에서 한 줄로 바뀐다. |
| 1fr 24px | 48 + 24 | 48 + 24 | 중간 블록 안의 두 번째 열은 계속 두 줄이다. |
| 2fr 1fr | 48 + 24 | 48 + 24 | 첫 이미지의 위 여백 6px를 유지한다. |

| Flex 너비 | Chrome 159 · Ahem | Android API 37 · SwiftShader | iOS 26.2 · Metal |
| --- | --- | --- | --- |
| 216px | ![Chrome 216px](216/chrome.png) | ![Android 216px](216/android.png) [로그](216/android.json) | ![iOS 216px](216/ios.png) [로그](216/ios.json) |
| 304px | ![Chrome 304px](304/chrome.png) | ![Android 304px](304/android.png) [로그](304/android.json) | ![iOS 304px](304/ios.png) [로그](304/ios.json) |

세 번째 예제는 Flex 너비가 304px일 때 글자와 공백의 폭에 따라 달라진다. 화면에서 읽은 Grid 너비는 Chrome 220px, Android 약 158.86px, iOS 약 152.67px다. 세 화면 모두 한 줄이며, Flex를 216px로 줄이면 Grid 너비는 144px로 같고 두 줄이 된다.

## 여러 열에 걸친 문단과 줄바꿈

첫 행의 문단은 모두 `H H H H H`다. 첫 예제는 한 열에 글자만 넣었다. 나머지는 둘째 행의 첫 열에 너비 48px 이미지를 넣고 열 사이 간격을 12px로 정했다. 열 비율이 1:1, 2:1, 1:2, 1:1:1이면 이미지에 필요한 Grid 최소 너비는 각각 108, 84, 156, 168px다. 화면 검사는 각 플랫폼에서 한 줄에 필요한 너비와 이 최소 너비 중 큰 값을 적용한다.

| [Chrome 좌표](span/chrome.json) | [Android 로그](span/android.json) | [iOS 수정 전과 진단값](span/ios-before.json) | [iOS 수정 후 로그](span/ios.json) |
| --- | --- | --- | --- |
| ![Chrome](span/chrome.png) | ![Android](span/android.png) | ![iOS에서 마지막 글자가 다음 줄로 넘어간 모습](span/ios-before.png) | ![iOS에서 다섯 글자가 한 줄에 들어간 모습](span/ios.png) |

- 자동 너비를 허용한 직후에는 추가 사례 220개 중 22개에서 Chrome과 차이가 났다. 가장 큰 너비 차이는 52px였다. 예를 들어 93번에서 두 열의 최소 너비는 20px와 24px다. 문단 너비 180px에서 간격 8px와 두 최소 너비를 빼고 나머지를 먼저 나눠 주면 84px와 88px가 된다. 이때 두 열을 큰 쪽으로 맞추면 총 184px다. 문단의 최대 너비를 fr 계산에 한 번만 반영하면 86 + 8 + 86 = 180px가 된다.
- iOS 수정 전 화면의 세 번째 예제에서만 마지막 H가 다음 줄로 넘어갔다. 계측 빌드에서 한 줄에 필요한 너비는 92.216796875px, 2fr과 1fr에 간격을 더한 너비는 92.216789245605px였다. 트랙 크기와 간격을 배정·측정·정렬할 때 합을 f64로 누적한 뒤 f32로 변환했다. 같은 입력으로 다시 실행해 한 줄에 다섯 글자가 있는지 확인했다.
- 별도 회귀 입력은 Ahem 20px의 `H H H`와 간격 5px, 열 2fr 1fr이다. Flex 너비 304, 172, 171px에서 Chrome의 문단 너비는 각각 99.984375, 99.984375, 99px이고 줄 수는 1, 1, 2다. 수정 전 Rust는 첫 번째 너비에서 99.99999px로 두 줄이 됐다. 수정 후에는 Chrome과 줄 수가 같고 너비 차이는 1/64 CSS px 이내다.

## 측정과 재현

- Chrome을 360 × 780 CSS px, DPR 1로 열고 Ahem과 PNG를 불러왔다. Flex 너비를 216 → 304 → 216px로 바꾸면서 `getBoundingClientRect()`와 인라인 표식으로 좌표와 기준선을 읽었다. 처음과 마지막의 좌표와 화면 파일이 같았다. Rust에서는 너비별로 문서를 새로 만들었다. 요소 37개의 좌표와 크기, 문단 15개의 첫 줄과 마지막 줄 기준선을 비교했다. 뒤따르는 막대는 각각 y=522px와 y=512px에서 시작했다.
- 추가 입력은 `edgeCases[].scene`의 `@png` 자리에 기본 입력의 첫 이미지 주소를 넣는다. Chrome의 `Range.getClientRects()`와 Ahem 기준선을 기본 예제의 인라인 표식과 대조했다. 여러 열에 걸친 셀, 줄바꿈, 넘침과 숨긴 셀 등을 포함한 220개 사례에서 Rust와 Chrome의 좌표·크기·기준선 차이가 1/64 CSS px 이내였다.
- Android API 37 ARM64 에뮬레이터는 1080 × 2400에서 2.625배, iPhone 17 Pro iOS 26.2 시뮬레이터는 1206 × 2622에서 3배다. 두 너비에서 글자 H의 획과 정렬 대상 그림 하단의 차이는 최대 Android 1 물리 px, iOS 0 물리 px였다. 각 그림의 네 지점에서 읽은 RGB는 Chrome과 같았다.
- 빌드용 복사본의 `examples/bootstrap/index.html`을 입력마다 교체해 실행했다. 기본 HTML로 복원한 뒤 두 앱에서 상자 세 개를 그렸다. Android 디버그 APK와 iOS 시뮬레이터 앱의 실행 바이너리에 비교 HTML과 Ahem 바이트가 없는지 검사하고, Rust 테스트 실행 파일에서는 기본 비교 HTML과 Ahem을 확인했다.
- 모바일에서 실행한 입력은 위 세 화면이다. 220개 추가 사례는 Chrome과 Rust로 비교했다. 실기기 성능과 같은 런타임에서의 스타일 변경은 측정하지 않았다.

```sh
cargo test --locked -p spinon-runtime --lib grid_auto_width_
node --test tools/css-reference/flex-grid-auto-width.test.mjs
```
