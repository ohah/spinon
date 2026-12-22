# 블록과 이미지를 담은 상자의 내재 크기

[계획](../../../../plan/c14-14-block-intrinsic-size.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#블록과-이미지를-담은-상자의-내재-크기) · [검사 기록](checks.log)

첫 카드의 너비를 `min-content`에서 `max-content`로 바꿨다. 세 환경 모두 안쪽 첫 블록의 글자가 두 줄에서 한 줄로 바뀌고, 다음 행이 한 줄 높이(24 CSS px)만큼 올라갔다. 아래 표의 카드 크기는 테두리를 포함한다.

![첫 카드의 너비를 넓히기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 환경과 단위 | 첫 카드 너비 | 첫 카드 높이 | 다음 행의 이동 | 셋째 카드 너비 (`fit-content`) | 다섯째 카드 너비 (`max-content`) | 여섯째 카드 너비 (이미지) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Chrome 159 · CSS px | 68 → 116 | 84 → 60 | 위로 24 | 96 | 180 | 68 |
| Android API 37 · 물리 픽셀 | 142 → 212 | 220 → 157 | 위로 63 | 252 | 312 | 142 |
| iOS 26.2 · 물리 픽셀 | 164 → 247 | 252 → 180 | 위로 72 | 288 | 364 | 164 |

- 셋째 카드와 다섯째 카드의 부모는 모두 96 CSS px다. 셋째 카드는 부모 폭을 채우고 줄을 나눈다. 다섯째 카드는 부모보다 넓어져도 줄을 나누지 않는다. 넷째 카드의 초록 블록은 카드 안쪽 너비의 절반이다.
- 여섯째 카드의 이미지는 `width:72px; max-width:100%`다. 이미지가 카드를 넓히지 않고 글자 너비에 맞춰 줄어들어, 변경 전 첫 카드와 너비가 같다.
- Chrome에서 영문은 고정폭 네모인 Ahem, 한글은 Noto Sans KR이다. Android는 2.625배, iOS는 3배로 시스템 글꼴을 그렸으므로 카드의 너비가 다르다. 셋째 카드의 초록 블록은 Chrome에서 세 줄, 모바일에서 두 줄이다.
- [HTML](../../../../tests/fixtures/css/c14/block-intrinsic-size.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c14/block-intrinsic-size-update.js)로 첫 카드의 스타일을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 문서와 렌더 트리의 리비전은 각각 2와 3이다. 두 상태 모두 상자 42개, 텍스트 16개, 이미지 1개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-block-intrinsic-size.mjs`를 실행하면 Chrome으로 [두 상태의 상자 39개](../../../../tests/fixtures/css/references/block-intrinsic-size.json)와 [크기와 줄 배치 1,980개](../../../../tests/fixtures/css/references/block-intrinsic-size-cases.json)를 다시 측정한다. 내용 23종에 너비와 높이 조합 5종, 부모 너비 3종을 적용했다. 그중 5종은 배치 6종과 블록·버튼에서, 나머지 18종은 배치 4종의 블록에서 비교한다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::block_intrinsic`으로 [런타임 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/block_intrinsic.rs)를 실행한다. 같은 글꼴을 쓴 Chrome과 카드, 부모, 안쪽 상자, 줄 너비가 모두 0.1 CSS px 이내에서 일치했다. 변경 전에는 화면 비교와 조건 비교가 모두 실패했다. 이번에 추가한 계산 규칙 7개를 하나씩 되돌렸을 때도 매번 검사가 실패했다.
3. `node --test tools/css-reference/block-intrinsic-size.test.mjs`로 [원본 화면과 제출 기록](../../../../tools/css-reference/block-intrinsic-size.test.mjs)을 검사한다. 이전 화면 재사용, 좌표 원점 변경, 번들과 리비전 불일치, 중복 조건, 넓어진 이미지 카드를 별도 사본에 주입해 검사가 실패하는지 확인했다.

## 남은 차이

아래 차이는 크기 키워드를 쓰지 않은 문서에서도 있던 것으로, 이번 변경에서 고치지 않았다.

- 버튼이 내용보다 높으면 Chrome은 내용을 세로 가운데에 놓지만 Spinon은 위에서부터 배치한다. 이 차이는 [C14.15](../button-content-alignment/README.md)에서 고쳤다.
- `overflow:hidden`인 Flex 항목은 Chrome에서 최소 내용 너비보다 좁아질 수 있지만 Spinon에서는 그 너비를 유지한다. 이 차이는 [C14.16](../overflow-box-size/README.md)에서 고쳤다.
- 좁은 카드 안의 가로 Flex에 백분율 너비나 최대 너비를 지정한 이미지가 있으면 카드가 Chrome보다 넓다. 이런 이미지가 든 상자에 크기 키워드를 쓰면 오류를 반환한다. 이 차이는 [C14.18](../flex-container-size/README.md)에서 고쳤다.
- 줄바꿈하는 세로 Flex에서 늘린 백분율 자식의 너비가 다른 경우가 있다. 이 차이도 [C14.18](../flex-container-size/README.md)에서 고쳤다.

모바일에서는 위 비교 화면을 실행했다. 1,980개 조건은 고정 글꼴을 쓰는 호스트 런타임에서 검사했다. 실기기와 하드웨어 GPU, 모바일 화면의 실제 터치 입력, 폼 컨트롤의 기본 외형은 이번 범위에 포함하지 않았다.
