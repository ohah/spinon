# Flex 항목 안의 Grid 기준선

[계획](../../../../plan/c10-3-flex-grid-baseline.md) · [내부 계약 0053](../../0053-c10-3-4-flex-baseline.md) · [입력 HTML](../../../../tests/fixtures/css/c10/flex-grid-baseline.html) · [Chrome 수치](../../../../tests/fixtures/css/references/flex-grid-baseline.json)

왼쪽의 작은 H 중 하나와 오른쪽의 큰 H가 같은 기준선에 놓인다. 위에서 세 번째와 네 번째 줄은 같은 셀을 같은 순서로 선언했다. 두 줄의 차이는 바깥 Flex의 `align-items`뿐이다. 오른쪽 셀을 먼저 선언해도 첫 기준선은 왼쪽 셀, 마지막 기준선은 오른쪽 셀에서 가져온다.

| Chrome 159 · Ahem | Android API 37 · SwiftShader | iOS 26.2 시뮬레이터 · Metal |
| --- | --- | --- |
| ![고정 글꼴로 그린 여섯 행](chrome.png) | ![Android의 Grid와 큰 글자](android.png) | ![iOS의 Grid와 큰 글자](ios.png) |

## 수치 비교

Chrome에서 360 × 650 CSS px, DPR 1로 열고 Ahem을 불러왔다. 글자 옆에 크기가 0인 인라인 블록을 두고 기준선을 읽은 뒤 제거했다. 표식 전후에 요소의 사각형이 같고, 첫 열 너비를 28 → 72 → 28px로 되돌린 뒤 처음과 끝의 측정값도 같았다. Rust는 너비별로 새 세션에서 같은 HTML과 글꼴을 사용했다. 보이는 요소 31개의 좌표와 크기, 17개 문단의 첫 글자와 끝 글자 기준선이 두 너비에서 모두 일치했다. 너비를 바꿀 때 같은 세션의 캐시가 무효화되는지 확인하는 실험은 아니다.

| 행 | 기준선을 가져오는 위치 | 첫 열 28px | 첫 열 72px |
| --- | --- | ---: | ---: |
| 1 | 자동 배치한 첫 셀의 첫 줄 | 52 | 52 |
| 2 | 안쪽 여백과 테두리가 있는 블록을 거친 마지막 셀 | 226 | 226 |
| 3 | 역순으로 선언한 두 셀 중 왼쪽 | 294 | 294 |
| 4 | 같은 두 셀 중 오른쪽 | 376 | 376 |
| 5 | 앞뒤가 빈 Grid의 가운데 행 | 454 | 454 |
| 6 | 한 셀 안의 마지막 줄 | 538 | 532 |
| 다음 블록 | 위쪽 가장자리 | 562 | 578 |

값은 문서 위에서부터 잰 CSS px이다. 마지막 행은 첫 열이 넓어지면 두 줄이 한 줄로 줄어든다. 이때 큰 H의 하단과 Grid의 하단이 각각 행 높이에 미치는 영향도 달라진다.

추가로 Chrome에서 Grid 위쪽부터 큰 글자의 첫 정렬·끝 정렬 기준선까지 잰 거리는 두 행을 차지하는 셀에서 18·18px, 같은 셀에 겹친 두 항목에서 18·24px, 내용이 없는 두 셀에서 52·94px였다. 항목이 없거나 모두 숨기면 94·94px다. 첫 셀 위 여백 8px과 오른쪽 셀을 함께 두면 26·18px, 아래 여백 8px만 적용한 한 셀은 18·18px다. Rust 테스트는 이 입력과 함께 음수·백분율·가로 여백, 안쪽 여백, Flex 바깥의 여백, 행 크기, 자동 너비와 암시적 행의 실패 원인을 확인한다.

## 모바일 화면

기본 진입점인 `index.html`을 통해 첫 열 28px 입력을 열었다. Android는 설치된 APK의 해시, iOS는 설치한 실행 파일과 HTML을 빌드 결과와 대조했다. 두 앱 모두 같은 문서 세대에서 상자 34개, 텍스트 18개와 글리프 그리기 18건을 기록했다. [Android 실행 기록](android.json)과 [iOS 실행 기록](ios.json)에 화면 크기, 렌더러, 입력과 캡처의 해시를 남겼다.

| 환경 | 캡처 크기 | 선택한 작은 H와 큰 H의 아래쪽 차이, 1~6행 순서 |
| --- | --- | --- |
| Android API 37 ARM64 에뮬레이터, GL·SwiftShader | 1080 × 2400 | 0, 1, 0, 1, 0, 0 물리 px |
| iPhone 17 Pro, iOS 26.2 시뮬레이터, Metal | 1206 × 2622 | 0, 0, 0, 0, 0, 0 물리 px |

스크린샷에서 검은 글자 영역의 아래쪽을 비교했다. 여러 줄이 있는 행에서는 선택하지 않은 모든 후보가 큰 H의 아래쪽에서 4 CSS px 이상 떨어져 있었다. 이 비교는 시스템 글꼴로 그린 화면의 상대 정렬을 확인한다. 엔진이 계산한 기준선의 절대 좌표는 위의 Ahem 비교에서 확인했다.

## 다시 확인하기

```sh
cargo test --locked -p spinon-layout --lib flex_block::
cargo test --locked -p spinon-runtime --lib grid_flex_baselines
node --test tools/css-reference/flex-grid-baseline.test.mjs
```

[화면 검사](../../../../tools/css-reference/flex-grid-baseline.test.mjs)는 저장된 화면과 실행 기록을 읽는다. 새로 수집할 때는 검증용 복사본의 `examples/bootstrap/index.html`에만 입력 HTML을 넣고 기본 앱을 빌드한다. 캡처와 비교용 글꼴은 제품 입력에 추가하지 않는다. 실기기 성능, 하드웨어 GPU 간 차이, 모든 Grid 트랙과 기준선 정렬을 검증한 결과로 확대하지 않는다.

검증 뒤 기본 HTML을 복구하고 Android 디버그 APK와 iOS 시뮬레이터 앱을 다시 빌드했다. 두 앱의 HTML은 원본과 같았다. Android의 `libspinon_bootstrap.so`와 iOS의 `SpinonBootstrap`에서 이 HTML, 고유한 고정 트랙 선언과 Ahem 파일 바이트가 검출되지 않았다. 같은 검사로 Rust 런타임 테스트 실행 파일에서는 세 항목을 모두 확인했다.
