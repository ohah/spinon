# Flex 안의 Grid minmax() 열

[계획](../../../../plan/c10-3-flex-grid-minmax-columns.md) · [기준선 계약](../../0053-c10-3-4-flex-baseline.md#flex-안의-grid-열-하한과-상한) · [HTML](../../../../tests/fixtures/css/c10/flex-grid-minmax-columns.html) · [Chrome 기준값과 추가 입력](../../../../tests/fixtures/css/references/flex-grid-minmax-columns.json) · [화면 검사](../../../../tools/css-reference/flex-grid-minmax-columns.test.mjs)

## 열의 하한과 상한이 줄바꿈에 미치는 영향

각 예제의 첫 열에는 48px와 24px 너비의 PNG가 하나씩 들어 있다. 둘째 열에는 첫 행에 `H H H`, 다음 행에 `H`가 들어 있다. 표는 Chrome 159에서 Ahem으로 측정한 두 열의 너비다. 단위는 CSS px이며 열 사이 간격 8px는 별도다.

| 열 정의 | Flex 176px | Flex 304px | 관찰 결과 |
| --- | --- | --- | --- |
| max-content minmax(32px, 20px) | 48 + 32 | 48 + 32 | 상한이 작아도 하한을 유지한다. |
| min-content minmax(min-content, 64px) | 48 + 48 | 48 + 64 | 둘째 열의 문단이 세 줄에서 두 줄로 바뀐다. |
| max-content minmax(0px, 1fr) | 48 + 48 | 48 + 100 | 넓어지면 내용 전체가 한 줄에 들어간다. |
| minmax(48px, auto) fit-content(64px) | 112 + 64 | 112 + 64 | 고정 너비 184px에서 첫 열이 남는 공간을 받는다. |
| minmax(auto, 48px) minmax(25%, 1fr) | 48 + 48 | 48 + 176 | Grid가 Flex의 여유 공간을 받아 둘째 열을 넓힌다. |

| Flex 너비 | Chrome 159 · Ahem | Android API 37 · SwiftShader | iOS 26.2 · Metal |
| --- | --- | --- | --- |
| 176px | ![Chrome 176px](176/chrome.png) | ![Android 176px](176/android.png) [로그](176/android.json) | ![iOS 176px](176/ios.png) [로그](176/ios.json) |
| 304px | ![Chrome 304px](304/chrome.png) | ![Android 304px](304/android.png) [로그](304/android.json) | ![iOS 304px](304/ios.png) [로그](304/ios.json) |

연두색은 글자 셀, 주황색은 Grid, 파란색은 옆 Flex 항목이다. 넷째 예제의 고정 너비 184px는 좁은 Flex의 176px를 초과한다. 이때 파란 항목은 흰색 영역을 벗어나지만 앞의 Grid와 겹치지 않는다.

## 비교 방법과 경계 조건

- Chrome에서 360 × 780 CSS px, DPR 1로 열고 Ahem과 PNG를 불러왔다. Flex 너비를 176 → 304 → 176px로 바꿨을 때 처음과 마지막의 좌표와 캡처가 같았다. Rust에서는 너비별로 문서를 새로 구성했다. 요소 37개의 좌표와 크기, 문단 15개의 첫 줄·마지막 줄 기준선을 비교했다. 후속 막대는 각각 y=648px와 y=556px에서 시작했다.
- 추가 입력은 `edgeCases[].scene`의 `@png`에 기본 HTML의 첫 이미지 주소를 넣는다. Chrome의 `Range.getClientRects()`와 Ahem으로 얻은 기준선을 기본 입력의 인라인 표식과 대조했다. 고정·자동 너비, 셀의 명시 배치와 여러 열에 걸친 문단, 빈 열, 숨긴 셀, 정렬과 `fit-content()` 혼합을 포함한 860개 입력에서 상자 5,880개와 문단 3,236개의 좌표·크기·기준선 오차가 1/64 CSS px 이내였다.
- 예를 들어 `max-content minmax(25%, 0fr)`의 자동 너비를 정할 때 둘째 열의 최소 내용 폭 20px를 포함한다. Grid 너비를 48 + 8 + 20 = 76px로 정한 뒤 비율을 계산하면 실제 둘째 열 너비는 19px가 된다. `0fr` 자체의 기본 크기는 유지하되, 이 열만 차지하는 문단의 최대 너비까지 다른 열의 비율에 반영하지 않는다. 예를 들어 `minmax(0px, 1fr) minmax(80px, 0fr)`에서 기본 크기 80px를 반영한 결과는 80px와 80px다.
- 여러 열에 걸친 180px 문단이 `minmax(0px, 1fr) 1fr minmax(0px, auto)`를 차지하고 세 번째 열이 20px, 간격이 12px이면 두 가변 열은 각각 68px가 된다. 문단이 요구하는 폭은 한 번만 나눈다.
- 범위를 벗어난 길이 합계, 비율 합계와 백분율 상한을 거부한다. 자동 너비 측정 중 글자에 배정되는 폭이 먼저 유한 범위를 벗어나면 `layout_failed`를 보고한다. 거부한 입력은 화면을 생성하지 않는다.

## 모바일 화면

- Android API 37 ARM64 에뮬레이터는 OpenGL ES와 ANGLE·SwiftShader를 사용했고, iPhone 17 Pro iOS 26.2 시뮬레이터는 Metal을 사용했다. 화면마다 상자 40개, 이미지 10개, 글자 묶음 16개를 그렸다. 실행 로그의 입력과 캡처 해시, 문서 버전과 그리기 세대를 함께 확인했다.
- 두 플랫폼의 첫 예제는 두 너비 모두 첫 문단이 세 줄이다. 둘째·셋째·다섯째 예제는 두 줄에서 한 줄로 바뀐다. 넷째는 계속 한 줄이다. 304px 화면에서 둘째 열의 너비를 위에서부터 읽으면 Android는 32, 64, 57.90, 57.90, 176px이고 iOS는 32, 64, 53.33, 53.33, 176px다. 시스템 글꼴 너비에 따라 셋째와 넷째가 다르다.
- 둘째 예제의 고정 상한은 글자 한 줄보다 커질 수 있다. Chrome에서 `#content-minimum .text`의 글꼴 크기만 10px로 바꾸고 Flex 너비를 304px로 두면 Ahem 한 줄의 폭은 50px, 텍스트 열은 64px다. 셋째 예제처럼 글자 한 줄의 폭만큼만 늘어날 것으로 가정하면 이 차이를 놓친다.
- 글자 획과 정렬 대상 그림 하단의 차이는 최대 Android 1 물리 px, iOS 0 물리 px였다. 각 그림의 네 지점에서 읽은 RGB는 Chrome과 같았다. 배경과 간격 오차는 1 물리 px 이내였다.
- 빌드 복사본에서 `examples/bootstrap/index.html`을 교체하고 두 너비를 각각 실행했다. 기본 HTML로 복원한 뒤 두 앱에서 상자 세 개를 그렸다. Android 디버그 APK와 iOS 시뮬레이터 앱의 실행 파일에서 비교 HTML과 Ahem 바이트가 제외되고 Rust 테스트 실행 파일에는 들어 있는지 검사했다.
- 모바일에서는 위 다섯 예제를 두 너비에서 확인했다. 추가 860개 입력은 Chrome과 Rust에서 비교했다. 실기기 성능과 동일한 모바일 런타임에서의 연속 변경은 측정하지 않았다.

```sh
cargo test --locked -p spinon-runtime --lib grid_minmax_columns
node --test tools/css-reference/flex-grid-minmax-columns.test.mjs
```
