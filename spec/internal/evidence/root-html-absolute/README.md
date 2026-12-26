# 기준 상자와 화면에 붙인 상자

[계획](../../../../plan/c12-7-root-html-absolute.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#기준-상자와-화면에-붙인-상자) · [검사 기록](checks.log)

배지와 설명은 사진에, 메뉴는 단추에, 위의 막대와 아래의 단추는 화면에 붙어 있다. V8 코드로 메뉴를 펼치면 아래의 글을 밀지 않고 덮는다.

![메뉴를 펼치기 전과 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| 절대 위치 상자의 픽셀 · 배율 1 | 318 | 318 |
| 같은 상자의 픽셀 · 배율 2.625 | 90 | 90 |
| 입력을 받는 요소 | 점 358,338 | 358,338 |
| 위치를 정하지 않은 상자의 자리 | 868 | 868 |
| 화면을 기준으로 놓은 상자의 자리와 입력 | 59 | 59 |
| `html`과 `body`의 위치 | 8 | 8 |

- 입력은 점 381,600개 가운데 상하좌우 1픽셀 옆에서 대상이 달라지는 점을 빼고 비교했다. 가장자리에 걸친 점 22개는 따로 골라 비교했다.
- Android 화면에서 글자를 뺀 모든 픽셀이 두 상태에서 같은 배율로 띄운 Chrome과 채널 차이 3 이하다. 화면마다 70만 픽셀이 넘는다. 화면 아래의 단추는 이 기기의 오른쪽 아래 끝에서 16px 안쪽에 있다.
- [HTML](../../../../tests/fixtures/css/c12/root-html-absolute.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c12/root-html-absolute-update.js)로 메뉴를 펼친다. Android에서 변경 전과 후를 각각 설치해 실행했다. 변경 전에는 상자 13개와 텍스트 7개, 변경 후에는 상자 16개와 텍스트 9개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 비교에서 뺄 글자의 자리도 그 화면에서 쟀다.

## 함께 고친 것

- Flex와 Grid에 직접 넣은 글이 둥근 상자의 모서리에서 잘리지 않고 보였다.
- 층을 이룬 Flex 항목을 놓인 순서로 쌓았다. 이제 `order`를 적용한 문서의 순서로 쌓는다.
- 높이가 정해지지 않은 Flex 안에서 백분율로 쓴 `top`이 상자를 옮겼다. 이제 `auto`와 같다.
- 둥근 상자의 가장자리에 맞닿은 점과, 글자의 아래쪽 끝에 걸친 점의 입력을 Chrome에 맞췄다.
- Taffy가 절대 위치 상자의 너비를 `max-width`로 줄인 뒤 높이를 다시 재지 않던 오류를 고쳤다.

## 비교와 재현

1. `node tools/css-reference/verify-absolute.mjs`는 Chrome에서 픽셀과 입력을, `node tools/css-reference/verify-absolute-boxes.mjs`는 상자의 자리를 다시 읽는다. 문서는 [생성기](../../../../tools/css-reference/absolute-samples.mjs)로 만든다. `node tools/css-reference/verify-root-html-absolute.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-absolute.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::absolute`는 [픽셀과 입력, 상자의 자리, 두 상태](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/absolute.rs)를 비교하고, 240단계로 겹친 상자를 개발 빌드에서 배치한다.
3. `node --test tools/css-reference/root-html-absolute.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-absolute.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 스물한 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

- 인라인 요소의 `relative`는 [C12.10](../root-html-inline-relative/README.md), 스크롤해도 화면에 머무는 `fixed`는 [C13.7](../root-html-page-scroll/README.md), `sticky`는 [C12.9](../root-html-sticky/README.md)에서 다룬다.
- 오른쪽에서 왼쪽으로 쓰는 문단에 라틴 글이 있고 그 사이에서 줄이 바뀌면, 위치를 정하지 않은 상자의 자리가 Chrome과 다를 수 있다.
- 넘친 내용을 자르는 절대 위치 상자에서 테두리를 누르면 그 상자가 입력을 받는다. Chrome은 잘려 나간 자식에게 입력을 준다.
- 상자의 변이 정확히 반 픽셀에 놓이면 Chrome과 한 픽셀 다를 수 있다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
