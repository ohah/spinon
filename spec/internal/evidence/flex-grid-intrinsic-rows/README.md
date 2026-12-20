# Flex 안의 Grid 자동 높이

[계획](../../../../plan/c10-3-flex-grid-intrinsic-rows.md) · [기준선 계약](../../0053-c10-3-4-flex-baseline.md) · [두 행 HTML](../../../../tests/fixtures/css/c10/flex-grid-intrinsic-rows.html) · [Chrome 좌표와 추가 사례](../../../../tests/fixtures/css/references/flex-grid-intrinsic-rows.json)

## 이미지 너비를 바꿨을 때의 행 높이

주황색이 Grid, 연두색이 글자 셀, 파란색이 바깥 Flex의 정렬 대상이다. 왼쪽 첫 그림을 너비 48px에서 60px로 키우면 높이는 32px에서 40px로 바뀐다. 아래는 Chrome 159에서 측정한 두 행의 높이다. 행 사이 간격 8px는 표에서 제외했다.

| 행 정의 | 너비 48px | 너비 60px | 확인한 동작 |
| --- | --- | --- | --- |
| 1fr 1fr | 38 + 38 | 46 + 46 | 두 행 모두 큰 쪽에 맞춘다. |
| 55% 1fr | 38.5 + 24 | 42.8906 + 27.1094 | 첫 행은 Grid 높이의 55%다. 둘째 행에는 한 줄 높이가 필요하다. |
| auto 1fr | 38 + 24 | 46 + 24 | 첫 행만 그림에 맞춰 커진다. |
| 1fr 36px | 62 + 36 | 70 + 36 | 중간 블록을 거치고 오른쪽의 H 두 글자가 줄바꿈된다. |
| min-content max-content | 44 + 24 | 52 + 24 | 첫 이미지의 위 여백 6px를 포함한다. |

| 그림 너비 | Chrome 159 · Ahem | Android API 37 · SwiftShader | iOS 26.2 · Metal |
| --- | --- | --- | --- |
| 48px | ![Chrome 48px](48/chrome.png) | ![Android 48px](48/android.png) [로그](48/android.json) | ![iOS 48px](48/ios.png) [로그](48/ios.json) |
| 60px | ![Chrome 60px](60/chrome.png) | ![Android 60px](60/android.png) [로그](60/android.json) | ![iOS 60px](60/ios.png) [로그](60/ios.json) |

## 측정과 재현

- Chrome을 360 × 780 CSS px, DPR 1로 열어 Ahem과 PNG를 불러왔다. 너비를 48 → 60 → 48px로 바꾸고 `getBoundingClientRect()`와 인라인 표식으로 좌표와 기준선을 읽었다. 처음과 마지막의 좌표와 화면 파일이 같았다. Rust에서는 너비별로 문서를 새로 만들었다. 요소 37개와 문단 15개의 양 끝을 비교했고 다음 블록은 각각 508.5px와 548px에서 시작했다.
- 추가 입력 164개는 `edgeCases[].scene`의 `@png`에 원본의 첫 이미지 주소를 넣었다. Chrome에서는 `Range.getClientRects()`와 Ahem의 기준선 위치를 사용했다. 기본 입력에서 인라인 표식과 대조했다. 여러 행에 걸친 셀, 0fr과 0%, 110%, 줄바꿈, 세 행, 숨긴 셀과 빈 셀을 포함했다. Rust와 Chrome의 좌표·크기·기준선 차이는 1/64 CSS px 이내였다.
- Android API 37 ARM64 에뮬레이터는 1080 × 2400에서 2.625배, iPhone 17 Pro iOS 26.2 시뮬레이터는 1206 × 2622에서 3배다. 두 너비 모두 정렬 대상 H와 그림 하단 차이는 최대 Android 1 물리 px, iOS 0 물리 px였다. 그림당 네 곳에서 RGB를 읽었고 각 채널은 Chrome과 같았다.
- Android의 너비 48px 예제에서 두 번째 Grid는 위쪽 430, 아래쪽 611 물리 px다. 첫 행 끝 529에 간격 21과 한 줄 63을 더하면 둘째 행 끝은 613이다. 남는 공간이 한 줄보다 작아 2px가 배경 밖으로 나온다. 화면 검사는 두 번째 행의 최소 높이와 각 시스템 글꼴을 반영한다.
- 빌드용 복사본의 `examples/bootstrap/index.html`을 두 입력으로 바꿔 앱을 각각 실행했다. 기본 HTML로 복원한 뒤 Android 디버그 APK와 iOS 시뮬레이터 앱에서 기본 상자 세 개를 확인했다. 두 실행 바이너리에는 비교용 HTML과 Ahem 파일 바이트가 없었고 Rust 테스트 실행 파일에서 기본 비교 HTML과 Ahem을 확인했다.
- 실기기 성능과 같은 런타임의 스타일 변경은 검증하지 않았다. 추가 164개는 Chrome과 Rust에서 비교했다. 모바일에서는 두 너비의 다섯 예제를 실행했다.

```sh
cargo test --locked -p spinon-runtime --lib grid_intrinsic_rows_
node --test tools/css-reference/flex-grid-intrinsic-rows.test.mjs
```
