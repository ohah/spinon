# 글자로 오려 낸 배경

[계획](../../../../plan/c22-8-root-html-background-clip-text.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#글자로-오려-낸-배경) · [검사 기록](checks.log)

행사를 알리는 화면이다. 두 줄로 나뉜 제목에 그러데이션이 이어지고, 할인율에는 글자와 상자에 서로 다른 그러데이션을 겹쳐 칠한다. 남은 수량은 네모 글자로 그리고, 밑줄 친 글과 목록의 번호까지 물들인다. V8 코드로 색을 바꾸고 고른 순서에 글자색을 정해도 글과 상자는 움직이지 않는다.

![처음과 변경 후의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| [문서의 픽셀](../../../../tests/fixtures/css/references/clip-text-pages.json) · 배율 1 | 230 | 230 |
| [문서의 픽셀](../../../../tests/fixtures/css/references/clip-text-pages-2.625.json) · 배율 2.625 | 230 | 230 |
| 입력을 받는 가장 안쪽 요소 · 점 63,606개 | 230 | 230 |
| 스크롤 범위 | 230 | 230 |
| [스크롤한 문서의 픽셀](../../../../tests/fixtures/css/references/clip-text-scrolled.json) · 배율 1 | 20 | 20 |
| [스크롤한 문서의 픽셀](../../../../tests/fixtures/css/references/clip-text-scrolled-2.625.json) · 배율 2.625 | 20 | 20 |
| 스크롤한 문서에서 입력을 받는 요소 · 점 5,226개 | 20 | 20 |

- 규칙을 하나씩 담은 문서가 101가지, 무작위로 섞은 문서가 129가지다. 스크롤한 문서에는 스크롤 상자와 `sticky`, 화면에 고정한 상자를 섞었다. 입력은 상하좌우 1픽셀 옆에서 대상이 달라지는 점을 빼고 비교했다.
- 글자의 가장자리가 아닌 픽셀은 채널 차이가 20보다 작아야 같다고 본다. 스크롤한 문서에서는 섞인 픽셀에 130까지 허용한다.
- 제목과 남은 수량에서 둘레의 색이 거의 같은 글자 안쪽 픽셀은 Android 에뮬레이터의 35,696개와 iPhone 시뮬레이터의 46,334개 이상이 같은 글꼴의 Chrome과 채널 차이 1 이하다.
- 글자 밖에서는 Android 에뮬레이터의 48만 픽셀 가운데 97개 이하, iPhone 시뮬레이터의 63만 픽셀 가운데 121개만 채널 차이가 3보다 크다. 모두 둥근 모서리의 곡선 위에서 섞인 픽셀이고 가장 큰 차이는 9와 10이다.
- [HTML](../../../../tests/fixtures/css/c22/root-html-background-clip-text.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c22/root-html-background-clip-text-update.js)로 클래스를 바꾼다. Android와 iOS에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 12개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 함께 바꾼 것

- [옮기고 키운 상자](../root-html-transform/README.md)에서 밑줄이 글자의 획을 피한 자리를 고쳤다. 변환한 다음에 픽셀에 맞추므로 틈의 끝이 흐려지지 않는다.
- [밑줄과 취소선](../root-html-text-decoration/README.md)의 양 끝이 픽셀 사이에 있으면 Chrome처럼 걸친 만큼 옅게 칠한다. 전에는 가까운 픽셀에 맞췄다.

## 비교와 재현

1. `node tools/css-reference/verify-clip-text.mjs`는 Chrome에서 문서의 픽셀과 입력, 스크롤 범위를 다시 읽는다. 문서는 [생성기](../../../../tools/css-reference/clip-text-samples.mjs)로 만든다. `verify-root-html-background-clip-text.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-background-clip-text.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::clip_text`는 [픽셀과 입력, 스크롤 범위](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/clip_text.rs)와 거부하는 값을 비교한다. `cargo test --locked -p spinon-render-wgpu --lib -- wgpu_readback_reveals`는 [셰이더가 칠한 결과](../../../../crates/spinon-render-wgpu/src/background_readback_tests.rs)를 spinon-render의 식과 비교한다.
3. `node --test tools/css-reference/root-html-background-clip-text.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-background-clip-text.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- 밑줄이나 취소선이 픽셀 사이에서 끝나면 Chrome은 그 픽셀의 바로 위와 아래에도 옅은 자국을 남긴다. 불투명도가 8%쯤이어서 눈에 띄지 않으며 따라 하지 않는다. 기준에 없는 무작위 문서 가운데 다른 것은 모두 이 자국 때문이었다.
- `background-clip:border-area`와 `-webkit-text-stroke`는 읽지 않는다. 적힌 자리와 함께 알린다.
- 오려 낼 요소 안에 옮기거나 키운 상자의 글이 있으면 요소를 밝혀 거부한다. Chrome은 변환하기 전의 자리에서 배경을 드러낸다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
