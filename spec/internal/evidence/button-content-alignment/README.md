# 버튼 내용의 세로 가운데 정렬

[계획](../../../../plan/c14-15-button-content-alignment.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#버튼-내용의-세로-가운데-정렬) · [검사 기록](checks.log)

첫 버튼의 높이를 60px에서 84px로 바꿨다. 세 환경 모두 버튼의 글자가 늘어난 높이의 절반만큼, 다음 행이 늘어난 높이만큼 내려갔다. 옆의 주황색 표식은 움직이지 않았다.

![첫 버튼을 높이기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 환경과 단위 | 첫 버튼 높이 | 첫 버튼 글자의 아래쪽 | 글자의 이동 | 다음 행의 이동 |
| --- | ---: | ---: | ---: | ---: |
| Chrome 159 · CSS px | 60 → 84 | 54 → 66 | 12 | 24 |
| Android API 37 · 물리 픽셀 | 157 → 220 | 133 → 165 | 32 | 63 |
| iOS 26.2 · 물리 픽셀 | 180 → 252 | 150 → 186 | 36 | 72 |

- 둘째 행의 버튼은 옆 표식의 높이만큼 늘어나고 글자가 가운데에 있다. 오른쪽 상자는 일반 블록이라 똑같이 늘어나도 글자가 위에 있다.
- 셋째 행의 왼쪽은 최소 높이를 지정한 버튼, 오른쪽은 위아래 여백이 0과 20px인 버튼이다. 오른쪽 글자는 버튼 전체가 아니라 여백을 뺀 영역의 가운데에 있다.
- 넷째 행의 버튼은 내용보다 낮다. 내용은 위에서 시작해 아래로 넘친다.
- 다섯째 행은 baseline 정렬이다. 오른쪽 블록이 12px 내려가 두 글자의 아래쪽이 같은 높이에 있다.
- 여섯째 행의 왼쪽은 `display:flex` 버튼이라 글자가 위에 있다.
- 이 화면은 줄 높이와 상자 크기를 모두 CSS px로 정했다. 글꼴이 달라도 버튼, 안쪽 블록, 표식의 좌표는 Chrome 좌표에 배율을 곱한 값과 1물리 픽셀 이내로 같다. Chrome에서 영문은 고정폭 네모인 Ahem, 한글은 Noto Sans KR이고 모바일은 시스템 글꼴이다.
- [HTML](../../../../tests/fixtures/css/c14/button-content-alignment.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c14/button-content-alignment-update.js)로 첫 버튼의 스타일을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 문서와 렌더 트리의 리비전은 각각 2와 3이다. 두 상태 모두 상자 30개, 텍스트 16개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-button-content-alignment.mjs`를 실행하면 Chrome으로 [두 상태의 상자 26개](../../../../tests/fixtures/css/references/button-content-alignment.json)와 [위치와 기준선 1,150개](../../../../tests/fixtures/css/references/button-content-alignment-cases.json)를 다시 측정한다. 버튼 내용 12종, 높이 10종, 부모 배치 6종을 섞고 `inline-block`과 Flex 버튼, 일반 블록을 더했다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::button_alignment`로 [런타임 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/button_alignment.rs)를 실행한다. 버튼과 부모, 안쪽 상자, 모든 줄의 기준선이 Chrome과 0.1 CSS px 이내에서 일치했다. 화면 비교에서는 실제로 그리는 글자의 기준선과 입력 대상도 확인한다. 변경 전에는 두 검사가 모두 실패했다. 계산 규칙 7개를 하나씩 틀리게 바꿨을 때도 매번 검사가 실패했다.
3. `node --test tools/css-reference/button-content-alignment.test.mjs`로 [원본 화면과 제출 기록](../../../../tools/css-reference/button-content-alignment.test.mjs)을 검사한다. 이전 화면 재사용, 좌표 원점 변경, 번들과 리비전 불일치, 중복 조건, 가운데로 옮기지 않은 기준선을 별도 사본에 주입해 검사가 실패하는지 확인했다.

## 남은 차이

아래 차이는 일반 블록에도 있던 것으로, 이번 변경에서 고치지 않았다.

- 높이가 자동인 글자 상자를 줄보다 낮게 배치하면 화면 전체가 레이아웃 오류가 된다. `max-height`가 줄보다 낮은 일반 블록과, 낮은 `display:flex` 버튼이 해당한다. 이 차이는 [C14.16](../overflow-box-size/README.md)에서 고쳤다.
- `overflow:hidden`인 상자의 기준선이 상자 밖에 있으면 Chrome은 상자 아래쪽을 기준선으로 쓰지만 Spinon은 글자의 기준선을 그대로 쓴다. 이 차이도 [C14.16](../overflow-box-size/README.md)에서 고쳤다.
- 높이가 정해지지 않은 세로 Flex에서 `flex:1; height:90px`인 항목은 Chrome에서 내용만큼 낮아지지만 Spinon에서는 90px을 유지한다. 이 차이는 [C14.18](../flex-container-size/README.md)에서 고쳤다.
- `height:calc(50px + 20px)`처럼 길이만 더한 높이를 자동 높이로 처리한다. 이 차이도 [C14.18](../flex-container-size/README.md)에서 고쳤다.

모바일에서는 위 비교 화면을 실행했다. 1,150개 조건은 고정 글꼴을 쓰는 호스트 런타임에서 검사했다. 실기기와 하드웨어 GPU, 모바일 화면의 실제 터치 입력, 버튼의 기본 외형은 이번 범위에 포함하지 않았다.
