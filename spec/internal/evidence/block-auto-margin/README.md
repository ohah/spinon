# 자동 여백과 백분율 여백

[계획](../../../../plan/c14-19-block-auto-margin.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#자동-여백과-백분율-여백) · [검사 기록](checks.log)

첫 카드의 여백은 `margin:0 auto`라 행의 가운데에 있다. `margin:0 0 0 auto`로 바꾸면 카드와 안쪽 상자가 오른쪽으로 92px 움직인다. 나머지 상자는 그대로다.

![첫 카드의 여백을 바꾸기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 비교 조건 | 구현 전에 다른 조건 | 구현 후에 다른 조건 |
| --- | ---: | ---: |
| 여백·크기·부모 조합 2,565개 | 2,185 | 0 |
| 무작위 문서 400개 | 359 | 0 |

위 값은 고정 글꼴을 쓰는 호스트 런타임에서 비교한 결과다. 구현 전의 값에는 레이아웃 오류로 끝난 2,437개가 들어 있다.

- 둘째 행은 `max-width:240px`인 블록을 가운데에 놓았다. 안쪽 버튼은 `margin-left:auto`라 오른쪽에 붙고, 너비가 50%인 카드는 가운데에 있다.
- 셋째 행의 이미지도 가운데에 놓인다.
- 넷째 행의 카드는 부모보다 40px 넓다. 남은 공간이 없으므로 자동 여백은 0이 되고 오른쪽으로 넘친다.
- 다섯째 행의 카드 두 장은 오른쪽 여백이 각각 24px과 -8px이다. 둘째 카드는 행의 오른쪽으로 8px 나간다.
- 여덟째 행의 카드는 내용으로 너비를 정한다. 가장 넓은 상자가 90px이고, 나머지 상자는 그 너비 안에서 자동 여백만큼 밀린다.
- 마지막 행의 첫 카드는 여백과 안쪽 여백이 행 너비 304px의 5%인 15.2px이다. 둘째 카드는 안쪽 상자의 여백 10%를 0으로 보고 너비를 80px로 정한다. 배치할 때는 내용 너비 60px의 10%인 6px만큼 밀리므로 상자가 오른쪽 안쪽 여백까지 나온다.
- 모바일 화면에서는 색 경계에서 2 CSS px 넘게 떨어진 지점을 화면마다 10만 곳 넘게 비교했다. RGB 값의 차이는 모두 3 이하였다. 본문 글자와 이미지 안쪽은 이 비교에 넣지 않았다.
- [HTML](../../../../tests/fixtures/css/c14/block-auto-margin.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c14/block-auto-margin-update.js)로 첫 카드의 스타일을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 문서와 렌더 트리의 리비전은 각각 2와 3이다. 두 상태 모두 상자 49개, 이미지 1개와 텍스트 1개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-block-auto-margin.mjs`를 실행하면 Chrome으로 [두 상태의 상자 45개](../../../../tests/fixtures/css/references/block-auto-margin.json)와 [조건 2,965개](../../../../tests/fixtures/css/references/block-auto-margin-cases.json)를 다시 측정한다. 무작위 문서는 [시드가 고정된 생성기](../../../../tools/css-reference/flex-tree-samples.mjs)로 만들어 실행할 때마다 같다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::auto_margins`로 [호스트 비교](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/auto_margins.rs)를 실행한다. 카드와 부모, 카드 안의 모든 상자와 줄의 기준선을 0.1 CSS px 이내에서 비교하고, 두 상태에서 상자 13개의 입력 대상을 확인한다. 규칙 10개를 하나씩 틀리게 바꿨을 때 매번 실패했다.
3. `node --test tools/css-reference/block-auto-margin.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/block-auto-margin.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 중복 조건과 달라진 무작위 문서를 별도 사본에 주입해 검사가 실패하는지 확인했다.

구현하는 동안 다른 시드의 문서 21,700개를 한 번씩 더 비교했다. 자동 여백과 백분율 여백을 섞은 15,400개 중 6개, 여백 겹침만 모은 6,300개 중 14개가 0.1px 기준을 벗어났다. 뒤의 14개는 0.15px 이하이며, Chrome이 좌표를 1/64px 단위로 버리면서 쌓인 차이다. 앞의 6개는 아래에 정리했다. 이 문서들은 저장하지 않았다.

## 남은 차이

- Grid 항목의 여백과 `html`의 여백은 px 길이도 거부한다.
- 안쪽 Flex의 너비가 배치 도중에 바뀌면 Chrome 159는 늘린 항목의 높이에서 바뀌기 전 너비로 계산한 백분율 여백을 뺀다. 위치는 바뀐 너비로 계산하므로 항목이 줄 밖으로 넘친다. Spinon은 두 값을 같은 너비로 계산하며 이 차이는 따라 하지 않는다. 6개 중 3개가 여기에 해당한다.
- 높이가 정해지지 않은 `flex-flow:column wrap`에 `max-width`가 백분율인 이미지가 있으면, 내용으로 너비를 정할 때 Chrome은 한 줄, Spinon은 두 줄로 나눈다. 여백과 상관없는 기존 차이이며 6개 중 2개다.
- 나머지 1개는 항목이 한 줄에 딱 맞는 문서다. Chrome은 1/64px 단위로 버린 값을 더해 줄을 나누고 Spinon은 나누지 않는다.

실기기와 하드웨어 GPU, 모바일 화면의 실제 터치 입력은 이번 범위에 포함하지 않았다.
