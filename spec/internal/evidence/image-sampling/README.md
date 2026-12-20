# 기본 HTML의 이미지 샘플링

[계획](../../../../plan/c18-7-image-sampling.md) · [계약 0066](../../0066-c18-3-object-fit-position.md#기본-html의-이미지-샘플링) · [공통 HTML](../../../../tests/fixtures/css/c18/image-sampling.html) · [스타일 변경](../../../../tests/fixtures/css/c18/image-sampling-update.js) · [Chrome 계산값과 좌표](../../../../tests/fixtures/css/references/image-sampling.json) · [Rust 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/image_sampling.rs) · [화면 검사](../../../../tools/css-reference/image-sampling.test.mjs) · [검사 기록](checks.log)

왼쪽 세 화면은 초기 상태다. 오른쪽 세 화면은 첫 줄의 부모에 `image-rendering:pixelated`를 지정한 뒤다. 첫 번째 그림이 선명해지고 나머지 17개는 그대로다. 각 줄의 가운데는 `crisp-edges`, 오른쪽은 `auto`로 직접 설정했다.

![Chrome, Android, iOS에서 첫 줄의 상속된 보간 방식만 바뀌는 장면](compare.png)

| 환경 | 초기 | 변경 | 원점과 배율 |
| --- | --- | --- | --- |
| Chrome 159 | [화면](chrome-initial.png) | [화면](chrome-changed.png) | (0, 0) · 1배 |
| Android API 37 ARM64 에뮬레이터, Gl · SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) | (0, 128) · 2.625배 |
| iPhone 17 Pro, iOS 26.2 시뮬레이터, Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) | (0, 186) · 3배 |

## 확인한 동작

- 기준 커밋 `1b0006d38`에서 노드 24의 `crisp-edges`를 거부해 화면이 생성되지 않았다. 기본 HTML의 두 키워드를 기존 wgpu 최근접 샘플러에 연결했다. Stylo가 버린 잘못된 값 때문에 정상 선언까지 사라지던 경우를 고쳤다. 같은 규칙에 잘못된 `object-fit`을 넣으면 그 오류는 남는다.
- 같은 문서에서 부모의 계산값을 바꿔도 노드와 디코드 버퍼가 유지됐다. GPU 캐시 키에서는 동일한 픽셀·노드·리비전의 자동 보간과 최근접 샘플링을 구분했다. Rust의 상자 18개와 그리기 전 그림 좌표, 후속 막대 위치가 예상값과 일치했다.
- Chrome에서 원본의 디코드가 끝난 뒤 `getComputedStyle()`, `getBoundingClientRect()`, 원본 크기를 기록했다. 8 × 8px 그림을 80, 76, 72px로 확대한 경우, 48 × 48px 그림을 32px로 축소한 경우, 반투명 합성과 `cover` 잘림을 대조했다.
- 모바일에서는 임시 빌드의 `examples/bootstrap/index.html`에 공통 HTML을 넣었다. 변경 상태는 `root-app.js` 끝에 줄바꿈과 변경 스크립트를 붙여 별도로 실행했다. 두 플랫폼 모두 상자 28개, 이미지 18개, 그리기 18개와 텍스트 1개를 기록했고 문서와 렌더 트리 리비전은 초기 2, 변경 3이다.
- `node --test tools/css-reference/image-sampling.test.mjs`로 각 화면의 원본 칸과 그 위치의 합성색을 대조했다. 바깥 1물리 픽셀을 제외하고 RGB 채널별 허용 차이는 2다. 칸 경계에서 1/256물리 픽셀 이내에만 양쪽 원색을 허용했다. 각 플랫폼의 340 × 694 CSS px에서 첫 그림의 콘텐츠 상자를 제외한 영역에 변경이 없었다.

추가로 초기 화면에서 최근접 방식을 쓰는 그림 11개를 [Chrome 2.625배](chrome-2.625.png)와 [Chrome 3배](chrome-3.png)에서 같은 물리 좌표끼리 비교했다. 원본 경계 양쪽이 같은 거리일 때 색을 고르는 방향은 달랐다. 아래 차이는 모두 그런 위치에서 발생했고 두 색을 섞은 점은 없었다.

