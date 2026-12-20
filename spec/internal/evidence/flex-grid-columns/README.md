# Flex 안의 Grid 비율 열

[계획](../../../../plan/c10-3-flex-grid-columns.md) · [기준선 계약](../../0053-c10-3-4-flex-baseline.md) · [입력 HTML](../../../../tests/fixtures/css/c10/flex-grid-columns.html) · [Chrome 수치](../../../../tests/fixtures/css/references/flex-grid-columns.json)

둘째 행과 셋째 행에서 작은 H가 두 줄로 나뉜다. 둘째 행의 그림은 첫 줄에, 셋째 행의 그림은 마지막 줄에 맞는다. 다섯째 행은 두 열을 똑같이 `1fr`로 지정했지만 첫 열에서 이미지에 필요한 72px를 확보한다.

| Chrome 159 · Ahem | Android API 37 · SwiftShader | iOS 26.2 시뮬레이터 · Metal |
| --- | --- | --- |
| ![Chrome의 여섯 가지 열 조합](chrome.png) | ![Android의 비율 열과 글자](android.png) | ![iOS의 비율 열과 글자](ios.png) |

## 비교 결과

Chrome을 360 × 650 CSS px, DPR 1로 열어 PNG 디코드와 Ahem 로딩이 끝난 뒤 Grid의 너비를 128 → 224 → 128px로 바꿨다. 다음은 `getBoundingClientRect()`로 측정한 두 번째 칸의 너비와 기준선이다. 단위는 CSS px이고 기준선은 문서 상단부터 잰다.

| 열 지정 | Grid 128px | Grid 224px | 첫 줄과 마지막 줄의 기준선 변화 |
| --- | ---: | ---: | --- |
| 1fr 2fr | 80 | 144 | 54 유지 |
| 96px 1fr | 24 | 120 | 164와 188에서 164 한 줄로 합쳐짐 |
| 75% 1fr | 24 | 48 | 274와 298 유지 |
| 1fr 25% | 32 | 56 | 394 유지 |
| 1fr 1fr | 48 | 108 | 466 유지 |
| 40% 32% | 40.953125 | 71.671875 | 558 유지 |

Rust에서는 너비별로 문서를 새로 만들어 보이는 요소 32개의 사각형과 12개 문단의 양 끝을 대조했다. 사각형의 허용 차이는 1/64 CSS px다. 이 여섯 행의 기준선은 정확히 일치했다. 다음 블록은 602px에서 시작했다. 같은 런타임에서 스타일을 바꾸는 경우의 캐시 무효화는 포함하지 않았다.

## 넘침과 최소 크기

- 추가 사례 52개는 `edgeCases[].scene`의 `@png`를 첫 번째 이미지의 주소로 바꿔 본문에 넣었다. 두 열을 차지하는 셀, 빈 셀, 0fr, 합이 1fr 미만인 열, 백분율 합이 100%를 넘는 열, 글자와 이미지의 자동 최소 크기, Flex가 Grid의 너비를 360px에서 248px로 줄이는 경우를 포함한다.
- 좁은 열에서 0 크기 인라인 표식이 줄바꿈을 바꾸는 사례를 발견해 보조 사례에는 표식을 넣지 않았다. Ahem의 H를 `Range.getClientRects()`로 읽고 첫 줄과 마지막 줄의 상단에 글꼴 크기의 80%를 더했다. 기본 여섯 행에서 이 방법과 배치를 바꾸지 않은 표식의 결과가 두 너비 모두 일치했다.
- `0% 1fr`의 첫 칸에서 글자에 연결할 상자가 사라져 `root_html_default_render_owner_box_missing`이 발생했다. 문단이 있는 상자를 그리기 목록에 유지해 글자가 밖으로 그려지도록 고쳤다. 이때 상자 자체의 가로 터치 영역은 여전히 0이다. 일반 블록에서는 `overflow:hidden`의 잘림도 보존한다. Grid 항목의 `overflow:hidden`은 기존대로 거부한다.
- 기존에 거부했던 두 열 조합 `1fr 40px`와 `1fr 28px`를 새 비교 입력에 포함했다. 높이가 정해지지 않은 비율 행과 Flex 밖 Grid에서 정렬이 허용되지 않는지도 확인했다.


