# 기본 HTML의 색

[계획](../../../../plan/c19-4-root-html-colors.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#색) · [검사 기록](checks.log)

옅은 페이지 배경 위에 `oklch()`로 칠한 상자와 비치는 카드를 놓고, 반투명한 칸 세 개를 겹친다. 마지막 상자의 테두리와 옅은 배경은 글자의 색에서 만든다. V8 코드로 카드의 배경을 더 투명하게 바꾸면 뒤의 물빛이 드러나고 상자는 움직이지 않는다.

![카드를 더 투명하게 바꾸기 전과 후의 Chrome, Android, iOS 화면](compare.png)

구현 전에는 이 문서의 화면 전체가 오류로 끝났다.

| 비교 | 조건 | Chrome과 같음 |
| --- | ---: | ---: |
| 색 54가지로 칠한 배경, 글자, 테두리, 밑줄 | 648 | 648 |
| `html`과 `body`의 배경이 번진 페이지 | 15 | 15 |

- 색마다 흰색, 검은색, 옅은 녹색 바탕에 칠해 픽셀 하나를 읽었다. Chrome은 섞을 때마다 8비트로 줄이므로 채널의 차이를 1까지, 페이지의 배경은 0.6까지 허용한다. 색 57가지 중 3가지는 [남은 차이](#남은-차이)로 분리했다.
- 모바일 화면에서 글자를 뺀 모든 픽셀을 같은 배율로 띄운 Chrome의 화면과 비교했다. 화면마다 35만 픽셀이 넘고 채널의 차이는 2 이하다. Chrome은 색 프로필을 sRGB로 고정해서 띄웠다.
- 문서가 밝은 화면과 어두운 화면을 모두 받으므로 Android 에뮬레이터를 밝은 화면으로 바꿔 촬영하고 원래 설정으로 되돌렸다.
- [HTML](../../../../tests/fixtures/css/c19/root-html-colors.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c19/root-html-colors-update.js)로 카드의 배경을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 두 상태 모두 상자 10개와 텍스트 3개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 함께 고친 오류

글자의 색이 8비트로 나누어떨어지지 않으면 화면 전체가 오류로 끝났다. `hsl(200 80% 40%)`나 `rgba(0,0,0,.5)`로 쓴 글자가 여기에 걸렸다.

## 비교와 재현

1. `node tools/css-reference/verify-root-html-colors.mjs`는 Chrome에서 [칠한 픽셀](../../../../tests/fixtures/css/references/painted-colors.json)과 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-colors.json)를 다시 읽는다. 색과 바탕, 페이지의 목록은 [한 파일](../../../../tools/css-reference/color-samples.mjs)에 있다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::colors`는 [같은 문서의 장면을 그리는 순서대로 섞어](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/colors.rs) 픽셀을 비교한다. 페이지의 배경은 앱이 화면을 지울 때 쓰는 색에서 시작한다.
3. `cargo test --locked -p spinon-render-wgpu --lib`는 GPU로 그린 반투명한 상자의 픽셀과, 기본 HTML 화면에서 화면 전체를 복사하지 않는지를 확인한다.
4. `node --test tools/css-reference/root-html-colors.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-colors.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 색을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 열두 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

- sRGB로 나타낼 수 없는 반투명한 색은 조금 어둡다. Chrome은 alpha를 곱한 뒤 채널을 자르고 Spinon은 먼저 자른다. 비교한 색 가운데 `lab(30% -80 40 / 60%)`, `oklch(80% .4 30 / .35)`, `color(display-p3 1 .4 0 / .5)`가 여기에 해당한다. 페이지의 배경은 Chrome과 같은 순서로 계산한다.
- `CanvasText`나 `ButtonFace` 같은 시스템 색은 스타일 엔진이 정한 값으로 칠한다. 19가지 중 밝은 화면에서 10가지, 어두운 화면에서 8가지만 Chrome과 같다. 어두운 화면에서 색을 정하지 않은 글자가 검은색이던 문제는 [C19.5](../root-html-color-scheme/README.md)에서 고쳤다.
- 넓은 색을 보여 주는 화면에서도 sRGB로 칠한다. 그러데이션과 `opacity`는 지원하지 않는다. 실기기와 하드웨어 GPU는 이번 범위에 포함하지 않았다.
