# 둥근 모서리

[계획](../../../../plan/c22-2-root-html-border-radius.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#둥근-모서리) · [검사 기록](checks.log)

테두리가 있는 카드, 겹친 원, 한 모서리만 뾰족한 말풍선, 줄이 바뀌는 노란 배경, 알약 모양의 진행 막대를 그린다. V8 코드로 카드의 `border-radius`를 바꾸면 카드의 모서리만 달라지고 상자는 움직이지 않는다.

![카드의 모서리를 바꾸기 전과 후의 Chrome과 Android, iOS 화면](compare.png)

구현 전에는 이 문서의 화면 전체가 오류로 끝났다.

| 비교 | 조건 | 기준 안에 있음 |
| --- | ---: | ---: |
| 크기와 반지름, 테두리를 섞은 상자의 픽셀 | 575 | 575 |
| `border-radius`를 쓰는 방법과 인라인 요소의 픽셀 | 180 | 180 |
| 모서리 둘레에서 입력을 받는 점 | 3,600 | 3,600 |

- 둘레의 색이 같은 픽셀은 Chrome과 차이가 2 이하다. 곡선이나 색의 경계가 지나는 픽셀은 섞는 방법이 달라 조금 다르다. 23만 픽셀 가운데 차이가 40보다 큰 것은 0.5%보다 적고, 상자마다 평균은 9.5보다 작다.
- 상자 640개 중 65개는 [남은 차이](#남은-차이)로 분리했다.
- 모바일 화면에서 글자를 뺀 모든 픽셀을 같은 배율로 띄운 Chrome의 화면과 비교했다. 화면마다 40만 픽셀이 넘고, 차이가 3보다 큰 픽셀은 모두 곡선 위에 있다.
- [HTML](../../../../tests/fixtures/css/c22/root-html-border-radius.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c22/root-html-border-radius-update.js)로 카드의 모서리를 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 13개와 텍스트 4개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 함께 고친 오류

점을 조회하는 영역의 크기가 배율과 관계없이 1 CSS px이었다. 실제 기기의 Chrome은 기기의 1픽셀을 쓴다. 배율이 3인 화면에서는 상자의 왼쪽과 위로 2/3 CSS px까지 입력을 더 받았다.

## 비교와 재현

1. `node tools/css-reference/verify-corner-pixels.mjs`는 Chrome에서 상자와 스타일의 픽셀, 점의 조회 결과를 다시 읽는다. 조건은 [시드가 고정된 생성기](../../../../tools/css-reference/corner-samples.mjs)로 만들어 실행할 때마다 같다. `node tools/css-reference/verify-root-html-border-radius.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-border-radius.json)를 다시 잰다.
2. `cargo test --locked -p spinon-render --lib -- rounded hit_test`는 [둥근 상자를 나눈 사각형](../../../../crates/spinon-render/src/runtime/rounded.rs)을 칠한 결과와 점의 조회를 비교한다. `cargo test --locked -p spinon-render-wgpu --lib`는 배율이 2.5인 화면에서 GPU로 그린 픽셀과 조상의 잘림을 확인한다.
3. `cargo test --locked -p spinon-runtime --lib -- flex_tests::rounded_corners`는 [문서에서 만든 장면](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/rounded_corners.rs)을 칠해 180개 조건을 비교하고, 받지 않는 조합을 확인한다.
4. `node --test tools/css-reference/root-html-border-radius.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-border-radius.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 열아홉 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

- 안쪽 곡선의 반지름이 안쪽 상자보다 길면 Chrome은 변마다 다른 방법으로 자른다. 나뭇잎처럼 마주 보는 두 모서리만 크게 둥글리고 테두리를 굵게 하면 안쪽 빈 곳의 모양이 조금 다르다.
- 반투명한 `groove`나 `ridge`가 한 변에만 있으면 Chrome은 안쪽 절반을 바깥쪽 색 위에 겹쳐 더 진하게 칠한다. Spinon은 겹치지 않는다.
- `overflow`로 둥글게 자르기와 이미지의 둥근 모서리는 [C22.3](../root-html-rounded-clip/README.md)에서, 상자의 그림자는 [C22.4](../root-html-box-shadow/README.md)에서 추가했다. 실기기와 하드웨어 GPU에서는 확인하지 않았다.
