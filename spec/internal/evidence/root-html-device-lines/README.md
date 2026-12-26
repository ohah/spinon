# 기기의 픽셀에 맞춘 글줄

[계획](../../../../plan/c15-6-device-pixel-text.md) · [배치 계약 0070](../../0070-c15-1-inline-text-layout.md#줄이-놓이는-자리) · [검사 기록](checks.log)

배율이 1보다 큰 화면에서도 글줄이 Chrome과 같은 픽셀에 놓인다. 전에는 글꼴의 ascent와 descent, 줄의 여백을 CSS px 단위의 정수로 맞춰서 글줄이 1~2픽셀 어긋났다. 이제 기기의 픽셀 단위로 맞춘다.

![고치기 전에는 글자가 한 픽셀 위에서 끝나고, 고친 뒤에는 Chrome과 같은 픽셀에서 끝난다](zoom.png)

| 비교 · 배율 2.625와 3 | 조건 | 같음 |
| --- | ---: | ---: |
| 글자가 덮는 픽셀 줄 | 1,080 | 1,080 |
| 배경과 테두리, 선, 목록의 표시를 그린 그림 | 184 | 184 |
| 글자가 입력을 받는 위아래 끝 | 20 | 20 |

![Chrome과 Android, iOS에서 그린 아홉 줄](compare.png)

- Android 화면의 아홉 줄에서 첫 글자가 끝나는 픽셀이 같은 배율로 띄운 Chrome과 모두 같다. [고치기 전 화면](before/android.png)에서는 아홉 줄이 모두 한 픽셀씩 어긋났다. 형광 표시의 네 변, 밑줄이 차지하는 줄, 목록에 그린 점의 자리도 같다.
- [HTML](../../../../tests/fixtures/css/c15/root-html-device-lines.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c15/root-html-device-lines-update.js)로 본문의 크기를 18px로 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 14개와 텍스트 12개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 비교와 재현

1. `node tools/css-reference/verify-device-text.mjs`는 배율을 정해 띄운 Chrome에서 픽셀과 입력 영역을 다시 읽는다. 조건은 [생성기](../../../../tools/css-reference/device-text-samples.mjs)로 만든다. `node tools/css-reference/verify-root-html-device-lines.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-device-lines.json)를 다시 잰다.
2. `cargo test --locked -p spinon-text-layout --lib -- device_pixels`는 [배율을 곱하고 나누는 규칙](../../../../crates/spinon-text-layout/src/tests/device_pixels.rs)을 검사한다. 모든 길이가 정수인 문단은 배율이 2와 4여도 결과가 완전히 같아야 한다.
3. `cargo test --locked -p spinon-runtime --lib -- flex_tests::device_scales flex_tests::line_positions`는 [장면의 픽셀과 입력 영역](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/device_scales.rs)을 비교한다.
4. `node --test tools/css-reference/root-html-device-lines.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-device-lines.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 열다섯 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

- 글꼴의 ascent가 정확히 반 픽셀로 끝나면 macOS의 Chrome은 내리고 Spinon은 올린다. Ahem 15px을 배율 2.625로 그릴 때처럼 크기가 딱 맞아떨어질 때만 생긴다.
- macOS의 Chrome은 글자의 가장자리를 번지게 칠하므로, 그림을 비교할 때 글자 둘레의 한 픽셀은 뺐다. 글자의 자리는 다 덮은 픽셀로 비교했다.
- `line-height:normal`인 줄의 높이는 글꼴에 적힌 값으로 정한다. 기기의 한글 글꼴은 비교에 쓴 글꼴보다 높아서 줄도 높아진다.
- 상자의 `padding`과 `margin`은 아직 1/64픽셀 단위로 바꾸지 않는다. Android의 Chrome과 iOS의 Safari, 실기기와 하드웨어 GPU에서는 확인하지 않았다.
