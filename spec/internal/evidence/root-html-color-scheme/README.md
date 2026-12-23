# 어두운 화면의 글자색

[계획](../../../../plan/c19-5-root-html-color-scheme.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#색) · [검사 기록](checks.log)

어두운 화면으로 연 페이지에서 색을 정하지 않은 글자와 테두리가 흰색으로 보인다. 글자의 색으로 만든 칸과 `light-dark()`로 정한 색도 같은 화면을 따른다. V8 코드로 `html`을 밝은 화면으로 바꾸면 바탕과 모든 색이 함께 바뀌고 상자는 움직이지 않는다.

![어두운 화면과 밝은 화면의 Chrome, Android, iOS 화면](compare.png)

- `<meta name="color-scheme">`과 `html`의 스타일, OS의 설정을 섞은 페이지 208개에서 글자 네 곳과 바탕의 색이 Chrome 159와 모두 같다.
- 모바일 화면에서 글자를 뺀 모든 픽셀을 같은 배율로 띄운 Chrome의 화면과 비교했다. 화면마다 30만 픽셀이 넘고 채널의 차이는 2 이하다.
- [HTML](../../../../tests/fixtures/css/c19/root-html-color-scheme.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c19/root-html-color-scheme-update.js)로 화면을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 두 상태 모두 상자 11개와 텍스트 3개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 어두운 화면 | 밝은 화면 |
| --- | --- | --- |
| Chrome 159 · 배율 3 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 함께 고친 오류

- 스크립트가 `html`이나 `body`의 배경을 바꿔도 Android의 바탕색은 그대로였다. 앱이 화면 환경을 정할 때 고른 색을 계속 썼기 때문이다. 같은 앱의 iOS 화면은 환경을 다시 정한 뒤에 그려서 드러나지 않았다. 이제 장면마다 바탕색을 함께 계산한다.
- `color-scheme:only light`를 스타일시트에 쓰면 바탕색을 고르지 못해 화면 전체가 오류로 끝났다. 스타일 엔진이 `light only`로 바꿔 쓰는데 `only`를 처음에만 받았다.
- `<meta name="color-scheme" content="dark sepia">`처럼 모르는 이름이 섞이면 값 전체를 버렸다.

## 비교와 재현

1. `node tools/css-reference/verify-root-html-color-scheme.mjs`는 Chrome에서 [208개 페이지의 색](../../../../tests/fixtures/css/references/color-schemes.json)과 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-color-scheme.json)를 다시 읽는다. `<meta>`와 스타일의 목록은 [한 파일](../../../../tools/css-reference/color-scheme-samples.mjs)에 있다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::color_schemes`는 [같은 문서의 장면과 바탕색](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/color_schemes.rs)을 비교한다. `cargo test --locked -p spinon-ffi --lib --features c04-runtime-gpu-fixture-test -- page_is_cleared`는 화면을 지울 때 장면의 색을 먼저 쓰는지 확인한다.
3. `node --test tools/css-reference/root-html-color-scheme.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-color-scheme.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 열두 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

- 요소에 `color-scheme:normal`을 직접 쓰면 문서가 받는 화면 대신 OS의 설정을 따른다. `<meta>`나 `:root`에서 화면을 정한 문서에서는 결과가 다를 수 있다.
- 어두운 화면에서 `color:initial`은 Chrome에서 흰색이고 Spinon에서 검은색이다.
- `CanvasText`나 `ButtonFace` 같은 시스템 색의 값은 [C19.4](../root-html-colors/README.md#남은-차이)와 같다.
- 스크립트로 `<meta name="color-scheme">`을 바꿔도 화면이 달라지지 않는다. 실기기와 하드웨어 GPU는 이번 범위에 포함하지 않았다.
