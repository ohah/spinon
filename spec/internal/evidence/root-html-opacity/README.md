# 반투명한 묶음

[계획](../../../../plan/c19-6-root-html-opacity.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#반투명한-묶음) · [검사 기록](checks.log)

`opacity`를 쓴 요소는 자손까지 하나로 합친 뒤 섞는다. 품절된 카드에서 배지 뒤의 그림은 비치지 않고, 아래의 알림은 뒤에 있는 카드를 비춘다. V8 코드로 카드의 불투명도를 1로 바꾸면 카드 전체가 또렷해진다.

![카드를 또렷하게 하기 전과 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| 묶음을 섞은 문서의 픽셀 | 240 | 240 |
| 입력을 받는 요소 | 점 275,636 | 275,636 |
| `html`과 `body`의 불투명도와 페이지의 배경 | 8 | 8 |

- 입력은 점 288,000개 가운데 상하좌우 1픽셀 옆에서 대상이 달라지는 점을 빼고 비교했다.
- Android 화면에서 글자를 뺀 66만 픽셀 가운데 둥근 모서리의 곡선 위에 있는 픽셀 120개까지만 채널 차이가 3을 넘고, 그 차이도 8 이하다. 나머지는 두 상태 모두 3 이하다. 불투명한 배지에서도 같은 차이가 나므로 불투명도와는 관계가 없다.
- [HTML](../../../../tests/fixtures/css/c19/root-html-opacity.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c19/root-html-opacity-update.js)로 불투명도를 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 14개와 텍스트 8개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 비교와 재현

1. `node tools/css-reference/verify-opacity.mjs`는 Chrome에서 픽셀과 입력, 페이지의 배경을 다시 읽는다. 문서는 [생성기](../../../../tools/css-reference/opacity-samples.mjs)로 만든다. `node tools/css-reference/verify-root-html-opacity.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-opacity.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::opacity`는 [픽셀과 입력, 페이지의 배경, 두 상태, 거부하는 값](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/opacity.rs)을 비교한다.
3. macOS에서 `cargo test --locked -p spinon-render-wgpu --lib -- readback`은 [실제 GPU로 묶음을 섞은 픽셀](../../../../crates/spinon-render-wgpu/src/readback_tests.rs)을 읽는다.
4. `node --test tools/css-reference/root-html-opacity.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-opacity.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 여덟 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

- 여덟 단계보다 깊게 겹친 묶음은 거부한다. 인라인 요소의 `opacity`는 [C12.10](../root-html-inline-relative/README.md)에서 다룬다.
- 묶음마다 화면 크기의 그림을 쓴다. 저사양 기기에서 걸리는 시간은 재지 않았다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