## 넓은 화면과 너비가 0인 셀

[확장 HTML](../../../../tests/fixtures/css/c10/flex-grid-columns-wide.html)에서는 Grid를 224px로 넓히고 마지막에 `0% 1fr`과 간격 40px를 적용한 행을 추가했다. [Chrome 좌표](wide/chrome.json)는 360 × 780 CSS px, DPR 1에서 수집했다. 앞 여섯 행의 좌표는 원래 예제를 224px로 넓힌 결과와 같다.

| Chrome 159 · Ahem | Android API 37 · SwiftShader | iOS 26.2 시뮬레이터 · Metal |
| --- | --- | --- |
| ![Chrome의 넓은 열과 넘치는 글자](wide/chrome.png) | ![Android의 넓은 열과 넘치는 글자](wide/android.png) | ![iOS의 넓은 열과 넘치는 글자](wide/ios.png) |

- 셋째 행의 둘째 열은 세 환경에서 모두 48 CSS px다. Ahem의 `H H`는 60px가 필요해 두 줄이다. Android와 iOS의 시스템 글꼴은 한 줄에 두 글자가 들어갔다. 캡처에서 글자 수와 줄 수를 따로 확인했다.
- 일곱째 행 첫 칸의 너비는 0이다. 칸 밖으로 H가 두 줄 보이고 마지막 H의 하단이 옆의 작은 H와 큰 H에 맞았다. 화면 위에서 잰 하단 경계는 Android 1,908px, iOS 2,208px였다. 두 줄의 간격은 각각 63px와 72px로 모두 24 CSS px다.

## 모바일 측정

| 기기와 화면 | 실행 기록 | PNG와 정렬 대상 H의 하단 차이 최댓값 | PNG 내부 RGB 채널 차이 최댓값 |
| --- | --- | ---: | ---: |
| Android API 37 ARM64 AVD · 1080 × 2400 · 2.625배 | [128px](android.json) · [224px](wide/android.json) | 1 물리 px | 0 |
| iPhone 17 Pro iOS 26.2 시뮬레이터 · 1206 × 2622 · 3배 | [128px](ios.json) · [224px](wide/ios.json) | 0 물리 px | 0 |

두 너비에서 이미지와 큰 H의 하단을 비교했다. 2~6행은 정렬에 참여한 작은 H도 함께 비교했다. Android의 4행에서만 작은 H가 그림보다 물리 1px 아래에 있었다. 글자 칸의 양 끝은 Chrome 좌표에 화면 배율을 곱한 값에서 물리 1px 이내였다. 그림의 색은 화면마다 26개 위치에서 비교했다.

기본 앱의 HTML 경로로 실행했다. 두 플랫폼 모두 기본 입력은 상자 35개, PNG 6개, 문단 13개를 그렸다. 넓은 입력은 상자 40개, PNG 6개, 문단 16개를 그렸다. Android는 ANGLE과 SwiftShader를 사용했다. 두 플랫폼 모두 실기기 성능은 측정하지 않았다.

## 다시 확인하기

```sh
cargo test --locked -p spinon-runtime --lib grid_columns
node --test tools/css-reference/flex-grid-columns.test.mjs
```

[화면 검사](../../../../tools/css-reference/flex-grid-columns.test.mjs)와 [공통 검사](../../../../tools/css-reference/flex-grid-png-checks.mjs)는 저장한 PNG와 실행 기록을 읽는다. 화면을 새로 수집할 때는 검증용 복사본의 `examples/bootstrap/index.html`에 각 HTML을 넣어 앱을 다시 빌드한다. 추가 52개 사례는 Chrome과 Rust에서만 비교했다.

검증 뒤 기본 HTML로 Android 디버그 APK와 iOS 시뮬레이터 앱을 다시 빌드했다. 두 앱의 HTML이 원본과 일치했다. Android `libspinon_bootstrap.so`와 iOS `SpinonBootstrap`에 두 검증 HTML, 고유한 열 선언과 Ahem 파일 바이트가 없었다. Rust 런타임 테스트 실행 파일에서는 기본 검증 HTML, 열 선언과 글꼴을 모두 찾았다.