| 플랫폼 | 비교한 픽셀 | 원본 경계에서 색 선택이 다름 | 경계 밖 차이 |
| --- | ---: | ---: | ---: |
| Android | 337,172 | 2,187 | 0 |
| iOS | 442,124 | 1,583 | 0 |

## 자동 보간에서 남은 차이

아래 수치는 C18.7 당시의 화면이다. 이후 [반투명 PNG](../alpha-interpolation/README.md)와 [잘린 PNG](../image-crop/README.md)의 수정 결과를 같은 입력으로 확인했다.

아래는 기존 `auto` 대조군의 측정 결과다. [비교 코드](../../../../tools/css-reference/image-sampling.test.mjs)의 `compareAuto`에서 같은 배율로 찍은 원본 화면을 읽고 두 계산식을 검증한다. 각 계산식이 해당 화면의 RGB 채널을 2 이내로 재현해야 한다. 차이 수는 두 화면의 채널 중 하나라도 2를 초과한 픽셀 수다.

| 사례 | Android 차이 / 비교 | iOS 차이 / 비교 | 채널 최대 차이 |
| --- | ---: | ---: | ---: |
| C18.8 넷째 줄 오른쪽의 반투명 PNG | 38,127 / 43,264 | 49,954 / 56,644 | 52 |
| C18.9 다섯째 줄 오른쪽의 잘린 PNG | 3,459 / 23,188 | 4,553 / 30,388 | 97 |

- 반투명 그림에서는 Chrome 결과를 원본 색에 알파를 먼저 곱한 뒤 보간하는 식으로 재현했다. 당시 [이미지 셰이더](../../../../crates/spinon-render-wgpu/src/renderer/image.wgsl)는 RGB와 알파를 따로 보간하고 이후 배경과 합성한다. 완전히 투명한 원본의 색도 이웃 픽셀에 섞인다.
- 잘린 그림은 그림 원점에서 (8, 32)px부터 보인다. Chrome은 보이는 구간의 시작 좌표에 원본 한 칸의 절반인 5px을 더한 (13, 37)px부터 색을 읽는 식과 일치했다. 당시 셰이더는 원본 전체에서 보간했다. 차이는 잘린 왼쪽·위쪽 5 CSS px 이내에만 있었다.
- 이 결과는 고정한 입력과 빌드에 한정된다. 수정한 뒤에는 새 화면을 같은 입력으로 다시 비교해야 한다.

## 검사와 한계

리비전, 그리기 수, 갱신 스크립트, 상속 모드와 잘림 조건을 따로 바꾼 복사본들을 검사에서 거부했다. 변경 후 캡처에 초기 화면과 그 해시를 함께 넣어도 거부했다. 기본 HTML과 스크립트로 두 앱을 복구한 후 상자 3개를 다시 그렸다. APK와 iOS 앱에서 시험용 HTML, 기준 JSON과 첫 PNG 데이터 URL을 찾지 못했고 Rust 테스트 바이너리에서 HTML과 JSON을 확인했다.

관련 Rust 라이브러리 8개의 테스트 2,214개, Grid 자동 행 거부 검사 4개와 1,024단계 쌓임 그래프 검사 1개가 통과했다. 대규모 Grid 자동 행 묶음 73개 중 위 4개만 실행했다. 릴리스 전용 C05 벤치마크 2개는 실행하지 않았다. Flex와 이미지 관련 Node 검사 116개, Rust 서식과 워크스페이스 Clippy, C11.4 기능을 켠 런타임 컴파일이 통과했다. Android Gradle 플러그인의 SDK 37.2 경고와 Xcode의 Metal 레이어 중복 기호 및 V8 디버그 맵 경고가 남았다. 실기기 성능과 전체 CSS Images 적합성은 확인하지 않았다.
