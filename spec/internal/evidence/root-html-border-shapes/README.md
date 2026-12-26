# 테두리의 모양과 모서리

[계획](../../../../plan/c22-1-root-html-border-shapes.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#테두리의-모양과-모서리) · [검사 기록](checks.log)

`ridge` 액자와 구분선 `hr`, 두 줄 테두리, 크기가 0인 상자로 만든 화살표, 왼쪽 변만 굵고 색이 다른 상자를 그린다. V8 코드로 화살표의 색을 준 변을 바꾸면 화살표가 뒤집히고 다른 상자는 움직이지 않는다.

![화살표를 뒤집기 전과 후의 Chrome, Android, iOS 화면](compare.png)

구현 전에는 이 문서의 화면 전체가 오류로 끝났다.

| 비교 | 조건 | Chrome과 같음 |
| --- | ---: | ---: |
| 네 변의 너비와 모양, 색을 섞은 상자의 픽셀 | 1,124 | 1,124 |
| 배율 2.625, 3, 2에서 테두리의 너비 | 78 | 78 |
| 배율 2.625에서 소수 좌표의 상자가 덮는 픽셀 | 144 | 144 |
| `hr`이 있는 배치 | 308 | 308 |

- 대각선이 지나는 픽셀은 따로 센다. 처음에는 두 변이 덮는 넓이로 색을 섞었고, [C28.1](../root-html-buttons/README.md)에서 Chrome처럼 픽셀마다 네 점을 찍게 바꾸었다. 실선만 있는 상자 557개에서는 이제 이 픽셀도 같다. 다른 모양이 섞인 상자에서는 두 색 차이의 51% 안에서 다르고, 전체의 평균은 0.3%보다 작다.
- 모바일 화면에서 글자가 있는 안쪽을 뺀 모든 픽셀을 같은 배율로 띄운 Chrome의 화면과 비교했다. 화면마다 15만 픽셀이 넘고, 대각선을 빼면 채널마다 차이가 3 이하다. Android는 배율이 2.625이므로 12px 테두리가 31픽셀로 줄어들고 아래의 상자가 그만큼 올라간다. Chrome도 같다.
- [HTML](../../../../tests/fixtures/css/c22/root-html-border-shapes.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c22/root-html-border-shapes-update.js)로 화살표를 뒤집는다. 변경 전과 후는 각각 설치해 실행했다. 두 상태 모두 상자 8개와 텍스트 4개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 함께 고친 오류

- 테두리의 너비를 CSS 픽셀 정수로 내렸다. 배율을 흉내 낸 Chrome에서 잰 규칙이라 실제 기기와 달랐다. 배율 2.625에서 `1px`은 2픽셀(0.76 CSS px), `1.5px`은 3픽셀(1.14 CSS px)이다. 고치기 전에는 둘 다 1 CSS px이었다.
- 상자의 끝이 정확히 반 픽셀에 놓이면 Chrome보다 한 픽셀 앞에서 시작하고 끝났다. 배율이 2.625인 Android에서는 `4px`, `12px`, `20px` 같은 흔한 좌표가 여기에 해당한다.
- 글자와 그림이 없는 장면을 합성할 때 반투명한 테두리 밑의 배경이 사라졌다. C19.2의 시험용 화면에 있던 오류다.

## 비교와 재현

1. `node tools/css-reference/verify-border-pixels.mjs`는 Chrome에서 [상자의 픽셀과 테두리의 너비](../../../../tests/fixtures/css/references/border-pixels.json)를 다시 읽는다. 배율이 필요한 측정은 `--force-device-scale-factor`로 브라우저를 띄운다. `node tools/css-reference/verify-root-html-border-shapes.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-border-shapes.json)와 [`hr`의 배치](../../../../tests/fixtures/css/references/root-html-border-shapes-cases.json)를 다시 잰다. 조건은 [시드가 고정된 생성기](../../../../tools/css-reference/border-samples.mjs)로 만들어 실행할 때마다 같다.
2. `cargo test --locked -p spinon-render --lib -- border`는 [테두리를 나눈 사각형](../../../../crates/spinon-render/src/runtime/border.rs)을 칠한 결과를, `cargo test --locked -p spinon-render-wgpu --lib`는 상자의 끝과 GPU로 그린 픽셀을 비교한다.
3. `cargo test --locked -p spinon-runtime --lib -- flex_tests::border_shapes`로 [스타일이 장면에 전달되는지](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/border_shapes.rs)와 `hr`의 배치, 인라인 요소의 모서리를 확인한다.
4. `node --test tools/css-reference/root-html-border-shapes.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-border-shapes.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 스물네 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

- `groove`와 `ridge`의 너비가 홀수인 모서리에서 Chrome은 바깥 절반과 안쪽 절반의 대각선을 따로 정한다. 대각선 위의 픽셀이 조금 다르다.
- `border-image`는 지원하지 않는다. `dotted`와 `dashed`는 [C22.5](../root-html-dashed-borders/README.md)에서 추가했다. 둥근 모서리는 [C22.2](../root-html-border-radius/README.md)에서 추가했다. 반투명한 배경색은 [C19.4](../root-html-colors/README.md)에서 추가했다. 실기기와 하드웨어 GPU는 이번 범위에 포함하지 않았다.
