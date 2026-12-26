# 점선 테두리

[계획](../../../../plan/c22-5-root-html-dashed-borders.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#테두리의-모양과-모서리) · [검사 기록](checks.log)

`dashed`와 `dotted`로 쿠폰의 테두리와 구분선을 그린다. 둥근 상자에서는 점선이 곡선을 따라 한 바퀴 이어진다. V8 코드로 쿠폰의 테두리를 점으로 바꿔도 상자는 움직이지 않는다.

![쿠폰의 테두리를 바꾸기 전과 후의 Chrome과 Android, iOS 화면](compare.png)

구현 전에는 이 문서의 화면 전체가 오류로 끝났다.

| 비교 | 조건 | 기준 안에 있음 |
| --- | ---: | ---: |
| 각진 상자의 점선 | 280 | 280 |
| 둥근 상자의 점선 | 260 | 260 |
| 한 변만 쓰기, 구분선, 여러 줄에 걸친 글 등 문서 | 50 | 50 |

- 점과 선분의 자리는 모두 Chrome과 같다. 남은 차이는 둥근 점과 곡선의 가장자리에 있다. Chrome은 이 픽셀을 네 단계로만 섞고 Spinon은 덮인 넓이만큼 섞는다. 상자 540개를 모두 평균하면 테두리가 있는 띠에서 차이는 3.3보다 작다.
- Android 화면에서 글자를 뺀 모든 픽셀을 같은 배율로 띄운 Chrome의 화면과 비교했다. 화면마다 70만 픽셀이 넘는다. 점선이 있는 띠 밖에서는 차이가 3 이하이고, 띠 안에서도 색이 통째로 다른 픽셀은 없다.
- [HTML](../../../../tests/fixtures/css/c22/root-html-dashed-borders.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c22/root-html-dashed-borders-update.js)로 쿠폰의 테두리를 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 12개, 텍스트 3개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 비교에서 뺄 글자의 자리도 그 화면에서 쟀다.

## 비교와 재현

1. `node tools/css-reference/verify-dash-pixels.mjs`는 Chrome에서 점선의 픽셀을 다시 읽는다. 조건은 [생성기](../../../../tools/css-reference/dash-samples.mjs)로 만든다. `node tools/css-reference/verify-root-html-dashed-borders.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-dashed-borders.json)를 다시 잰다.
2. `cargo test --locked -p spinon-render --lib -- dash thin_dots`는 상자 540개를 칠해 Chrome의 픽셀과 비교하고, 얇은 점의 자리를 변의 길이 21가지에서 확인한다.
3. `cargo test --locked -p spinon-runtime --lib -- dashed_borders`는 [문서에서 만든 장면](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/dashed_borders.rs)을 칠해 Chrome의 픽셀과 비교한다.
4. `node --test tools/css-reference/root-html-dashed-borders.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-dashed-borders.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 열세 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

- 한 변이 8픽셀보다 짧고 `dotted`의 너비가 3픽셀이면 점 사이를 잇는 픽셀이 Chrome과 다를 수 있다.
- 각진 상자에서 점선과 너비가 홀수인 `groove`나 `ridge`를 함께 쓰면 홈의 밝은 쪽과 어두운 쪽의 경계가 1픽셀 어긋날 수 있다.
- 가로 1,000픽셀, 세로 2,000픽셀인 상자 하나를 점선으로 두르면 사각형으로 나누는 데 이 Mac에서 최대 15ms가 걸린다. 색이 하나인 테두리는 1ms보다 짧다.
- `border-image`는 지원하지 않는다. 실기기와 하드웨어 GPU에서는 확인하지 않았다.
