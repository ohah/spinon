# Flex 안의 Grid fit-content() 행

[계획](../../../../plan/c10-3-flex-grid-fit-rows.md) · [기준선 계약](../../0053-c10-3-4-flex-baseline.md#flex-안의-grid-행의-내용-크기-상한) · [HTML](../../../../tests/fixtures/css/c10/flex-grid-fit-rows.html) · [Chrome 기준값과 추가 입력](../../../../tests/fixtures/css/references/flex-grid-fit-rows.json) · [화면 검사](../../../../tools/css-reference/flex-grid-fit-rows.test.mjs)

## 글이 줄바꿈되면 행 높이가 어떻게 변하나

각 Grid의 첫 열에 48 × 32px와 24 × 16px PNG를 놓고, 둘째 열에 `H H H`와 `H`를 썼다. 아래 값은 Chrome 159에서 Ahem으로 측정한 첫 행과 둘째 행 높이다. 단위는 CSS px이며 두 행 사이에 8px 간격이 있다.

| 행 정의 | Flex 176px | Flex 304px | 관찰 결과 |
| --- | --- | --- | --- |
| fit-content(16px) 32px | 86 + 32 | 38 + 32 | 첫 줄을 그림과 맞추는 14px에 세 줄 또는 한 줄의 높이를 더한다. |
| fit-content(0px) minmax(28px, auto) | 72 + 28 | 48 + 28 | 상한이 0이어도 자동 최소 높이는 남는다. |
| fit-content(25%) 1fr | 72 + 48 | 38 + 82 | 고정 높이 128px의 25%인 32px보다 내용의 자동 최소 높이가 크다. |
| auto fit-content(96px) | 80 + 24 | 80 + 24 | 단어 하나를 담는 둘째 행은 24px만 쓴다. 첫 행은 남은 공간을 받는다. |
| fit-content(100%) auto | 72 + 48 | 38 + 82 | 상한이 높아도 첫 행은 내용보다 커지지 않는다. |

| Flex 너비 | Chrome 159 · Ahem | Android API 37 · SwiftShader | iOS 26.2 · Metal |
| --- | --- | --- | --- |
| 176px | ![Chrome 176px](176/chrome.png) | ![Android 176px](176/android.png) [로그](176/android.json) | ![iOS 176px](176/ios.png) [로그](176/ios.json) |
| 304px | ![Chrome 304px](304/chrome.png) | ![Android 304px](304/android.png) [로그](304/android.json) | ![iOS 304px](304/ios.png) [로그](304/ios.json) |

연두색은 글자 셀, 주황색은 Grid, 파란색은 옆 Flex 항목이다. 넷째 예제의 고정 너비 184px는 좁은 Flex의 176px를 초과한다. 이때 파란 항목은 흰색 영역을 벗어나지만 앞의 Grid와 겹치지 않는다.

## 측정과 회귀 사례

- Chrome에서 360 × 780 CSS px, DPR 1로 열어 글꼴과 이미지를 불러오고 Flex 너비를 176 → 304 → 176px로 바꿨다. 인라인 표식을 붙여도 상자 위치가 변하지 않았고 복원한 좌표와 캡처가 같았다. Rust에서는 너비마다 문서를 새로 구성했다. 요소 37개의 좌표와 크기, 문단 15개의 첫 줄·마지막 줄 기준선을 비교했다. 후속 막대는 각각 y=704px와 y=632px에서 시작했다.
- 추가 입력은 `edgeCases[].scene`의 `@png`를 기본 HTML의 첫 이미지 주소로 바꿔 쓴다. `tracks`는 Chrome의 실제 행 높이다. 기본 입력에서 `Range.getClientRects()`와 Ahem으로 얻은 기준선을 인라인 표식과 대조했다. Rust는 추가 1,772개 입력의 상자 11,816개와 문단 6,460개의 좌표·크기·기준선을 비교했다. 허용 오차는 1/64 CSS px다. 숨긴 상자 28개는 Chrome의 0 크기와 Spinon의 그리기 제외를 확인한다.
- 입력 번호는 0부터 시작한다. 입력 36의 첫 행은 110px다. 같은 글에 `min-height:0`을 넣은 1060에서는 그림이 필요한 32px로 줄었다. 상한을 바꾼 228과 1084를 같은 방법으로 비교하면 110px에서 58.5px로 줄었다. 줄 수는 같고 넘친 글이 아래까지 이어진다. 1120은 미정인 높이를 구한 뒤 35%를 해석해 49.6875px를 배정한다.
- 입력 816은 자동 최소 크기 때문에 `fit-content(0px)` 두 행이 67px와 59px를 쓴다. 1250과 1298에서는 `min-height:0`인 문단이 두 행에 걸쳤다. 57.62px와 42px를 더한 값만 제한하면 각 행의 남은 공간 차이로 3.81px가 더 배정됐다. 두 행에 각각 상한을 적용한 뒤 57.609375px와 42px가 됐다.
- 거부 입력 12개에서 오류 속성과 결과 미생성을 확인했다. 백분율 기준이 정해지는 시점과 상관없이 계산된 상한이 유한 범위를 벗어나면 거부한다. `fit-content(12px) 2e38px 2e38px`는 고정 길이 합이 유한 범위를 넘는다. `fit-content(2e38px) fit-content(2e38px)`는 두 값이 상한이므로 그대로 더하지 않는다.

## 모바일 화면

- Android API 37 ARM64 에뮬레이터는 OpenGL ES와 ANGLE·SwiftShader를, iPhone 17 Pro iOS 26.2 시뮬레이터는 Metal을 사용했다. 너비별 화면마다 상자 40개, 이미지 10개, 글자 묶음 16개를 그렸다. 실행 로그의 문서 버전과 그리기 세대, 입력과 캡처 해시를 대조했다.
- 시스템 글꼴의 `H H H` 한 줄 너비는 Android 57.90px, iOS 53.33px다. 첫째·둘째·셋째·다섯째 예제의 문단은 176px에서 두 줄, 304px에서 한 줄이다. 넷째는 한 줄을 유지한다.
- 첫 예제의 첫 줄을 그림 하단에 맞추려면 Android는 13px, iOS는 15px만큼 글을 내린다. 줄 높이는 24px다. 따라서 첫 행은 Android에서 61 → 37px, iOS에서 63 → 39px로 바뀐다. 마지막 줄에 맞추는 둘째 예제의 첫 행은 각각 48 → 37px와 48 → 39px다.
- 두 너비에서 그림 하단과 정렬 대상 글자 획의 최대 차이는 Android 1 물리 px, iOS 0 물리 px다. 각 그림의 네 지점에서 읽은 RGB는 Chrome과 같았다. 후속 막대의 화면 위쪽 기준 위치는 Android 1,853 → 1,761 물리 px, iOS 2,154 → 2,055 물리 px다.

### 여러 행에 걸친 문단

[추가 입력](../../../../tests/fixtures/css/c10/flex-grid-fit-rows-span.html)의 첫 줄은 위치를 잡기 위한 단일 셀이다. 그 아래 두 예제는 `fit-content(0px)` 두 행에 글을 걸쳤다. 이어지는 두 예제는 `min-height:0`을 지정하고 각 행의 상한을 57.62px와 42px로 설정했다. 각 쌍은 첫 줄 정렬, 마지막 줄 정렬 순서다.

| Chrome 159 · Ahem | Android API 37 · SwiftShader | iOS 26.2 · Metal |
| --- | --- | --- |
| ![Chrome의 두 행](span/chrome.png) [좌표](span/chrome.json) | ![Android의 두 행](span/android.png) [로그](span/android.json) | ![iOS의 두 행](span/ios.png) [로그](span/ios.json) |

- 두 모바일 환경에서 모두 다섯 줄이 그려졌다. 자동 최소 높이를 사용한 첫 줄 정렬의 Grid 높이는 Android 133px, iOS 135px다. 마지막 줄 정렬은 양쪽 모두 120px다. 명시한 0을 사용하면 기준선 정렬과 관계없이 두 행과 간격의 합이 107.609375px로 제한된다. 화면에서 확인한 행과 셀, 글자 획, 후속 막대의 위치는 각 플랫폼의 기대값과 물리 1px 이내로 일치했다.
- 세 번째 예제는 글이 아래로, 네 번째 예제는 위로 넘친다. 행 사이 간격 8px을 포함해도 전체 높이가 문단의 120px보다 작다. 두 예제의 글이 서로 겹치지 않도록 예제 사이에 여백을 뒀다.

## 재현과 범위

- 빌드 복사본의 `examples/bootstrap/index.html`을 공통 입력으로 교체하고 `width:176px`를 그대로 두거나 `width:304px`로 바꾼 뒤 너비별로 실행했다. 추가 화면은 별도의 HTML을 썼다. 기본 HTML로 복원한 두 앱에서 상자 세 개가 그려졌고, Android 디버그 APK와 iOS 시뮬레이터 앱의 실행 파일에 비교 HTML과 Ahem 바이트가 남지 않았는지 검사했다. Rust 테스트 실행 파일에서는 공통 입력과 Ahem을 찾았다.
- 모바일에서는 기본 화면 두 너비와 여러 행에 걸친 네 예제를 확인했다. 1,772개 전체 입력은 Chrome과 Rust에서 비교했다. 실기기 성능과 같은 모바일 런타임에서의 연속 변경은 측정하지 않았다.
- [Chrome 재실행 도구](../../../../tools/css-reference/replay-flex-grid-fit-rows.mjs)는 `agent-browser`에서 1,772개 입력의 좌표와 행 높이를 다시 읽고, 첫 줄과 마지막 줄에 넣은 크기 0인 인라인 표식으로 기준선을 측정한다. Node 래퍼로 설치했다면 `AGENT_BROWSER_NODE_WRAPPER`에 래퍼 파일의 경로를 지정할 수 있다.

```sh
cargo test --locked -p spinon-runtime --lib grid_fit_rows
cargo test --locked --release -p spinon-runtime --lib -- root_html_grid_fit_content_auto_rows:: grid_fit_rows --test-threads=3
node --test tools/css-reference/flex-grid-fit-rows.test.mjs
node tools/css-reference/replay-flex-grid-fit-rows.mjs
```
