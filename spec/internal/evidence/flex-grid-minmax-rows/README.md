# Flex 안의 Grid minmax() 행

[계획](../../../../plan/c10-3-flex-grid-minmax-rows.md) · [기준선 계약](../../0053-c10-3-4-flex-baseline.md#flex-안의-grid-행-하한과-상한) · [HTML](../../../../tests/fixtures/css/c10/flex-grid-minmax-rows.html) · [Chrome 기준값과 추가 입력](../../../../tests/fixtures/css/references/flex-grid-minmax-rows.json) · [화면 검사](../../../../tools/css-reference/flex-grid-minmax-rows.test.mjs)

## 글이 줄바꿈되면 행 높이가 어떻게 변하나

각 Grid의 첫 열에 48 × 32px와 24 × 16px PNG를 놓고, 둘째 열에 `H H H`와 `H`를 썼다. 아래 값은 Chrome 159에서 Ahem으로 측정한 첫 행과 둘째 행 높이다. 단위는 CSS px이며 두 행 사이에 8px 간격이 있다.

| 행 정의 | Flex 176px | Flex 304px | 관찰 결과 |
| --- | --- | --- | --- |
| minmax(88px, 32px) 32px | 88 + 32 | 88 + 32 | 첫 행은 더 큰 하한을 유지한다. |
| minmax(min-content, 48px) minmax(28px, auto) | 72 + 28 | 48 + 28 | 세 줄에서 두 줄로 줄어들면서 Grid 전체 높이가 108px에서 84px로 바뀐다. |
| minmax(auto, 1fr) minmax(auto, 1fr) | 72 + 48 | 60 + 60 | 높이 128px에서 간격을 뺀 120px를 나눈다. 첫 행에 세 줄이 필요하면 60px를 넘는다. |
| minmax(48px, auto) minmax(24px, 32px) | 72 + 32 | 72 + 32 | 고정 높이 112px에서 남은 공간을 첫 행이 받는다. |
| minmax(50%, 1fr) minmax(28px, auto) | 92 + 28 | 92 + 28 | 첫 행은 64px 하한을 만족하고 둘째 행과 간격을 제외한 높이를 받는다. |

| Flex 너비 | Chrome 159 · Ahem | Android API 37 · SwiftShader | iOS 26.2 · Metal |
| --- | --- | --- | --- |
| 176px | ![Chrome 176px](176/chrome.png) | ![Android 176px](176/android.png) [로그](176/android.json) | ![iOS 176px](176/ios.png) [로그](176/ios.json) |
| 304px | ![Chrome 304px](304/chrome.png) | ![Android 304px](304/android.png) [로그](304/android.json) | ![iOS 304px](304/ios.png) [로그](304/ios.json) |

연두색은 글자 셀, 주황색은 Grid, 파란색은 옆 Flex 항목이다. 넷째 예제의 고정 너비 184px는 좁은 Flex의 176px를 초과한다. 이때 파란 항목은 흰색 영역을 벗어나지만 앞의 Grid와 겹치지 않는다.

## 측정과 회귀 사례

- Chrome에서 360 × 780 CSS px, DPR 1로 열어 글꼴과 이미지를 불러오고 Flex 너비를 176 → 304 → 176px로 바꿨다. 인라인 표식을 붙여도 상자 위치가 변하지 않았고 복원한 좌표와 캡처가 같았다. Rust에서는 너비마다 문서를 새로 구성했다. 요소 37개의 좌표와 크기, 문단 15개의 첫 줄·마지막 줄 기준선을 비교했다. 후속 막대는 각각 y=706px와 y=682px에서 시작했다.
- 추가 입력은 `edgeCases[].scene`의 `@png`를 기본 HTML의 첫 이미지 주소로 바꿔 쓴다. `tracks`는 Chrome의 실제 행 높이다. 기본 입력에서 `Range.getClientRects()`와 Ahem 글꼴로 얻은 기준선을 인라인 표식과 대조했다. 추가 940개 입력의 상자 6,424개와 문단 3,548개의 좌표·크기·기준선 오차는 1/64 CSS px 이내였다.
- 입력 300에서 `minmax(auto, 64px)` 행 속 글의 높이는 96px다. 그림 하단에 맞춘 글은 위에서 14px 아래에 놓이지만 둘째 행 시작은 첫 행 위에서 72px 아래다. 입력 877처럼 여러 행을 차지하는 글에도 기준선 보정량이 고정 상한에 중복해서 더해지지 않는다.
- 입력 716에서 문단은 세 행에 걸치며 필요한 높이는 첫 줄 정렬 보정량을 더해 134px다. 셋째 행 24px와 간격 16px를 빼면 두 행에 47px씩 돌아간다. 마지막 줄 정렬을 쓰는 입력 720에서는 두 행이 40px씩 받는다.
- 높이 제약, 암시 행, 비율 간격, 지원 범위 밖의 배치, 행의 크기·비율 합계와 백분율 계산이 유한 범위를 넘는 경우를 포함한 거부 입력 12개에서 오류 속성과 결과 미생성을 확인했다.

## 모바일 화면

- Android API 37 ARM64 에뮬레이터는 OpenGL ES와 ANGLE·SwiftShader를 사용했고 iPhone 17 Pro iOS 26.2 시뮬레이터는 Metal을 사용했다. 화면마다 상자 40개, 이미지 10개, 글자 묶음 16개를 그렸다. 실행 로그의 문서 버전과 그리기 세대, 입력과 캡처 해시를 비교했다.
- 시스템 글꼴의 `H H H` 한 줄 너비는 Android 57.90px, iOS 53.33px다. 첫째·둘째·셋째·다섯째 예제에서 176px의 두 줄이 304px에서 한 줄이 된다. 넷째는 한 줄을 유지한다. 둘째 예제의 첫 행은 두 줄이 들어가도 48px로 충분하며 셋째 예제는 60px씩 갖는다. 이 때문에 두 너비에서 모두 다섯 Grid의 높이는 각각 128, 84, 128, 112, 128px다.
- 그림 아래와 정렬 대상 글자 획의 최대 차이는 Android 1 물리 px, iOS 0 물리 px다. 각 그림의 네 지점에서 읽은 RGB는 Chrome과 같았다. 마지막 막대는 화면 상단에서 Android 1,923 물리 px, iOS 2,229 물리 px에 그려졌고 너비를 바꿔도 그대로였다.
- 빌드 복사본의 `examples/bootstrap/index.html`을 교체해 너비별로 실행했다. 복원 후 기본 화면에서 양쪽 모두 상자 세 개를 그렸다. 기본 Android 디버그 APK와 iOS 시뮬레이터 앱의 실행 파일에서 비교용 HTML과 Ahem 바이트가 제외되고 Rust 테스트 실행 파일에 포함되는지 확인했다.
- 모바일은 위 다섯 예제의 두 너비를 확인했다. 추가 입력 940개는 Chrome과 Rust에서 비교했다. 실기기 성능과 같은 모바일 런타임에서의 연속 변경은 측정하지 않았다.

```sh
cargo test --locked -p spinon-runtime --lib grid_minmax_rows
node --test tools/css-reference/flex-grid-minmax-rows.test.mjs
```
