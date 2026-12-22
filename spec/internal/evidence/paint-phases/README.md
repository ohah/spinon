# 넘친 내용과 그리는 순서

[계획](../../../../plan/c14-17-paint-phases.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#그리는-순서와-입력) · [검사 기록](checks.log)

겹친 상자 32가지를 한 화면에 놓고 그리는 순서와 입력 대상을 Chrome과 비교했다. 상자보다 긴 글자와 이미지는 다음 상자의 배경 위에 보인다. 왼쪽 위 첫 칸의 바깥 상자를 `block`에서 `flex`로 바꾸면 초록색 자식이 주황색 상자의 아래에서 위로 올라온다.

![첫 상자를 바꾸기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 비교 | 구현 전에 다른 곳 | 구현 후에 다른 곳 |
| --- | ---: | ---: |
| 변경 전 · 픽셀 색 | 8,746 | 0 |
| 변경 전 · 입력 대상 | 11,068 | 0 |
| 변경 후 · 픽셀 색 | 9,046 | 0 |
| 변경 후 · 입력 대상 | 11,368 | 0 |

위 값은 고정 글꼴을 쓰는 호스트 런타임에서 앱 이름보다 위에 있는 360 × 486 CSS px, 상태마다 174,960곳을 모두 비교한 결과다. 색이 섞인 글자 가장자리는 Spinon이 1px 안에 글자를 그렸는지 확인했다.

- 둘째 칸은 14px 높이의 상자에 20px 글자를 넣었다. 넘친 아랫부분이 주황색 배경 위에 보이고, 그 부분을 누르면 글자를 가진 상자가 입력을 받는다.
- 첫 행의 넷째 칸과 셋째 행의 넷째 칸은 이미지다. 셋째 행에서는 이미지의 테두리와 초록색 배경이 주황색 상자에 가려지고 그림만 위에 보인다.
- 둘째 행의 넷째 칸은 `overflow:hidden`이라 넘친 글자가 보이지 않는다.
- 다섯째 행은 가로·세로 역방향, Grid, `wrap-reverse`에서 겹친 항목이다. 마지막 행의 넷째 칸은 줄이 바뀐 역방향 행이다.
- 모바일 화면에서는 색 경계에서 2 CSS px 넘게 떨어진 지점을 화면마다 10만 곳 넘게 비교했다. RGB 값의 차이는 3 이하이고, 넘친 글자 네 곳이 다음 상자 위에 보인다. Chrome의 영문은 Ahem이고 모바일은 시스템 글꼴이라 글자 모양은 다르다.
- [HTML](../../../../tests/fixtures/css/c14/paint-phases.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c14/paint-phases-update.js)로 첫 상자의 스타일을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 문서와 렌더 트리의 리비전은 각각 4와 5다. 두 상태 모두 상자 145개, 텍스트 30개, 이미지 4개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-paint-phases.mjs`를 실행하면 Chrome으로 [두 상태의 픽셀 색과 입력 대상](../../../../tests/fixtures/css/references/paint-phases.json)을 다시 측정한다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::paint_phases`로 [호스트 비교](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/paint_phases.rs)를 실행한다. 규칙 11개를 하나씩 틀리게 바꿨을 때 매번 실패했다.
3. `node --test tools/css-reference/paint-phases.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/paint-phases.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌지 않은 기준을 별도 사본에 주입해 검사가 실패하는지 확인했다.

블록, Flex, Grid, 버튼, 이미지와 글자를 무작위로 겹친 320쪽도 한 번 비교했다. 한 쪽에 24칸씩 있다. 309쪽은 모든 픽셀과 입력 대상이 같았다. 10쪽은 측정 영역의 마지막 줄이나 칸에 걸린 글자 가장자리만 달라 입력 대상까지 비교하지 않았다. 나머지 1쪽은 그리는 순서가 아니라 아래에 적은 Flex 컨테이너의 크기 차이였다. 이 문서들은 저장하지 않았다.

## 남은 차이

- 안쪽 여백과 테두리의 합보다 작게 지정한 Flex 컨테이너는 Chrome에서 그 합만큼 커지지만, 블록의 자식이면 Spinon에서 지정한 크기로 남는다. 예를 들어 `width:4px; padding:2px 4px; border-width:1px 3px`이면 Chrome은 14px, Spinon은 4px다. 이 차이는 [C14.18](../flex-container-size/README.md)에서 고쳤다.
- Chrome은 줄 높이와 글자 크기가 다르면 넘친 줄의 위쪽부터 상자 높이만큼을 추가로 입력 영역에 넣는다. 규격에 없는 동작이라 따르지 않는다.
- 문장 안의 `span`을 누르면 바깥 블록을 찾는다.
- `position`과 `z-index`를 다루는 별도 화면의 순서는 이번에 바꾸지 않았다. 그 화면에서 줄이 바뀐 역방향 Flex의 순서는 [C12.4](../c12-4-flex-line-order-2026-12-23/README.md)에서 비교하고 고쳤다.

실기기와 하드웨어 GPU, 모바일 화면의 실제 터치 입력은 이번 범위에 포함하지 않았다.
