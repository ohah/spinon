# 반투명 PNG의 자동 보간

[계획](../../../../plan/c18-8-alpha-interpolation.md) · [계약 0066](../../0066-c18-3-object-fit-position.md#반투명-png의-자동-보간) · [원본 HTML](../../../../tests/fixtures/css/c18/image-sampling.html) · [원본 교체](../../../../tests/fixtures/css/c18/alpha-interpolation-update.js) · [GPU 검사](../../../../crates/spinon-render-wgpu/tests/image_interpolation.rs) · [화면 검사](../../../../tools/css-reference/image-interpolation.test.mjs) · [실행 기록](checks.log)

![수정 전과 수정 후 및 같은 배율의 Chrome 화면에서 반투명 PNG를 비교한 결과](compare.png)

원본의 완전히 투명한 부분에 저장된 남색이 주위에 번져 가장자리가 어두웠다. [셰이더](../../../../crates/spinon-render-wgpu/src/renderer/image.wgsl)에서 이웃 네 픽셀의 알파를 각각 색에 먼저 곱하도록 바꿨다. 합성할 때 알파가 두 번 적용되지 않도록 보간한 알파로 나눠 기존 출력 경로에 전달한다. 반올림한 알파가 0이면 투명한 검정을 출력한다.

## Chrome과 같은 좌표에서 측정한 차이

[기준 커밋의 측정](../image-sampling/README.md#자동-보간에서-남은-차이)과 같은 HTML에서 넷째 줄 오른쪽의 8 × 8px PNG를 80 × 80 CSS px로 확대했다. RGB 채널 차이가 하나라도 2를 넘는 점을 집계했다. 비교표의 수치는 확대본을 만들기 전에 전체 화면 원본에서 측정했다.

| 환경 | 비교 픽셀 | 수정 전 초과 | 수정 후 초과 | 채널 최대 차이 |
| --- | ---: | ---: | ---: | ---: |
| Android API 37 ARM64 에뮬레이터 · Gl · SwiftShader | 43,264 | 38,127 | 0 | 52 → 2 |
| iPhone 17 Pro · iOS 26.2 시뮬레이터 · Metal | 56,644 | 49,954 | 0 | 52 → 1 |

| 환경 | Chrome 159 | 수정 전 | 수정 후 | 투명 픽셀의 RGB를 교체한 뒤 |
| --- | --- | --- | --- | --- |
| Android | [2.625배](../image-sampling/chrome-2.625.png) | [화면](../image-sampling/initial/android.png) | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iOS | [3배](../image-sampling/chrome-3.png) | [화면](../image-sampling/initial/ios.png) | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

- 그림 원점은 (232, 360) CSS px이다. Android의 화면 위쪽 128물리 픽셀과 iOS의 186물리 픽셀을 더해 맞췄다. 이전에 고정한 내부 표본을 그대로 사용했다. 실제 PNG 픽셀을 각각 배경색 `#f8f8f8` 위에 먼저 합성하고 네 결과를 보간한 독립 계산과도 대조했다. 수정 후 두 플랫폼 모두 이 계산과의 최대 채널 차이는 1이다.
- Chrome에서 두 배율로 다시 열어 대상 영역이 고정 원본과 일치하는지 확인했다. 3배에서 다른 줄의 최근접 샘플링 경계에 해당하는 둘째 줄 922픽셀은 재실행 결과가 달랐다. 넷째 줄의 비교 영역에는 차이가 없었다.
- 임시 모바일 빌드에는 공통 HTML과 기본 `root-app.js`를 사용했다. 변경 빌드에는 스크립트 뒤에 줄바꿈과 원본 교체 코드를 추가했다. V8이 투명한 16픽셀의 RGB만 남색에서 자홍색으로 바꾼 PNG를 지정한다. 두 PNG를 별도로 디코드해 해당 픽셀만 달라졌음을 검증했다. 두 플랫폼에서 문서와 렌더 트리 리비전은 2에서 3으로 바뀌고 18개 그림이 모두 표시됐다.
- 변경 전후 앱의 원점에서 가로 340, 세로 694 CSS px 영역에 다른 픽셀이 없었다. 셰이더 수정 전후에도 이 영역에서 대상 그림을 제외한 픽셀의 채널 차이는 모두 2 이하였다. 시스템 표시와 대체 글꼴 영역은 비교에서 제외했다.

## 재현과 검사 범위

```sh
cargo test --locked -p spinon-render-wgpu --test image_interpolation -- --test-threads=1
node --test tools/css-reference/image-interpolation.test.mjs
```

- 첫 명령은 macOS의 wgpu에서 실제로 그려 읽는다. 2 × 2 RGBA 원본 여섯 가지를 밝고 어두운 배경에 각각 1 × 1, 2 × 2, 17 × 17로 그려 모든 픽셀을 확인했다. 최근접 두 방식도 8 × 8로 검사했다. 수정 전에는 1 × 1 축소에서 RGB (176, 168, 146)가 예상 (194, 191, 171)과 달랐다.
- 두 번째 명령은 저장된 원본을 검사한다. 리비전, 그리기 수, 원본 데이터, 알파를 바꾼 복사본은 거부했다. 수정 전 캡처를 다시 넣고 파일 해시까지 고친 복사본도 거부했다.
- wgpu 전체 대상 59개와 관련 이미지·렌더·런타임 검사 54개가 통과했다. Flex 및 이미지 관련 Node 검사 119개, Rust 서식 검사, 워크스페이스 Clippy와 C11.4 전용 기능을 켠 런타임 컴파일도 통과했다. 두 기본 앱의 HTML·스크립트를 복원하고 상자 3개를 표시했다. 기본 산출물에서 테스트 HTML·기준 JSON·교체용 데이터 URL·GPU 검사 함수가 검출되지 않았다.
- 실기기와 다른 색 공간, 투명한 최종 표면은 검증 범위에서 제외했다. Android SDK 37.2에 대한 Gradle 플러그인 경고와 Xcode의 Metal 레이어 중복 기호 및 V8 디버그 맵 경고는 남았다. 잘린 그림의 가장자리 색은 [C18.9의 후속 측정](../image-crop/README.md)에서 확인했다.
