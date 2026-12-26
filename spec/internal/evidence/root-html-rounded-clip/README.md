# 둥글게 자르기

[계획](../../../../plan/c22-3-root-html-rounded-clip.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#둥근-모서리) · [검사 기록](checks.log)

사진과 글이 있는 카드에 `overflow:hidden`과 `border-radius`를 쓰면 사진의 모서리가 카드를 따라 잘린다. 이미지에 `border-radius:50%`를 쓰면 원 모양이 되고, 테두리와 안쪽 여백이 있으면 그 안쪽에서 잘린다. V8 코드로 카드의 모서리를 바꾸면 사진도 새 곡선에서 잘리고 상자는 움직이지 않는다.

![카드의 모서리를 바꾸기 전과 후의 Chrome과 Android, iOS 화면](compare.png)

구현 전에는 이 문서의 화면 전체가 오류로 끝났다.

| 비교 | 조건 | 기준 안에 있음 |
| --- | ---: | ---: |
| 자식과 글자, 이미지를 자른 상자의 픽셀 | 210 | 210 |
| 자르는 상자의 모서리 둘레에서 입력을 받는 점 | 2,304 | 2,304 |

- 둘레의 색이 같은 픽셀은 Chrome과 차이가 2 이하이고, 곡선이 지나는 픽셀은 상자마다 차이의 평균이 9.5보다 작다.
- Android 화면에서 글자를 뺀 모든 픽셀을 같은 배율로 띄운 Chrome의 화면과 비교했다. 화면마다 50만 픽셀이 넘고, 보간한 사진까지 곡선 밖에서는 차이가 3 이하다.
- [HTML](../../../../tests/fixtures/css/c22/root-html-rounded-clip.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c22/root-html-rounded-clip-update.js)로 카드의 모서리를 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 13개, 이미지 3개, 텍스트 3개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 비교와 재현

1. `node tools/css-reference/verify-rounded-clips.mjs`는 Chrome에서 자른 상자의 픽셀과 점의 조회 결과를 다시 읽는다. 조건은 [생성기](../../../../tools/css-reference/rounded-clip-samples.mjs)로 만든다. `node tools/css-reference/verify-root-html-rounded-clip.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-rounded-clip.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::rounded_corners`는 [문서에서 만든 장면](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/rounded_corners.rs)을 칠해 Chrome의 픽셀과 비교하고, 같은 점을 조회한다.
3. `cargo test --locked -p spinon-render --lib -- rounded`는 영역의 끝이 픽셀 사이에 놓일 때 덮인 넓이를 Chrome에서 읽은 값과 비교한다. `cargo test --locked -p spinon-render-wgpu --lib`는 상자와 글자, 이미지를 GPU로 잘라 그린 픽셀을 확인한다.
4. `node --test tools/css-reference/root-html-rounded-clip.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-rounded-clip.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 열여섯 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

- 영역이 겹친 픽셀에서 Chrome은 두 영역의 비율을 곱하고 Spinon은 겹친 넓이를 구한다. 두 곡선이 한 픽셀에서 만나는 자리만 다르다.
- [C22.2의 남은 차이](../root-html-border-radius/README.md#남은-차이) 가운데 안쪽 곡선이 안쪽 상자보다 긴 경우는 자르는 모양에도 해당한다.
- `clip-path`, `mask`, 스크롤하는 상자는 지원하지 않는다. 실기기와 하드웨어 GPU에서는 확인하지 않았다.
