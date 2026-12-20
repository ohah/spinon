# 잘린 PNG의 자동 보간

[계획](../../../../plan/c18-9-image-crop.md) · [계약 0066](../../0066-c18-3-object-fit-position.md#잘린-png의-자동-보간) · [HTML](../../../../tests/fixtures/css/c18/image-sampling.html) · [위치 변경](../../../../tests/fixtures/css/c18/image-crop-update.js) · [측정 로그](checks.log)

![Android와 iOS에서 잘린 그림의 수정 전후와 Chrome, 위치를 바꾼 뒤의 결과](compare.png)

이전에는 콘텐츠 상자가 그림의 일부분을 잘라도 보간할 때는 원본 전체를 사용했다. 화면에서 그림의 왼쪽과 위쪽이 흐려진 이유다. [정점 생성](../../../../crates/spinon-render-wgpu/src/geometry/image.rs)에서 그림과 콘텐츠 상자가 겹치는 원본 범위를 구하고 [셰이더](../../../../crates/spinon-render-wgpu/src/renderer/image.wgsl)에서 이 범위의 양 끝을 원본 반 칸씩 좁혀 좌표를 제한했다. 부모가 가리는 영역은 이 계산에 넣지 않는다. 원본을 공유하는 그림도 위치에 따라 보간 좌표가 달라진다.

## 동일 배율의 Chrome 159와 대조

기준 커밋 `28b568e2e`의 [초기 화면](../alpha-interpolation/README.md)과 같은 HTML을 사용했다. 먼저 다섯째 줄 오른쪽의 PNG를 표시했다. 두 번째 빌드는 V8 초기화 코드 뒤에 위치 변경 스크립트를 추가해 같은 그림을 반대편으로 이동했다. 두 경우 모두 상자 28개, 그림 18개가 표시됐다. 문서와 렌더 트리 리비전은 각 실행에서 2와 3이었다.

콘텐츠 원점 (232, 472)에서 시작하는 80 × 56 CSS px 전체를 측정했다. 그중 72 × 48 CSS px에는 그림이 보이고 나머지에는 배경이 보인다. 같은 좌표의 RGB 채널 중 하나라도 차이가 2를 넘으면 초과로 센다. 표의 최대 차이는 초기 위치에서 측정했다.

| 환경 | 비교 픽셀 | 수정 전 초과 | 수정 후 초과 | 반대편으로 이동 후 초과 | 채널 최대 차이 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Android API 37 ARM64 에뮬레이터 · Gl · SwiftShader | 30,870 | 3,797 | 0 | 0 | 106 → 1 |
| iPhone 17 Pro · iOS 26.2 시뮬레이터 · Metal | 40,320 | 4,940 | 0 | 0 | 104 → 1 |

- [이전의 내부 표본](../image-sampling/README.md#자동-보간에서-남은-차이)에서도 Android 23,188개 중 3,459개, iOS 30,388개 중 4,553개의 초과를 재현했다. 최대 차이는 97이었다. 수정 후 두 위치 모두 초과한 점은 없었다.
- 원본 8 × 8 PNG의 RGBA를 직접 읽어 계산한 양선형 보간색과 Chrome의 최대 채널 차이는 두 배율, 두 위치에서 모두 1이었다. 위치 변경 전후 각 앱의 340 × 694 CSS px 영역에서 대상 콘텐츠 바깥 픽셀은 변하지 않았다.
- Chrome 3배율 초기 캡처를 C18.7 원본과 다시 비교하면 두 번째 줄의 `pixelated` 및 `crisp-edges` 그림에서만 922개가 달랐다. 모두 원본 픽셀 사이의 경계에 표본 중심이 정확히 걸린 지점이다. 이 표의 자동 보간 대상은 같았다. 2.625배율의 초기 캡처는 파일도 같았다.

| 환경 | Chrome 초기 / 이동 | 이전 앱 | 수정 앱 | 이동 후 앱 |
| --- | --- | --- | --- | --- |
| Android 2.625배 | [초기](initial-2.625.png) · [이동](changed-2.625.png) | [화면](../alpha-interpolation/initial/android.png) | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iOS 3배 | [초기](initial-3.png) · [이동](changed-3.png) | [화면](../alpha-interpolation/initial/ios.png) | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 좁게 보이는 그림과 부모가 가리는 그림

[대조 HTML](../../../../tests/fixtures/css/c18/image-crop-controls.html)을 160 × 120 CSS px, 1배율로 열었다. [Chrome 화면](controls.png)의 첫 그림은 80px 높이 중 19~23px만 보인다. 원본 한 칸이 화면에서 10px이므로 위쪽과 아래쪽을 각각 5px 좁히면 순서가 뒤집힌다. Chrome의 첫 열은 네 줄 모두 RGB (188, 191, 92)였다. 이는 중점 21px과 다르고 끝점에서 반 칸을 뺀 18px과 맞았다. 두 번째 그림은 부모가 왼쪽 8px, 위쪽 12px를 가렸다. 이때 보이는 부분은 원본 전체를 보간한 색과 맞았다.

## 재현과 한계

```sh
cargo test --locked -p spinon-render-wgpu --test image_crop
node --test tools/css-reference/image-crop.test.mjs
```

- [Rust 검사](../../../../crates/spinon-render-wgpu/tests/image_crop.rs)는 macOS의 wgpu로 RGBA8 UNORM에 그려 읽는다. 수정 전 첫 픽셀은 RGB (155, 99, 112)로 예상 (105, 75, 81)과 달랐다. 부모 클립을 원본 범위로 쓰거나, 좁은 구간의 우선순위를 바꾸거나, 여러 그림에 같은 범위를 적용하거나, 최근접 좌표까지 제한하면 각 검사에서 실패했다.
- [Node 검사](../../../../tools/css-reference/image-crop.test.mjs)는 저장한 화면과 [Chrome 기록](chrome.json)을 읽는다. 캡처 시 뷰포트는 360 × 780 CSS px이고 앱의 위쪽 오프셋은 Android 128, iOS 186물리 픽셀이다. 리비전, 그리기 수, 위치 변경 스크립트, Chrome 해시, 부모 클립을 바꾼 기록을 각각 거부했다. Android 수정 전 화면이나 iOS 이동 전 화면으로 바꾼 뒤 해시까지 다시 쓴 기록도 거부했다.
- wgpu 전체 대상 62개, 이미지·렌더·런타임 관련 Rust 검사 54개, Flex와 이미지 관련 Node 검사 123개가 통과했다. Rust 서식, 워크스페이스 Clippy와 C11.4 기능을 켠 런타임 컴파일도 확인했다. 기본 HTML과 스크립트를 복구한 두 앱에서 상자 3개가 표시됐다. 기본 앱에 시험용 HTML·JSON, 이동 코드, GPU 검사 함수가 포함되지 않았음을 확인했다.
- 그림 정점당 16바이트가 추가돼 사각형 하나당 정점 데이터가 96바이트 늘었다. 처리 시간과 실기기 메모리 사용량은 측정하지 않았다. 실기기, 모든 배율, 다른 색 공간과 최종 합성기의 내부 동작은 검증 범위에서 제외했다. Gradle의 SDK XML·compile SDK 37.2 경고와 Xcode의 Metal 레이어 중복 기호, V8 디버그 맵 및 AppIntents 메타데이터 경고가 남았다.
