# C14 · 내재 크기와 대체 요소 기초 계획

## 목표

CSS intrinsic sizing과 replaced element sizing을 작은 비교 가능한 단계로 구현한다. 상위 C14는 S02 입력 revision, U05 이미지 자원·측정, C15 실제 텍스트 측정, X16 적합성 증거가 모두 준비되기 전까지 미완료로 유지한다. 이 계획의 첫 단계는 그중 layout 계산기에 이미지 자연 크기를 전달하는 revision-stamped 측정 입력만 다룬다.

출시 전 내부 인터페이스와 crate 숫자 버전은 `0.1.0`을 유지한다. 이 계획과 첫 단계는 공개 CSS 지원 선언이 아니다.

## 단계별 범위

단계 번호와 완료 여부는 [구현 상태 대장](../spec/STATUS.md#css-구현-체크리스트)에서 관리한다. 아래에는 비교할 동작과 입력만 정리한다.

| 단계 | 확인할 동작 |
| --- | --- |
| C14.1 | HTML 이미지의 자연 크기를 문서 및 측정 리비전에 연결한다. [실행 중인 V8 문서에서 측정](c14-1-live-v8-image-measurement.md)한다. |
| C14.2 | [자연 비율과 대체 크기](c14-2-image-ratio-sizing.md)에 따라 한 축 지정과 최소·최대 크기 충돌을 처리한다. |
| C14.3 | [내재 크기와 백분율](c14-3-image-intrinsic-contributions.md)을 Block, Flex, 고정 트랙 Grid에서 비교한다. |
| C14.4 | [HTML 이미지의 너비와 높이](c14-4-image-dimensions.md)를 CSS보다 먼저 적용한다. |
| C14.5 | [Grid 안의 이미지 백분율](c14-5-grid-image-percent.md)을 이미지가 배정된 영역에 맞춘다. |
| C14.6 | [CSS 비율과 자연 비율](c14-6-image-ratio.md)을 구분한다. |
| C14.7 | [비율과 길이 제한](c14-7-image-ratio-limits.md)을 함께 적용한다. |
| C14.8 | [백분율 제한](c14-8-image-percent-limits.md)에서 부모 크기가 알려지지 않은 축과 0인 축을 구분한다. |
| C14.9 | [최소·최대 크기 계산식](c14-9-image-math-limits.md)의 백분율 기준과 비율을 반대 축에 적용하는 순서를 확인한다. |
| C14.10 | [이미지 너비와 높이의 계산식](c14-10-image-size-math.md)을 부모 콘텐츠와 Grid 영역에 맞춰 평가한다. 미정인 높이와 0, 테두리의 최소 크기, 한 축과 두 축 지정을 구분한다. |
| C14.11 | [텍스트와 버튼의 내재 너비](c14-11-text-intrinsic-width.md)를 실제 글꼴로 계산한다. 일반 블록과 가로·세로 Flex에서 줄 수와 형제 위치를 비교한다. |
| C14.12 | [인라인 문단의 내재 너비](c14-12-inline-intrinsic-width.md)를 계산한다. 한 단어 안의 태그 경계, 서로 다른 글자 크기와 색, 숨긴 자식, 형제의 이동과 터치 영역을 비교한다. |
| C14.13 | [문단과 버튼의 내재 높이](c14-13-text-intrinsic-height.md)를 최종 줄 배치로 계산한다. 자동 높이와 늘림, 크기 제한, 세로 Flex 수축을 구분한다. |
| C14.14 | [블록과 이미지를 담은 상자의 내재 크기](c14-14-block-intrinsic-size.md)를 자식의 최소·최대 너비로 계산한다. 정해진 너비로 백분율 자식과 줄을 다시 배치하고 형제의 이동을 비교한다. |
| C14.15 | [버튼 내용의 세로 가운데 정렬](c14-15-button-content-alignment.md)을 구현한다. 버튼이 내용보다 높을 때 글자와 안쪽 블록, 기준선의 위치를 비교하고 넘치는 내용은 위에서 시작하는지 확인한다. |
| C14.16 | [낮은 상자와 `overflow:hidden`](c14-16-overflow-box-size.md)을 구현한다. 줄보다 낮은 상자에서 넘치는 글자, 숨기는 Flex 항목의 최소 크기와 기준선, 자식과 글자를 자르는 범위를 비교한다. |
| C14.17 | [넘친 내용과 그리는 순서](c14-17-paint-phases.md)를 맞춘다. 블록의 배경을 모두 그린 뒤 글자, 이미지와 Flex·Grid 항목을 그리고, 입력도 위에 보이는 쪽이 받는지 비교한다. |
| C14.18 | [Flex 컨테이너의 크기와 줄 정렬](c14-18-flex-container-size.md)을 맞춘다. 컨테이너의 크기 키워드와 최소·최대 크기, 줄을 나눈 세로 Flex, 넘친 항목의 정렬과 기준선, 안쪽 Flex의 이미지를 무작위로 겹친 문서와 함께 비교한다. |
| C14.19 | [자동 여백과 백분율 여백](c14-19-block-auto-margin.md)을 맞춘다. 가운데에 놓은 블록과 이미지, 부모보다 넓은 상자, 내용으로 너비를 정하는 부모 안의 백분율 여백을 비교한다. |

상위 C14를 닫기 전에 확인할 작업이 남아 있다.

- 버튼과 폼 컨트롤의 기본 외형 및 입력 시 크기 변화를 C15, U04, S07과 함께 확인한다.
- U05와 S02의 문서 소유 규칙에 맞춰 네트워크 오류, 캐시, 비동기 자원 교체 및 재계산을 확인하고 X16의 적합성 사례에 연결한다.

이하의 비교 입력과 제외 범위는 최초 C14.1 측정 단계에 해당한다. 기본 HTML 앱의 현재 동작은 [내부 계약 0081](../spec/internal/0081-c04-12-root-html-default-runtime.md)에서 설명한다.

## C14.1 범위

- 입력은 source `LayoutSourceRevision`, document-scoped measurement revision, `NodeId → (natural width, natural height)` map을 함께 가진 immutable measurement snapshot이다. generic `LayoutInput`은 DOM tag나 resource state를 보유하지 않으므로 측정 snapshot은 별도 계산 인자로 Taffy에 전달한다. 엔진은 source·node·leaf·axis·값을 검증하고 output revision에 측정 revision을 기록한다. `spinon-style-to-layout`은 HostDocument의 HTML `img`를 식별해 auto/auto 누락과 partial-auto 범위를 사전 검사한다. 두 길이는 density 보정을 끝낸 CSS px이며 양의 유한값이어야 한다. 향후 U05가 decoder 측정 결과를 이 경계에 연결한다. map에는 현재 CSS size와 무관하게 decoder가 가진 모든 HTML image의 자연 크기가 들어갈 수 있다.
- 대상은 연결된 HTML namespace의 `img` leaf뿐이다. 현재 단계는 CSS `width:auto;height:auto`만 측정한다. 한 축이 지정된 경우, `aspect-ratio`, natural ratio 전용 이미지, intrinsic keyword, CSS math, `<input>`, `<video>`, SVG `<image>`는 명시적으로 지원하지 않는다.
- 보이는 `img`에서 양 축이 auto인데 측정값이 없으면 0 크기로 진행하지 않고 node를 식별하는 오류를 반환한다. 양 축이 모두 definite이면 측정값은 layout 결과에 영향을 주지 않는다. 한 축만 auto이면 measurement 유무와 관계없이 ratio 계산이 필요한 현재 미지원 경로로 거부한다. `display:none` 또는 숨겨진 조상 아래의 이미지는 크기 측정을 요구하지 않는다.
- 측정값은 콘텐츠 크기다. `box-sizing`, padding, border와 min/max clamp는 기존 Taffy 계산 한 번에 적용한다. 측정 단계에서 frame 크기로 변환하거나 간격을 두 번 더하지 않는다.
- 한 측정 revision은 document generation 안에서 단조 증가하며 모든 surface가 공유한다. `checked_next()`가 소진되면 실패하고 wrap하지 않는다. 문서·스타일·환경 revision과 별도로 `LayoutInputRevision`과 `CurrentLayoutInputs`에 보존해, 자원 크기 갱신 뒤 이전 layout 결과의 admission을 막는다. 측정 source가 다른 generation에서 복사된 snapshot도 거부한다.
- 기존 스타일 projection API는 측정 snapshot 없이 실행한다. 보이는 `img` 두 축이 auto인 입력은 새 overload가 측정값을 제공해야 성공한다. 이전 호출이 조용히 0 크기로 성공하도록 두지 않는다.

## C14.1 제외 범위

텍스트 노드, 글꼴 측정과 shaping, 버튼·폼 컨트롤 UA 크기, CSS `min-content`·`max-content`·`fit-content`, intrinsic aspect ratio, 한 축이 지정된 replaced sizing, 이미지 decode·캐시·로딩·실패 UI, `object-fit`·`object-position`, SVG image, video/canvas/input sizing, async relayout scheduling, 공개 API/CSS 지원 및 전체 WPT 적합성은 포함하지 않는다. 이 단계 통과로 C14, C15, U05 또는 X16 완료를 표시하지 않는다.

## C14.1 비교 기준과 판정

- HTML fixture: [replaced-auto-size.html](../tests/fixtures/css/c14/replaced-auto-size.html), inventory: [replaced-auto-size-inventory.json](../tests/fixtures/css/c14/replaced-auto-size-inventory.json).
- 구현 전 관찰은 agent-browser가 연 로컬 fixture의 `HTMLImageElement.naturalWidth`, `naturalHeight`, `getBoundingClientRect()` 값이다. 실행 브라우저는 Google Chrome `155.0.8059.40`이다. 이는 저장소의 기존 Chrome 154 고정 fixture와 다른 capture이며, 이 제한을 [사전 비교 근거](../spec/internal/evidence/c14-1-replaced-intrinsic-inputs-precomparison-2026-10-14.md)에 기록한다.
- oracle의 핵심 case는 natural size `24×16 CSS px`, CSS width·height `auto`, 관찰 frame `24×16 CSS px`다. 레이아웃 계산에 들어가는 측정 map은 같은 CSS px 크기를 담고, 구현 결과의 frame 네 필드는 각각 절대 오차 `0.5 CSS px` 이하이어야 한다.
- 비교 전에 예상값은 `naturalWidth=24`, `naturalHeight=16`, 양쪽 auto의 used frame `24×16`으로 고정한다. 화면 DPR을 CSS px로 잘못 전달하거나 padding을 두 번 더하면 실패다. width-only `48×32`, height-only `36×24` observation은 후속 ratio 범위의 경계 자료이며 C14.1 성공 분모에 넣지 않는다.
- Android/iOS 시뮬레이터는 runtime adapter를 실제 호출하는 fixture가 준비된 경우에만 통합 smoke에 사용한다. 앱이 이 측정 snapshot을 아직 만들 수 없다면 시뮬레이터 표시는 C14.1의 증거로 과장하지 않는다. 실기기는 요구하지 않는다. GPU queue 또는 실제 표시 시점에서의 stale 폐기는 현재 S02 계약 밖이며 이 단계의 admission gate 통과로 주장하지 않는다.

## C14.1 구현 순서와 검증

1. [프로젝트 규칙](../docs/project-rules.md#변경-전후의-적대적-검증)에 따라 측정값의 출처, 누락과 갱신 순서에 대한 계획을 검토한다.
2. core에 document-scoped `IntrinsicSizeRevision`을 추가한다. overflow 시 wrap하거나 재사용하지 않는다.
3. `LayoutInputRevision`, 현재 입력 gate, layout input에 측정 revision을 보존한다. 오래된 measurement revision을 가진 output은 static snapshot admission에서 거부한다.
4. `TaffyLayoutEngine::compute_with_intrinsic_size_snapshot`에 generic leaf-measurement map을 전달한다. 엔진은 source/generation 불일치, unknown node, 비-leaf, partial-auto 축, 0·음수·NaN·무한 측정값을 명시적 오류로 처리한다. style-to-layout HostDocument preflight는 map key가 HTML image인지, 보이는 auto/auto image의 누락, hidden ancestor와 fixed/fixed image를 검사한다. 두 축이 definite인 image의 natural size는 무시한다. 중간 map 생성에서 같은 NodeId가 중복되면 덮어쓰지 않고 오류로 처리한다.
5. 최초 비교에 사용한 Taffy `0.14.0`의 리프 측정 함수에 자연 크기를 전달하고 `item_is_replaced` 표지를 켜 일반 Block의 auto 폭 stretch가 측정 너비를 덮지 않게 한다. box edge·min/max가 한 번만 적용되는지와 Flex auto basis에서 같은 측정값이 쓰이는지 시험한다.
6. `spinon-style-to-layout`에 revision-stamped intrinsic input overload를 추가하고 기존 runtime overload는 빈 측정 snapshot으로 위임한다.
7. Chrome fixture reference를 검증하고 Rust HostDocument→Stylo→Taffy 결과를 node별로 비교한다. 회귀·부정 입력을 포함한다.
8. 구현 뒤 경계 조건과 실패 경로를 검토하고 결함을 수정하면 영향을 받은 검사를 다시 실행한다.
9. 내부 인터페이스 0009, S02 현재 입력 gate 문서, C14 상태와 증거 인덱스를 갱신한다. 공개 지원 완료 표시는 하지 않는다.
10. 최종 변경분이 검증한 범위와 일치하는지 확인한 뒤 [Git 규칙](../docs/project-rules.md#git과-문서-배포)을 따른다.

## C14.1 완료 판정

- source generation을 포함한 natural size snapshot과 독립적인 measurement revision이 layout input/output/current-input gate를 함께 통과한다.
- 양 축 auto인 HTML `img`는 제공된 natural size로 CSS px frame을 얻고, 누락되거나 지원 밖인 경계는 명시적 오류를 낸다.
- CSS px/DPR, padding, box sizing, min/max clamp, flex auto basis, hidden subtree, generation mismatch, resource size revision 갱신과 stale snapshot 거부를 분리해서 확인한다.
- `cargo fmt`, 영향 crate의 focused tests, workspace lint/build에 대해 실행한 결과와 실패 원인을 기록한다. 실행하지 않은 시뮬레이터·기기·WPT는 미검증으로 남긴다.
- 계획과 구현 검토에서 미해결 P1/P2 결함이 없다. 구현 근거와 문서를 같은 변경에 포함한다.
- C14, C15, U05, X16은 모두 미완료 상태로 유지한다.
