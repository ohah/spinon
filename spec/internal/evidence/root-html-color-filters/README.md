# C23.3 · 요소와 자손의 색상 필터

2026-12-27에 [같은 문서](../../../../tests/fixtures/css/c23/root-html-color-filters.html)를 Chrome 159와 두 모바일 앱에서 열었다. [변경 스크립트](../../../../tests/fixtures/css/c23/root-html-color-filters-update.js)는 V8에서 본문의 클래스를 바꾼다. 바탕과 자식의 색, 마지막 견본의 회전 방향이 달라진다.

| 실행 환경 | 처음 | 변경 후 | Chrome과의 RGB 채널 최대 차이 |
| --- | --- | --- | --- |
| Android API 37 ARM64 에뮬레이터, GL과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) | 1 |
| iPhone 17 Pro iOS 26.2 시뮬레이터, Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) | 1 |

## 비교 방법

- [계획](../../../../plan/c23-3-root-html-color-filters.md)에 따라 견본 15개에서 각각 바탕 두 곳과 자식 한 곳을 잰다. [Chrome 기준](../../../../tests/fixtures/css/references/root-html-color-filters.json)의 각 항목은 CSS 좌표, 입력 대상의 요소 이름과 RGB다. 처음과 변경 후를 합해 플랫폼당 90점이다. 각 채널의 허용 차이는 3이다.
- Rust에서는 문서와 클래스 변경을 반영한 문서로 각각 장면을 만들고, 두 장면에서 38개 상자의 위치와 크기가 같은지 확인한다. 그리기 명령을 순서대로 합성한 색과 실제 입력 대상이 각 지점의 Chrome 기준과 일치하는지 검사한다. WGPU 검사에서는 두 함수의 순서를 바꾸고, 반투명한 묶음을 겹치고, 16개 함수를 연이어 적용한 뒤 GPU의 색을 읽는다.
- 모바일은 기본 앱 입력을 위 문서로 바꾼 독립 빌드에서 확인했다. 처음은 기본 스크립트, 변경 후는 그 끝에 줄바꿈과 변경 스크립트를 더한 빌드다. 설치된 APK 또는 실행 파일, HTML, 스크립트 원본과 번들, 화면의 SHA-256을 기록했다. 두 환경 모두 문서와 그리기 트리의 버전은 2에서 3으로 바뀌었고 상자 38개, 글 1개가 표시됐다. CSS 좌표에 기기 배율을 곱하고 화면 위쪽 여백을 더해 PNG를 읽었다.
- 페이지로 번진 빨간 배경은 `body`에 반전을 적용해도 빨간색이고, `html`에 적용하면 청록색이다. 본문 안과 바깥을 모두 대조해 같은 색을 본문에 한 번 더 칠하던 문제를 잡았다.
- 글자와 곡선 가장자리는 색 비교에서 제외했다. 입력 대상은 Chrome과 Rust에서 확인했다. 모바일 실기기 및 터치 입력은 이 검사에 포함하지 않았다.

## 다시 검사하기

저장소 루트에서 다음 명령을 실행한다. 첫 명령에는 Chrome 159와 `agent-browser`가 필요하다. 두 번째 명령은 저장한 화면을 읽는다.

```sh
node tools/css-reference/verify-root-html-color-filters.mjs
node --test tools/css-reference/root-html-color-filters.test.mjs
cargo test --locked -p spinon-runtime --lib -- flex_tests::color_filters::
cargo test --locked -p spinon-render -p spinon-render-wgpu --lib -- color_filter
```

[검사 기록](checks.log) · [계약 0081](../../0081-c04-12-root-html-default-runtime.md#요소와-자손의-색상-필터)
