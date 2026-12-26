# 상자의 그림자

[계획](../../../../plan/c22-4-root-html-box-shadow.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#상자의-그림자) · [검사 기록](checks.log)

`box-shadow`로 카드를 띄우고 단추를 눌린 모양으로 만든다. V8 코드로 카드의 그림자를 바꾸면 카드가 더 높이 떠 보이고 상자는 움직이지 않는다. 둥근 상자에 `overflow:hidden`을 쓰면 자식의 그림자도 곡선에서 잘린다.

![카드의 그림자를 바꾸기 전과 후의 Chrome과 Android, iOS 화면](compare.png)

구현 전에는 이 문서의 화면 전체가 오류로 끝났다.

| 비교 | 그림자 | 기준 안에 있음 |
| --- | ---: | ---: |
| 길이와 색, 상자의 모양을 섞은 픽셀 | 200 | 200 |
| `box-shadow`를 쓰는 방법 | 44 | 44 |
| 겹침, 자르기, 크기가 0인 상자 | 9 | 9 |

- 그림자마다 1,280개의 픽셀을 읽었다. 차이의 평균은 모두 1.1보다 작다. 곡선에서는 Chrome이 픽셀을 몇 단계로만 섞어 조금 다르지만, 자리는 한 픽셀 안에서 같다.
- 셰이더로 그린 그림자는 CSS가 정한 가우시안과 2/255 안에서 같다. 화면은 그릴 때마다 8비트로 반올림한다.
- Android 화면에서 글자와 곡선을 뺀 모든 픽셀을 같은 배율로 띄운 Chrome의 화면과 비교했다. 화면마다 72만 픽셀이 넘고 차이는 4 이하다.
- [HTML](../../../../tests/fixtures/css/c22/root-html-box-shadow.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c22/root-html-box-shadow-update.js)로 카드의 그림자를 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 15개, 텍스트 3개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 비교와 재현

1. `node tools/css-reference/verify-shadow-pixels.mjs`는 Chrome에서 그림자의 픽셀을 다시 읽는다. 조건은 [생성기](../../../../tools/css-reference/shadow-samples.mjs)로 만든다. `node tools/css-reference/verify-root-html-box-shadow.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-box-shadow.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::shadows`는 [문서에서 만든 장면](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/shadows.rs)을 칠해 Chrome의 픽셀과 비교하고, 그림자가 입력을 받지 않는지 확인한다.
3. `cargo test --locked -p spinon-render --lib -- shadow`는 모서리의 적분을 가로선 6,000개로 구한 값과 비교한다. `cargo test --locked -p spinon-render-wgpu --lib`는 GPU로 그린 그림자를 같은 식으로 구한 값과 픽셀마다 비교한다.
4. `node --test tools/css-reference/root-html-box-shadow.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-box-shadow.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 열일곱 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

- Chrome은 둥근 상자의 흐린 그림자를 근사해서 그린다. 원의 그림자는 정확한 가우시안과 최대 0.04까지 다르고, 배율이 정수가 아니면 그림자의 자리가 1픽셀 안에서 어긋난다. Spinon은 CSS가 정한 가우시안을 그대로 그린다.
- 줄 안에 놓인 요소의 그림자와 `text-shadow`는 지원하지 않는다. 실기기와 하드웨어 GPU에서는 확인하지 않았다.
