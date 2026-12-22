# Flex 컨테이너의 크기와 줄 정렬

[계획](../../../../plan/c14-18-flex-container-size.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#flex-컨테이너의-크기와-줄) · [검사 기록](checks.log)

첫 카드는 줄을 나누는 세로 Flex다. `max-height`를 72px에서 100px로 바꾸면 두 줄이던 항목이 한 줄로 모인다. 카드는 120 × 66px에서 76 × 96px이 되고 아래 행은 30px 내려간다.

![첫 카드의 최대 높이를 바꾸기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 비교 조건 | 구현 전에 다른 조건 | 구현 후에 다른 조건 |
| --- | ---: | ---: |
| 종류·크기·내용 조합 1,512개 | 694 | 0 |
| 규칙별 문서 348개 | 320 | 0 |
| 무작위 문서 400개 | 284 | 0 |

위 값은 고정 글꼴을 쓰는 호스트 런타임에서 비교한 결과다. 구현 전의 값에는 레이아웃 오류로 끝난 553개가 들어 있다.

- 둘째 행의 카드는 `width:4px`지만 안쪽 여백과 테두리 때문에 20px이 된다. 48px인 항목은 카드 밖으로 넘친다.
- 셋째 행은 `min-content`와, `max-content`에 최대 너비 104px를 더한 카드다. 둘 다 두 줄로 나뉜다.
- 넷째 행은 높이가 정해지지 않은 세로 Flex다. `flex:1; height:90px`인 카드는 90px이 아니라 내용에 맞춘 36px이 된다.
- 다섯째 행의 첫 카드는 높이가 `calc(20px + 28px)`이다. 둘째 카드는 세로 Flex의 `baseline`이라 두 항목의 왼쪽 변이 맞춰진다.
- 여섯째 행은 `row-reverse`와 `space-between`이다. 넘친 항목이 왼쪽으로 밀려난다.
- 일곱째 행은 `flex`가 .25와 .5인 항목이다. 남은 공간 200px 중 50px과 100px만 나눠 갖는다.
- 마지막 행은 `last baseline`이라 카드보다 높은 항목이 위로 넘친다.
- 모바일 화면에서는 색 경계에서 2 CSS px 넘게 떨어진 지점을 화면마다 10만 곳 넘게 비교했다. RGB 값의 차이는 모두 3 이하였다. Chrome의 영문은 Ahem이고 모바일은 시스템 글꼴이라 글자 모양은 다르다.
- [HTML](../../../../tests/fixtures/css/c14/flex-container-size.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c14/flex-container-size-update.js)로 첫 카드의 스타일을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 문서와 렌더 트리의 리비전은 각각 2와 3이다. 두 상태 모두 상자 45개와 텍스트 2개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-flex-container-size.mjs`를 실행하면 Chrome으로 [두 상태의 상자 42개](../../../../tests/fixtures/css/references/flex-container-size.json)와 [조건 2,260개](../../../../tests/fixtures/css/references/flex-container-size-cases.json)를 다시 측정한다. 무작위 문서는 [시드가 고정된 생성기](../../../../tools/css-reference/flex-tree-samples.mjs)로 만들어 실행할 때마다 같다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::container_size`로 [호스트 비교](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/container_size.rs)를 실행한다. 카드와 부모, 카드 안의 모든 상자와 줄의 기준선을 0.1 CSS px 이내에서 비교하고, 두 상태에서 상자 12개의 입력 대상을 확인한다. 규칙 16개를 하나씩 틀리게 바꿨을 때 매번 실패했다.
3. `node --test tools/css-reference/flex-container-size.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/flex-container-size.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 중복 조건과 달라진 무작위 문서를 별도 사본에 주입해 검사가 실패하는지 확인했다.

구현하는 동안 조합을 늘린 36,288개와 다른 시드의 무작위 문서 81,000개도 한 번씩 비교했다. 312개는 기본 HTML 화면이 받지 않는 블록 자식의 자동 여백이라 오류로 끝났고, 나머지는 모두 Chrome과 같았다. 이 문서들은 저장하지 않았다.

## 남은 차이

- `flex-basis`와 최소·최대 크기에 쓴 크기 키워드는 거부한다. 일반 블록의 자식에 지정한 자동 여백은 [C14.19](../block-auto-margin/README.md)에서 지원한다.
- Flex가 Grid의 직접 항목인 경우와 안쪽 Grid에 있는 백분율 이미지는 오류로 보고한다.
- `position`과 `z-index`를 다루는 별도 화면에서 줄이 바뀐 역방향 Flex의 그리는 순서는 이번에 바꾸지 않았다. 이 차이는 [C12.4](../c12-4-flex-line-order-2026-12-23/README.md)에서 고쳤다.

실기기와 하드웨어 GPU, 모바일 화면의 실제 터치 입력은 이번 범위에 포함하지 않았다.
