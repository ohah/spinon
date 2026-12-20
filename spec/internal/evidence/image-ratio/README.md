# 이미지의 CSS 비율과 자연 비율

[계약 0081](../../0081-c04-12-root-html-default-runtime.md#이미지의-css-비율과-자연-비율) · [검증 계획](../../../../plan/c14-6-image-ratio.md) · [검사 결과](checks.log)

같은 24 × 16px PNG를 여러 크기로 배치했다. [첫 그림의 스타일](../../../../tests/fixtures/css/c14/image-ratio-update.js)을 `aspect-ratio:auto 2 / 1`에서 `aspect-ratio:1 / 1`로 바꾸면 높이가 48px에서 72px로 바뀐다. 오른쪽 두 그림은 그 자리에 있고 둘째 행부터 맨 아래 막대까지 24px 내려간다.

![각 플랫폼에서 첫 그림의 비율을 바꾸기 전과 바꾼 뒤 Chrome과 비교한 화면](compare.png)

| 원본 | 초기 화면 | 변경 화면 | 실행 기록 |
| --- | --- | --- | --- |
| Chrome 159 · 2.625배 | [초기](chrome-initial-2.625.png) | [변경](chrome-changed-2.625.png) | [좌표와 해시](../../../../tests/fixtures/css/references/image-ratio.json) |
| Android API 37 ARM64 에뮬레이터 · GL/SwiftShader | [초기](initial/android.png) | [변경](changed/android.png) | [초기](initial/android.json) · [변경](changed/android.json) |
| Chrome 159 · 3배 | [초기](chrome-initial-3.png) | [변경](chrome-changed-3.png) | [좌표와 해시](../../../../tests/fixtures/css/references/image-ratio.json) |
| iPhone 17 Pro · iOS 26.2 시뮬레이터 · Metal | [초기](initial/ios.png) | [변경](changed/ios.png) | [초기](initial/ios.json) · [변경](changed/ios.json) |

## 확인한 차이

- 기준 커밋 `f27e602a8`은 이미지의 숫자 비율을 Grid 안의 직접 텍스트 조건으로 검사해 거부했다. [이미지를 구분](../../../../crates/spinon-style-to-layout/src/projection/style_values/root_html_direct_text_aspect_ratio.rs)한 뒤에도 [Grid 자식 검사](../../../../crates/spinon-layout/src/grid/flex_items.rs)가 고정 크기를 요구했다. 이미지에만 비율을 전달하고 일반 요소의 거부 동작을 유지했다.
- 가로 120px인 Flex에서 비율이 2 대 1인 이미지를 줄일 때 172 × 86px, 늘릴 때 120 × 18px가 나왔다. [Flex 분배 후 자동 축을 계산](../../../../crates/spinon-layout/src/calc_tree.rs)해 두 경우 모두 Chrome의 120 × 60px와 일치했다. Grid의 명시적 늘이기와 [기준이 미정인 백분율](../../../../crates/spinon-layout/src/calc_tree/replaced_sizing.rs)도 확인했다.
- [런타임 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/image_ratio.rs)는 29개 요소의 위치·크기, 그림 20개의 계산 비율·원본 크기·그리기 상자·터치 영역을 초기 → 변경 → 초기 입력으로 비교한다. 각 입력은 새 문서에서 계산했다. 잘못된 주소, 손상된 PNG, 일반 요소의 미지원 비율은 오류를 내고 장면을 제출하지 않는다. C14.6에서 거부하던 이미지의 최소·최대 길이와 숫자 비율 조합은 [C14.7](../image-ratio-limits/README.md)에서 지원한다.
- [추가 288개 조건](../../../../tests/fixtures/css/references/image-ratio-cases.json)은 Block, Grid, Flex 네 방향에서 각각 48개다. 줄임·늘림, 자동 크기, 백분율, 0인 축, 분수, 여백과 테두리의 조합을 포함한다. 호스트 Rust 계산과 Chrome에서 얻은 크기의 차이는 1/64 CSS px 이내이고 비율 문자열은 일치했다.

## 재현 방법

```sh
cargo test --locked -p spinon-runtime --lib -- image_ratio
node --test tools/css-reference/image-ratio.test.mjs
```

1. Chrome 159에서 [HTML](../../../../tests/fixtures/css/c14/image-ratio.html)을 360 × 780 CSS px로 연다. 각 이미지의 `decode()`와 두 번의 프레임 콜백 뒤에 `body div, body img`를 문서 순으로 순회한다. `getBoundingClientRect()`, `getComputedStyle(img).aspectRatio`, `naturalWidth`와 `naturalHeight`를 수집한다. 첫 그림에 변경 코드를 적용하고 반복한다. 좌표는 1배에서, 화면은 두 기기의 배율에서 저장했다.
2. 추가 조건은 같은 문서의 첫 그림을 원본으로 쓴다. `.row` 안에 120 × 96px 컨테이너를 만들고 `size`와 `aspect-ratio`를 적용한 그림 하나를 넣는다. Flex는 `align-items:flex-start`, Grid는 120 × 96px 한 칸이다. 디코드 후 각 그림의 테두리 상자 크기와 계산 비율을 수집한다.
3. 별도 빌드용 소스의 `examples/bootstrap/index.html`을 위 HTML로 교체한다. 초기 상태는 원래 `root-app.js`를 사용하고 변경 상태는 파일 끝에 줄바꿈 하나와 변경 코드를 붙인다. 각각 `SPINON_ENABLE_C04_RUNTIME_GPU=1`로 Android와 iOS 시뮬레이터 앱을 순차 빌드하고 설치한 실행 파일과 번들을 대조한다. 각 앱을 새로 시작해 V8에서 코드를 실행한 뒤 화면 제출 로그와 캡처를 저장한다. 두 상태 모두 상자 32개와 이미지 20개를 제출했다. 변경 상태에서 문서와 렌더 트리의 리비전은 2에서 3으로 바뀌었다.
4. [화면 검사](../../../../tools/css-reference/image-ratio.test.mjs)는 원본에서 Android 상단 128px, iOS 상단 186px를 제외한다. 각 그림과 하단 막대의 경계를 CSS 좌표 및 같은 배율의 Chrome 화면과 대조한다. 경계 오차는 1물리 픽셀 이내, 네 사분면 안쪽 표본과 지정색의 RGB 채널별 차이는 2 이내다. 2.625배에서 테두리 4px는 10.5물리 픽셀이라 안쪽 경계에 혼합색이 생긴다. 테두리의 양쪽 선과 그림의 경계를 따로 잰다.
5. 원래 두 파일을 복원하고 기본 앱을 다시 빌드해 양쪽에서 상자 3개가 표시되는 것을 확인했다. APK와 iOS 번들에 원래 HTML과 JS가 들어 있고 Android 공유 라이브러리와 iOS 실행 파일에 검증용 HTML·기준 JSON·테스트 함수가 없었다. 런타임 테스트 실행 파일에서는 세 항목을 찾았다.

노드별 위치와 색 표본을 검사했다. 글꼴과 전체 화면의 픽셀 일치, 실기기 GPU, 연속 프레임 중 변경, 이미지 로딩 전 동작은 측정 범위에 포함하지 않는다. 288개 조건은 Chrome과 호스트 Rust에서 실행했다. 모바일 화면에는 공통 입력의 그림 20개를 사용했다.
