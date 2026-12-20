# Grid 안의 이미지 백분율 크기 비교

[계획](../../../../plan/c14-5-grid-image-percent.md) · [계약 0081](../../0081-c04-12-root-html-default-runtime.md#grid-안의-이미지-백분율-크기) · [공통 HTML](../../../../tests/fixtures/css/c14/grid-image-percent.html) · [V8 속성 변경](../../../../tests/fixtures/css/c14/grid-image-percent-update.js) · [Chrome 좌표](../../../../tests/fixtures/css/references/grid-image-percent.json) · [화면 검사](../../../../tools/css-reference/grid-image-percent.test.mjs)

첫 열을 120px에서 144px로 늘리고 첫 이미지의 너비를 50%에서 75%로 바꿨다. 첫 이미지는 원본 24 × 16px의 비율을 유지하면서 60 × 40px에서 108 × 72px로 커졌다. 같은 행의 다음 두 이미지는 24px씩 오른쪽으로 이동했다. 마지막 열이 좁아져 세 번째 이미지의 너비는 66px에서 48px로 줄었다. 행 높이가 80px로 고정돼 있어 뒤쪽 행과 맨 아래 막대의 위치는 그대로였다.

| 첫 이미지 | Chrome 159 | Android API 37 ARM64 에뮬레이터 | iPhone 17 Pro, iOS 26.2 시뮬레이터 |
| --- | --- | --- | --- |
| 120px의 50% | [화면](chrome-initial.png) | [화면](initial/android.png) · [기록](initial/android.json) | [화면](initial/ios.png) · [기록](initial/ios.json) |
| 144px의 75% | [화면](chrome-changed.png) | [화면](changed/android.png) · [기록](changed/android.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교 조건

- Chrome에서 뷰포트를 360 × 780 CSS px, DPR 1로 맞추고 디코드가 끝난 뒤 문서 순서대로 `div`와 `img` 35개의 위치와 크기를 기록했다. 원래 속성으로 되돌린 화면도 처음과 일치했다. Rust에서는 초기, 변경, 복원 입력을 각각 새 세션에서 검사했다.
- 모바일에서는 같은 HTML을 예제 앱의 `index.html`로 사용했다. 초기 상태에서는 기본 [시작 스크립트](../../../../examples/bootstrap/root-app.js)를 사용했다. 변경 상태에서는 그 뒤에 개행 하나와 V8 속성 변경 스크립트를 붙였다. 각 상태는 별도 실행에서 앱이 그린 최종 화면이다. 입력, 스크립트, 번들, 설치 파일과 캡처의 SHA-256을 실행 기록에 담았다.
- 두 플랫폼 모두 초기 실행에서 문서와 렌더 트리의 리비전은 2였고 변경 실행에서 4였다. 상자 36개와 텍스트 1개를 표시했다. 이미지 20개 중 한 축의 크기가 0인 2개는 배경이 그대로 보이고 나머지 18개는 네 변과 네 가지 색을 확인했다. 테두리와 안쪽 여백이 있는 행은 그림의 실제 영역도 따로 비교했다.

| 환경 | 배율 | 콘텐츠 시작 y | 마지막 막대 위쪽 y(물리 px) |
| --- | ---: | ---: | ---: |
| Chrome | 1 | 0 | 660 |
| Android GL, ANGLE 및 SwiftShader | 2.625 | 128 | 1,860 |
| iOS Metal | 3 | 186 | 2,166 |

기기마다 뷰포트 폭이 달라 너비가 고정된 행 안에서 비교했다. 화면 좌표에는 배율과 원점을 적용해 물리 1px 이내, 단색은 RGB 채널별 2 이내를 허용했다. 앱 화면에 표시된 픽셀을 비교했다. 실기기 성능, 중간 프레임, 글꼴 모양과 GPU 표면 자체의 데이터는 측정하지 않았다.

## 추가 입력과 실패 경로

[렌더링 테스트](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/grid_image_percent.rs)는 Chrome에서 측정한 추가 입력 413개를 Rust에서 검사한다. 이 입력은 모바일에서 각각 실행하지 않았다. 각 요소의 위치와 크기는 1/64 CSS px 이내로, 원본 그림의 크기와 그리기 여부는 정확히 비교했다. 이미지 중앙 543곳은 Chrome의 `elementFromPoint` 결과와 렌더 트리의 포인터 대상을 대조했다.

- 첫 구현은 높이가 미정인 행에서 이미지의 백분율을 해석하지 못했다. 내재 크기를 측정할 때와 영역을 확정한 뒤의 계산을 분리했다. 한 축을 지정한 이미지와 자동 배치 이미지가 섞인 경우도 확인했다.
- 소수점이 있는 트랙에서는 반대 축으로 비율을 전달하는 과정에서 오차가 누적됐다. 예를 들어 높이 83.86667px가 Chrome의 83.84375px와 달랐다. 백분율을 계산하고 원본 비율을 적용하는 두 단계에서 1/64 CSS px 정밀도를 맞췄다.
- 손상된 PNG, 외부 주소, `loading`, `srcset`, Flex 밖의 Grid, 유한 범위를 벗어난 크기와 일반 블록 셀을 각각 거부하고 불완전한 결과가 없음을 확인했다. `display:none`인 이미지도 검사했다.
- 촬영 후 양쪽 예제 앱을 원래 입력으로 다시 빌드해 설치하고 상자 3개가 표시되는지 확인했다. 기본 앱에서 비교에 쓴 HTML, 좌표 파일과 변경 스크립트를 검사했다.

다음 명령으로 저장된 좌표와 화면을 다시 검사할 수 있다. 새 화면을 촬영하려면 위 두 입력으로 앱을 각각 실행해야 한다.

```sh
cargo test --locked -p spinon-runtime --lib -- grid_image_percent grid_png
node --test tools/css-reference/grid-image-percent.test.mjs
```
