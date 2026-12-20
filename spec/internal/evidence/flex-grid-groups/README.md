# Flex 안의 Grid 셀 기준선 정렬

[계획](../../../../plan/c10-3-flex-grid-groups.md) · [내부 계약 0053](../../0053-c10-3-4-flex-baseline.md) · [입력 HTML](../../../../tests/fixtures/css/c10/flex-grid-groups.html) · [Chrome 수치](../../../../tests/fixtures/css/references/flex-grid-groups.json)

첫째 행에서는 왼쪽 셀의 첫 H가, 둘째 행에서는 마지막 H가 가운데 글자 및 오른쪽 큰 글자와 나란히 놓인다. 셋째와 넷째 행에서 정렬에 참여하는 셀은 하나뿐이다. 다섯째 행에는 위 여백이 있다. 여섯째 행은 한 Grid 안에서 위쪽 두 셀의 마지막 줄과 아래쪽 두 셀의 첫 줄을 독립적으로 맞춘다.

| Chrome 159 · Ahem | Android API 37 · SwiftShader | iOS 26.2 시뮬레이터 · Metal |
| --- | --- | --- |
| ![고정 글꼴에서 맞춘 여섯 행](chrome.png) | ![Android의 셀과 바깥 글자](android.png) | ![iOS의 셀과 바깥 글자](ios.png) |

## 수치 비교

Chrome에서 360 × 650 CSS px, DPR 1로 열고 Ahem을 불러왔다. 글자 양옆에 크기가 0인 인라인 블록을 넣어 기준선을 측정했다. 표식 전후의 사각형과 첫 열을 28 → 72 → 28px로 되돌린 결과가 같았다. Rust에서는 각 너비마다 새 세션으로 기본 HTML 렌더링 경로를 거쳤다. 두 너비 모두 33개 요소의 사각형과 20개 문단의 첫 글자와 끝 글자 기준선이 일치했다. 같은 세션에서 변경을 반복할 때의 캐시 무효화는 측정하지 않았다.

| 행 | 큰 H의 기준선, 문서 상단부터 CSS px | 확인한 위치 |
| --- | ---: | --- |
| 1 | 52 | 두 셀의 첫 줄 |
| 2 | 152 | 두 셀의 마지막 줄 |
| 3 | 212 | 오른쪽 셀만 참여, 왼쪽은 206 |
| 4 | 318 | 왼쪽 셀만 참여, 오른쪽은 286 |
| 5 | 378 | 위 여백 10px인 왼쪽 셀과 오른쪽 셀 |
| 6 | 514 | 아래쪽 두 셀, 위쪽 그룹은 470 |

첫 열이 넓어지면 2행 왼쪽 문단의 첫 줄은 128px에서 152px로 내려가고 마지막 줄은 152px에 유지된다. 다음 블록은 두 너비 모두 546px에서 시작한다.

보조 사례는 HTML의 `body` 내용을 `edgeCases[].scene`으로 바꿔 같은 글꼴에서 측정했다. `ys`에는 행, Grid, 두 셀, 큰 글자 순으로 세로 위치와 높이가 들어 있다. 바깥 행의 정렬을 해제하는 경우, 두 행에 걸친 셀, 빈 셀, 고정 높이, 여백, 줄 넘침과 정렬 제외를 포함해 50개 입력을 비교했다.

## 모바일 화면

[Android 기록](android.json)과 [iOS 기록](ios.json)에 설치한 파일과 캡처의 해시, 렌더러, 화면 크기를 남겼다. 두 환경 모두 기본 HTML에서 박스 36개와 텍스트 21개를 그렸다. 시스템 글꼴 H의 어두운 부분에서 아래쪽 끝을 측정했다.

| 환경 | 캡처 크기 | 큰 H와 선택한 셀의 최대 차이, 1~6행 순서 |
| --- | --- | --- |
| Android API 37 ARM64 에뮬레이터, GL·SwiftShader | 1080 × 2400 | 0, 1, 0, 0, 1, 1 물리 px |
| iPhone 17 Pro, iOS 26.2 시뮬레이터, Metal | 1206 × 2622 | 0, 0, 0, 0, 0, 0 물리 px |

정렬 대상이 아닌 나머지 줄은 큰 H와 4 CSS px 이상 떨어져 있었다. 여섯째 행 위쪽 두 셀끼리의 차이도 두 환경 모두 0px였다. 모바일에서는 여섯 행의 상대 정렬을 확인했고 보조 입력 50개는 호스트에서 비교했다.

## 다시 확인하기

```sh
cargo test --locked -p spinon-layout --lib flex_block::
cargo test --locked -p spinon-runtime --lib grid_groups
node --test tools/css-reference/flex-grid-groups.test.mjs
```

[화면 검사](../../../../tools/css-reference/flex-grid-groups.test.mjs)는 저장된 화면과 실행 기록을 읽는다. 새로 수집할 때는 검증용 복사본의 `examples/bootstrap/index.html`에만 입력 HTML을 넣고 기본 앱을 빌드한다. 캡처와 비교용 글꼴은 제품 입력에 추가하지 않는다. 실기기 성능, 하드웨어 GPU 간 차이, 모든 Grid 트랙과 기준선 정렬을 검증한 결과로 확대하지 않는다.

검증 뒤 기본 HTML을 복구하고 Android 디버그 APK와 iOS 시뮬레이터 앱을 다시 빌드했다. 두 앱의 HTML은 원본과 같았다. Android의 `libspinon_bootstrap.so`와 iOS의 `SpinonBootstrap`에서 이 HTML, 고유한 고정 트랙 선언과 Ahem 파일 바이트가 검출되지 않았다. 같은 검사로 Rust 런타임 테스트 실행 파일에서는 세 항목을 모두 확인했다.
