# 낮은 상자와 `overflow:hidden`

[계획](../../../../plan/c14-16-overflow-box-size.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#낮은-상자와-숨기는-내용) · [검사 기록](checks.log)

높이가 48px인 세로 Flex에서 첫 카드의 `overflow`를 `visible`에서 `hidden`으로 바꿨다. 세 환경 모두 카드가 36px에서 24px로 낮아지고 아래의 주황색 표식이 12px 올라갔다. 다른 행은 움직이지 않았다.

![첫 카드를 숨기기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 환경과 단위 | 첫 카드 높이 | 표식의 위쪽 | 표식의 이동 |
| --- | ---: | ---: | ---: |
| Chrome 159 · CSS px | 36 → 24 | 52 → 40 | 12 |
| Android API 37 · 물리 픽셀 | 94 → 63 | 136 → 105 | 31 |
| iOS 26.2 · 물리 픽셀 | 108 → 72 | 156 → 120 | 36 |

- 첫 카드의 글자는 `hidden`이 되면 아래 테두리의 안쪽에서 끊긴다. Android와 iOS에서는 시스템 글꼴의 획이 Ahem보다 짧아 끊긴 부분이 작게 보인다.
- 둘째와 셋째 줄의 카드는 줄보다 낮은 `visible` 상자다. 상자는 지정한 높이를 지키고 글자는 아래 테두리 밖까지 보인다. 이 줄은 구현 전에 화면 전체를 레이아웃 오류로 만들었다.
- 넷째 줄은 내용보다 좁은 `hidden` 카드다. 마지막 글자가 오른쪽 테두리 안쪽에서 끊긴다.
- 다섯째 줄은 baseline 정렬이다. 왼쪽 카드는 글자가 상자 밖에 있어 상자의 아래쪽을 기준선으로 쓴다. 오른쪽 글자의 기준선을 따르므로 글꼴에 따라 위치가 최대 1 CSS px 달라진다.
- 여섯째 줄은 안쪽 블록, 일곱째 줄은 글자를 `hidden` 카드에 넣었다. 둘 다 테두리 안쪽에서 끊긴다.
- 다섯째 줄의 왼쪽 카드를 뺀 모든 상자는 Chrome 좌표에 배율을 곱한 값과 1물리 픽셀 이내로 같다. Chrome에서 영문은 고정폭 네모인 Ahem, 한글은 Noto Sans KR이고 모바일은 시스템 글꼴이다.
- [HTML](../../../../tests/fixtures/css/c14/overflow-box-size.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c14/overflow-box-size-update.js)로 첫 카드의 스타일을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 문서와 렌더 트리의 리비전은 각각 2와 3이다. 두 상태 모두 상자 28개, 텍스트 10개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-overflow-box-size.mjs`를 실행하면 Chrome으로 [두 상태의 상자 24개](../../../../tests/fixtures/css/references/overflow-box-size.json)와 [크기와 기준선 2,832개](../../../../tests/fixtures/css/references/overflow-box-size-cases.json)를 다시 측정한다. 내용 9종과 이미지 자체, 크기 12종, 부모 배치 10종을 `visible`과 `hidden`에서 비교한다.
2. `node tools/css-reference/verify-overflow-clip.mjs`는 [잘림 문서](../../../../tests/fixtures/css/c14/overflow-clip.html)의 [픽셀 색과 입력 대상](../../../../tests/fixtures/css/references/overflow-clip.json)을 다시 측정한다. `html`과 `body`의 `overflow`를 바꾼 세 상태가 들어 있다.
3. `cargo test --locked -p spinon-runtime --lib -- flex_tests::overflow`로 [크기 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/overflow_size.rs)와 [잘림 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/overflow_clip.rs)를 실행한다. 상자와 부모, 모든 줄의 기준선이 Chrome과 0.1 CSS px 이내에서 일치했다. 잘림 검사는 단색 픽셀의 색이 모두 같은지, Chrome에서 색이 섞인 글자 가장자리가 Spinon이 그린 글자에서 1px 안에 있는지 확인한다. 입력 대상은 글자가 없는 위쪽 234줄에서 모두 비교한다. 구현 전에는 세 검사가 모두 실패했다. 규칙 10개를 하나씩 틀리게 바꿨을 때도 매번 실패했다.
4. `node --test tools/css-reference/overflow-box-size.test.mjs`로 [원본 화면과 제출 기록](../../../../tools/css-reference/overflow-box-size.test.mjs)을 검사한다. 이전 화면 재사용, 좌표 원점 변경, 번들과 리비전 불일치, 중복 조건, 줄어들지 않은 카드, 자르지 않은 화면을 별도 사본에 주입해 검사가 실패하는지 확인했다.

## 남은 차이

- Chrome은 앞 상자에서 넘친 글자와 Flex 항목을 다음 형제 블록의 배경 위에 그린다. 당시 Spinon은 문서 순서대로 그려 뒤에 오는 배경이 글자를 덮었다. [C14.17](../paint-phases/README.md)에서 고쳤다.
- 너비를 내용으로 정하는 안쪽 Flex에서 늘어나거나 `flex-basis`로 높이를 정한 이미지는 너비가 다르다. `visible`에서도 같은 차이가 있다. [C14.18](../flex-container-size/README.md)에서 고쳤다.
- 높이가 정해지지 않은 세로 Flex에서 `flex:1; height:90px`인 항목은 Chrome에서 내용만큼 낮아지지만 Spinon에서는 90px을 유지한다. 이 차이도 [C14.18](../flex-container-size/README.md)에서 고쳤다.
- `height:calc(50px + 20px)`처럼 길이만 더한 높이를 자동 높이로 처리한다. 이 차이도 [C14.18](../flex-container-size/README.md)에서 고쳤다.
- Grid 컨테이너와 항목의 `overflow:hidden`, 그리고 `clip`, `scroll`, `auto`는 거부한다.

모바일에서는 위 비교 화면을 실행했다. 2,832개 조건과 잘림 문서는 고정 글꼴을 쓰는 호스트 런타임에서 검사했다. 실기기와 하드웨어 GPU, 모바일 화면의 실제 터치 입력은 이번 범위에 포함하지 않았다.
