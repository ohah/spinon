# 기본 HTML의 Flex 배치와 화면 비교

[계획](../../../../plan/c04-12-root-html-flex.md) · [계약](../../0081-c04-12-root-html-default-runtime.md) · [같은 HTML](../../../../tests/fixtures/css/c04/root-html-flex.html) · [Chrome 측정값](../../../../tests/fixtures/css/references/root-html-flex.json)

## 비교 방법

macOS Chrome 159에서 DPR 1과 높이 320 CSS px을 고정하고 뷰포트 너비를 360 → 324 → 360으로 바꾸었다. 각 요소의 `getBoundingClientRect()`, 계산한 배경색, 지정한 점에서 `document.elementFromPoint()`가 반환하는 요소를 기록했다. 같은 너비로 돌아오면 이전과 같아야 한다. 숨긴 자식은 배치와 그리기에서 빠져야 한다.

[호스트 테스트](../../../../crates/spinon-runtime/src/session/tests/root_html_flex.rs)는 기본 HTML 세션에서 위 순서대로 환경을 바꿨다. 14개 요소 중 표시되는 13개의 위치와 크기, 배경, 지정 지점의 대상이 일치했다. 첫 줄은 360에서 항목 너비가 118·174px이고 줄바꿈 영역의 그리기 순서는 금색 → 남색 → 빨강이다. 세 번째 줄의 오른쪽에는 세로로 쌓은 두 항목이 보인다. 별도 축소 입력에서 200px 안에 간격 8px 두 개와 너비 72·67.328125·44.671875px 항목이 들어갔다. 이 입력의 소수 좌표와 너비에는 1/64 CSS px 허용치를 적용했다.

## 모바일에서 확인한 범위

검증용 빌드 디렉터리의 `examples/bootstrap/index.html`에 같은 입력을 넣고 기본 앱 경로로 시작했다. 설치한 Android APK와 iOS 실행 파일은 각각 빌드 결과와 일치했다. 양쪽 모두 문서 리비전 2, 환경 리비전 0, 세대 2에서 상자 16개, 텍스트 2개를 화면에 제출했다. 아래 원점은 기기 화면 왼쪽 위에서 콘텐츠 왼쪽 위까지의 물리 픽셀이다.

| 환경 | 콘텐츠 원점과 배율 | 뷰포트 너비 (CSS px) | 화면과 로그 |
| --- | --- | ---: | --- |
| Chrome 159 | (0, 0) × 1 | 360 | [화면](chrome.png) |
| Android API 37 ARM64 AVD · GL/SwiftShader | (0, 128) × 2.625 | 411.43 | [화면](android.png) · [기록](android.json) |
| iPhone 17 Pro · iOS 26.2 Simulator · Metal | (0, 186) × 3 | 402 | [화면](ios.png) · [기록](ios.json) |

세 화면에서 Flex 영역은 최대 너비 328px와 왼쪽 여백 16px을 사용한다. 각 모바일 화면에서 배경, 항목, 간격, 테두리의 내부 23점이 Chrome과 채널당 오차 1 이내로 일치했다. 비교 좌표를 오른쪽으로 12 CSS px 옮기면 양쪽 모두 첫 표본에서 실패한다. 문서 전체 높이는 Android가 320px, iOS가 315px이었다. 이 차이의 원인, 글꼴별 글리프 모양, 실기기 성능, 터치 이벤트 전달이나 전체 화면의 픽셀 일치는 판정하지 않았다.

## 다시 확인하기

저장소 루트에서 실행한다. 두 번째 명령은 저장된 캡처를 검사한다. 새 모바일 화면을 수집하려면 위 입력으로 기본 앱을 다시 빌드한다.

```sh
cargo test --locked -p spinon-runtime --lib root_html_flex::
node --test tools/css-reference/root-html-flex.test.mjs
```
