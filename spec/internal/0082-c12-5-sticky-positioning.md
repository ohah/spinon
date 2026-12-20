# 0082 · C12.5 제한 sticky positioning

**문서 ID:** `0082` · **내부 계약 숫자 버전:** `0.1.0` 고정 · **상태:** 검증 빌드에 제한 구현 병합, 전체 미완료 · **공개 API:** 아님

`0082`는 문서 ID이며 제품·호환성 버전이 아니다. 이 문서는 `position: sticky` 전체 CSS 지원 또는 C12 전체 완료를 선언하지 않는다. 동작 범위, precomparison, 제한 profile과 남은 경계는 [구현 계획](../../plan/c12-5-sticky-positioning.md), [계획 검토 20개](./evidence/c12-5-sticky-plan-review-20-2026-10-26.md), [Chrome 사전 비교](./evidence/c12-5-sticky-precomparison-2026-10-26/README.md) 및 같은 evidence directory의 browser observation JSON에 결합한다.

## 범위와 선행 조건

이 계약은 C13.2의 immutable `RuntimeRenderSnapshot`, `RuntimeScrollContainer`, `ScrollStateRevision`, scroll offset request 및 paint/hit-test clip ancestry를 재사용해 각 sticky 블록과 그 안의 허용된 자손을 지정한 축마다 이동하는 내부 fixture profile을 정의한다. C13.2 scroll state/clip의 의미를 다시 정의하거나 공개 CSSOM/API를 추가하지 않는다.

C12.5는 C12.4의 쌓임 순서와 C13.2의 스크롤 정보를 함께 사용한다. [스타일 변환](../../crates/spinon-style-to-layout/src/projection/style_values.rs)과 [쌓임 트리 생성](../../crates/spinon-style-to-render/src/stacking/build.rs)은 `c12-5-sticky-fixture-test`를 켜고 `RuntimeBlockFlexOverflowClipV1`을 사용할 때만 아래 조건의 sticky를 허용한다. 기본 빌드와 `RuntimeBlockFlexStackingV1`은 sticky를 거부한다.

## 허용 profile

- `horizontal-tb`, LTR, Block root, 요소-only layout/paint tree.
- 각 고정 블록의 계산값은 `position:sticky`이며 `top`, `bottom`, `left`, `right` 중 한 방향 이상이 음수를 포함한 유한한 절대 길이 또는 백분율이어야 한다. 지정하지 않은 방향은 `auto`다.
- 고정 블록의 부모는 static, relative 또는 sticky 블록이며 sticky box는 in-flow layout frame을 유지한다. 부모의 used border/padding은 허용하며 하한은 부모 border-box가 아닌 content edge다. 선택한 축의 양 끝 두께, 합, 콘텐츠 크기는 finite·nonnegative여야 하고 content box가 sticky box보다 작거나 뒤집히면 fail closed한다.
- 가장 가까운 스크롤 조상의 해당 축은 `auto` 또는 `scroll`이고 이동 범위가 양수여야 한다. 좌우는 `overflow-x`, 위아래는 `overflow-y`를 검사한다. 바깥 조상의 스크롤은 블록과 기준선을 함께 이동시킨다. 가장 가까운 조상의 스크롤은 블록의 정상 위치에만 반영한다.
- 오른쪽을 지정하면 `margin-left:auto`를 허용한다. 좌우를 함께 지정하면 수평 여백을 모두 `auto`로 설정해 가운데 정렬할 수도 있다. 그 외 고정 상자의 여백은 0이어야 하며 containing block과 scrollport 안에 들어갈 수 있는 크기여야 한다. 모든 coordinate, offset, used edge, sum과 result는 finite CSS px여야 한다.
- 자손을 표시하는 sticky는 너비와 높이가 양수여야 한다. sticky와 그 자손의 display는 block 또는 flow-root다. 양 축 overflow는 visible 또는 clip을 허용하고, static·relative 자손은 auto 또는 scroll도 허용한다. 자손의 position은 static, relative 또는 sticky여야 한다. 일반 블록 자손의 스크롤 영역 안에 또 다른 고정 요소를 둘 수 있다. 텍스트는 제외한다.
- normal frame, containing-block frame, nearest scrollport, current `ScrollStateRevision`이 하나의 동일한 snapshot에 속해야 한다. 일부 box·clip·hit-test만 새 revision으로 게시하지 않는다.

다른 writing mode/direction, inline/text/Grid/Flex/replaced/table/anonymous content, unsupported ancestor containing-block effect, transforms/contain/filter, unsupported CSS source/at-rule, 서로 다른 축의 스크롤 소유자 불일치, `calc()` inset, zero-range/no scroll owner, hidden 조상 또는 고정 하위 트리 밖의 clip 조상은 성공 profile에서 거부한다. 입력을 거부할 때는 가능하면 `NodeId`, source, property와 actual computed value를 전달한다.

## 백분율 거리

[배치 어댑터](../../crates/spinon-style-to-layout/src/sticky.rs)의 `sticky_insets(style)`가 반환하는 각 `StickyInset`은 `StickyDistance::LengthPx` 또는 `StickyDistance::Percentage`를 담는다. 예를 들어 `25%`는 0.25로 남고 `0%`도 지정한 방향에 해당한다. `auto`만 생략한다.

[그리기 어댑터](../../crates/spinon-style-to-render/src/stacking/sticky.rs)는 가장 가까운 스크롤 영역의 테두리 안쪽 너비 또는 높이에서 그 축의 양쪽 사용 패딩을 뺀 뒤 비율을 곱한다. 이 결과를 `RuntimeStickyConstraint`에 CSS px로 전달한다. 예를 들어 너비 256px에서 좌우 패딩이 3px, 9px이면 `left:25%`는 61px다. 거리가 100%를 넘어도 부모 콘텐츠 경계를 적용한다. 스크롤 콘텐츠 크기를 정할 수 없으면 `InvalidFrame`, 기준 길이가 음수이거나 곱셈 결과가 유한하지 않으면 해당 속성의 `UnsupportedComputedValue`로 거부한다.

[주 장면과 추가 조건](../../plan/c12-5-sticky-percent.md)은 호스트에서 확인했다. 고정 거리의 소수 처리는 길이와 백분율에 동일하게 적용한다. [입력 조회](../../crates/spinon-render/src/runtime/snapshot/hit_test.rs)에서 고정 상자와 일반 상자의 소수 경계 191곳을 Chrome과 비교했다.

검증 전용 `spinon_runtime_gpu_host_eval_c12_5_sticky_percent_fixture`는 네 방향 고정과 같은 호스트 수명, 출력 버퍼, 시간 제한과 오류 규칙을 따른다. `spinonC125SetPercent()`로 위·왼쪽·오른쪽은 25%, 아래는 50%를 지정한다. Android는 고정 경로에 `spinon_c125_percent`를, iOS는 `--spinon-c125-percent`를 함께 지정한다. [두 앱의 실행 자료](./evidence/c12-5-sticky-percent-2026-12-20/README.md)는 `descendant_matrix`와 `percent_matrix`의 성공 여부, 27개 상태 중 마지막 화면의 색상, 경로 누락과 장면 충돌의 거부를 확인한다.

## 음수 거리

[음수 거리 예제](../../tests/fixtures/css/c12/position-sticky-negative.html)의 고정 블록은 `top:-12px;bottom:-12px;left:-25%;right:-18px`을 사용한다. `sticky_insets`는 부호와 단위를 보존한다. 렌더링 제약으로 변환할 때 CSS px로 길이를 구한 뒤 1/64 CSS px보다 작은 부분을 0 방향으로 자른다. 예를 들어 높이 132px에서 `top:-10%`의 고정 거리는 −13.1875px이다.

[`RuntimeStickyConstraint`](../../crates/spinon-render/src/runtime/scroll/sticky/constraint.rs)는 음수인 `inset`을 그대로 보존한다. 고정 기준선이 스크롤 영역 바깥으로 나가도 부모 콘텐츠 경계와 입력·그리기의 잘림 영역은 유지한다. [비교 조건과 실행 근거](../../plan/c12-5-sticky-negative.md)를 따른다.

검증 전용 `spinon_runtime_gpu_host_eval_c12_5_sticky_negative_fixture`는 백분율 고정과 같은 수명·출력 버퍼·시간 제한·오류 규칙을 따른다. 고정 경로와 함께 Android는 `spinon_c125_negative`, iOS는 `--spinon-c125-negative`를 지정한다. `spinonC125SetNegative()`로 음수 거리를 적용한다. 앱은 `descendant_matrix`와 `negative_matrix`가 모두 `passed`인지 확인한다. [두 앱의 실행 근거](./evidence/c12-5-sticky-negative-2026-12-20/README.md)는 마지막 장면의 잘림 경계, 보이는 면적과 Android PixelCopy 및 iOS 합성 전 Metal 표본을 포함한다.

## 고정 상자의 패딩과 테두리

[고정 상자 예제](../../tests/fixtures/css/c12/position-sticky-box-edges.html)에서 위치를 제한할 때는 테두리 바깥 크기를 쓴다. 고정 상자의 패딩과 테두리는 그 안의 자식 위치에 반영한다. 스크롤 영역의 고정 기준선에 다시 더하지 않는다. 백분율 패딩은 위아래도 부모 콘텐츠 너비 기준이다. 불투명 단색 실선의 두께와 색은 기존 그리기 경로를 사용한다.

[두께 검증](../../crates/spinon-style-to-render/src/stacking/sticky/box_edges.rs)은 계산된 면별 값과 배치에 사용한 값이 일치하는지 확인한다. 비유한 두께, 음수, 테두리 색 누락, 두께의 합이 바깥 크기를 넘는 경우에는 스냅샷을 거부한다. [비교 조건과 오차 범위](../../plan/c12-5-sticky-box-edges.md)는 패딩을 포함한 크기를 지정하는 경우와 콘텐츠 크기를 지정하는 경우를 모두 다룬다.

검증 전용 `spinon_runtime_gpu_host_eval_c12_5_sticky_edges_fixture`는 음수 거리 고정과 같은 수명·출력 버퍼·시간 제한·오류 규칙을 따른다. 고정 경로와 함께 Android는 `spinon_c125_edges`, iOS는 `--spinon-c125-edges`를 지정한다. `spinonC125SetEdges()`는 네 방향으로 고정한 상자에 패딩과 테두리를 지정한다. 앱은 `descendant_matrix`와 `edges_matrix`가 모두 `passed`인지 확인한다. [두 앱의 실행 자료](./evidence/c12-5-sticky-box-edges-2026-12-20/README.md)에서 왼쪽 테두리와 손자의 색을 Android PixelCopy 및 iOS 합성 전 Metal 표본으로 확인했다.

iOS 검증 빌드에서는 그리기가 취소될 때 `status=-12 readback=discarded`이면 표본을 다시 요청한다. 그리기 전에 중단해 해당 표시가 없으면 대기 중인 요청을 유지한다. 세 번 재시도한 뒤에도 취소되면 `draw-superseded`로 실패한다. 잘못된 색상이나 누락된 표본에는 재시도를 적용하지 않는다. 환경 갱신의 `status=-12`는 이미 교체된 화면 요청인지 확인한 뒤 처리하고, 현재 요청이면 오류로 보고한다. [취소 경로 비교](./evidence/c12-5-sticky-box-edges-2026-12-20/superseded.log)에는 최초 실패와 임시 빌드에서 재현한 취소가 구분되어 있다.

## 계산 및 scroll snapshot

Layout은 sticky box를 normal-flow box로 계산해 line/Block sizing과 sibling placement를 유지한다. 성공 profile에서 computed `Sticky`를 임의로 `Static` 성공 결과로 소비하지 않는다. C12.5 adapter는 sticky identity와 각 물리 방향과 거리를 style/layout boundary를 넘어 보존한다. Renderer는 원본 frame, nearest scroll owner, containing-block border-box frame, 선택한 축의 콘텐츠 시작·끝 거리, parent lineage 및 sticky inset을 `RuntimeScrollRenderMetadata` 또는 이에 준하는 immutable metadata에 저장한다.

각 scroll state update에서 renderer는 base layout frame에서 nearest·outer scroll offsets를 합산해 정상 visual frame과 containing-block visual bound를 구한다. nearest scrollport의 sticky top threshold는 border-inside scrollport origin을 farther scroll offsets만큼 이동한 뒤, pinned Chrome fixture에서 관찰한 padding 시작을 반영한다:

```text
sticky_threshold_y = scrollport_y - farther_scroll_y + padding_top + computed_top_inset
```

여기서 `scrollport_y`는 C13.2에서 보관한 테두리 안쪽의 원래 상단이고, `farther_scroll_y`는 가장 가까운 스크롤 영역을 제외한 바깥 조상의 세로 스크롤 합이다. 실제 `position:sticky` box는 nearest owner의 자기 scroll offset을 threshold origin에 적용하지 않으며, farther scrolling ancestor의 이동은 scrollport와 box 양쪽에 공통으로 적용한다.

제한된 top-only, fitting-box profile의 visual top은 normal top이 threshold보다 위로 올라갈 때 threshold까지 내려가며, containing block의 visual content bottom에 box가 닿을 때 bottom bound가 우선해 다시 위로 밀린다. 계산은 `border_box.bottom - border_bottom - padding_bottom - ancestor_scroll_y`를 사용한다. content top/bottom edge, box size, scroll offset이 누락되거나 non-finite이거나 content height가 0 이하/box보다 작으면 전체 snapshot을 거부한다. target frame, clip과 hit-test geometry는 같은 adjusted sticky frame 및 scroll revision을 사용한다. `position:sticky`는 `z-index:auto`에서도 stacking context를 생성하므로 C12.4 context tree에 별도 node를 만든다.

구체 fixture 기준은 [Chrome JSON](./evidence/c12-5-sticky-precomparison-2026-10-26/chrome156-observation.json)에 둔다. 고정 scene의 기본 parent는 initial sticky top 118px, outer scroll 24/inner 0일 때 top 94px, inner scroll 20일 때 98px, inner scroll 36–160px일 때 top 90px, inner scroll 212px일 때 border-box parent의 content edge와 일치하는 top 54px다. 추가 [parent padding/border fixture](../../tests/fixtures/css/c12/position-sticky-parent-content-edge.html)는 부모 `padding-bottom:12px; border-bottom:2px`에서 section border box bottom 82px, content edge 68px, sticky top 40px를 요구하며 `(200,78)`의 hit target은 section이다. section CSS background에 따른 픽셀 기대값은 `(245,245,245,255)`다. 이 수치는 해당 고정 fixture에만 적용되며 일반 공식 값 목록이 아니다.

### 아래쪽 고정

[하단 예제](../../tests/fixtures/css/c12/position-sticky-bottom.html)에서는 스크롤 상자 테두리 안쪽 하단에서 바깥 스크롤량과 아래쪽 패딩, `bottom` 거리, 블록 높이를 뺀 값이 상단 위치의 한계다. 정상 위치가 이보다 낮을 때 블록을 위로 이동한다. 이때 부모 콘텐츠 상단보다 위로 올라갈 수 없다.

```text
limit = scrollport_y + scrollport_height - farther_scroll_y - padding_bottom - bottom - height
sticky_y = max(parent_content_top, min(normal_y, limit))
```

배치와 그리기는 `sticky_insets`로 위·아래·왼쪽·오른쪽 순서의 값을 검증한다. `RuntimeStickyConstraint::new`는 상단용이다. `RuntimeStickyConstraint::for_edge`는 `RuntimeStickyEdge`의 Top, Bottom, Left, Right 중 하나와 해당 축의 부모 콘텐츠 시작·끝 거리, 스크롤 영역의 패딩과 고정 거리를 받는다. 검증 전용 `edge_css_px(edge)`는 지정한 방향의 패딩과 고정 거리 쌍을 반환하며 `auto`이면 `None`이다. 유효하지 않은 조합은 해당 속성의 오류로 반환한다.

검증 전용 `spinon_runtime_gpu_host_eval_c12_5_sticky_bottom_fixture`의 호스트 수명, 제한 시간, 버퍼와 오류 규칙은 형제 장면과 같다. 기존 자손 장면을 확인하고 [Chrome의 14개 상태](../../tests/fixtures/css/references/c12-5-sticky-bottom.json)를 모두 통과하면 `bottom_matrix`에 `passed`를 기록한다. [모바일 실행 기록](./evidence/c12-5-sticky-bottom-2026-12-20/README.md)에서 Android와 iOS의 실행 인자 및 표면 색을 확인할 수 있다. 자손, 형제, 하단, 왼쪽, 오른쪽, 중첩, 독립 스크롤, 안쪽 고정, 네 방향 고정, 백분율 고정, 음수 거리 고정, 패딩과 테두리가 있는 고정 장면 중 한 번에 하나만 지정한다.

### 왼쪽 고정

[왼쪽 예제](../../tests/fixtures/css/c12/position-sticky-left.html)는 `position:sticky; left:8px`인 폭 100px의 블록이다. 왼쪽 기준선은 스크롤 영역 테두리 안쪽에서 왼쪽 패딩과 거리를 더해 구한다. 부모의 콘텐츠 오른쪽에서 블록 너비를 뺀 값을 초과할 수 없다. 세로 좌표에는 일반 스크롤만 적용한다.

```text
limit = scrollport_x - farther_scroll_x + padding_left + left
sticky_x = min(parent_content_right - width, max(normal_x, limit))
```

자손과 내부 잘림에는 `sticky_x - normal_x`를 한 번만 더한다. 가로 범위가 없거나 부모 콘텐츠 또는 스크롤 영역보다 상자가 넓으면 `UnsupportedComputedValue`를 반환한다. 유효하지 않은 렌더 제약은 `InvalidScrollState`로 거부한다. [Rust 호스트 검사](../../crates/spinon-style-to-render/src/stacking/tests/c12_5_sticky_descendants/horizontal.rs)에서 [Chrome 159의 16개 상태](../../tests/fixtures/css/references/c12-5-sticky-left.json)와 상자 112개, 입력 240곳, 실제 이동량과 원점 복귀를 확인했다.

검증 전용 `spinon_runtime_gpu_host_eval_c12_5_sticky_left_fixture`는 기존 하단 함수와 같은 호스트와 제한 시간, 출력 버퍼를 받는다. 자손 검사 뒤 `spinonC125SetLeft()`로 스타일을 바꾸고 각 상태에서 바깥 x·y와 안쪽 x·y를 지정한다. 네 값이 누락되거나 실제 이동량, 좌표 또는 입력 대상이 다르면 레이아웃 오류를 반환한다. 성공 시 `left_matrix`와 `descendant_matrix`는 `passed`다. Android는 `spinon_c125_left`, iOS는 `--spinon-c125-left`를 기존 고정 장면 옵션과 함께 사용한다. [두 앱의 실행 기록](./evidence/c12-5-sticky-left-2026-12-20/README.md)에 최종 표면과 배경색 차이를 기록했다.

### 오른쪽 고정

[오른쪽 예제](../../tests/fixtures/css/c12/position-sticky-right.html)는 `right:8px`과 `margin-left:auto`를 사용한다. 배치가 정한 원래 x에서 왼쪽으로 보정하되 부모 콘텐츠의 왼쪽을 넘지 않는다. 바깥 스크롤의 이동량은 기준선에 한 번 적용한다. 아래 식에서 부모 콘텐츠 좌표와 일반 배치 좌표는 스크롤을 반영한 값이다.

```text
limit = scrollport_x + scrollport_width - farther_scroll_x - padding_right - right - width
sticky_x = max(parent_content_left, min(normal_x, limit))
```

왼쪽과 같은 방식으로 자손과 내부 잘림을 옮긴다. [Chrome 관측](../../tests/fixtures/css/references/c12-5-sticky-right.json)의 고정 구간은 안쪽 가로 이동량 76부터 250까지다. 왼쪽 여백이 0인 경우도 허용하며 고정 길이로 비워 둔 양수 여백은 거부한다.

검증용 `spinon_runtime_gpu_host_eval_c12_5_sticky_right_fixture`의 호스트, 제한 시간, 출력 버퍼와 오류 처리 방식은 왼쪽 함수와 같다. 자손 검사 뒤 `spinonC125SetRight()`로 오른쪽 장면을 만들고 같은 네 축의 입력을 확인한다. 성공하면 `right_matrix`와 `descendant_matrix`가 `passed`다. Android는 `spinon_c125_right`, iOS는 `--spinon-c125-right`를 고정 장면 옵션과 함께 지정한다. [실행 기록](./evidence/c12-5-sticky-right-2026-12-20/README.md)에서 두 앱의 마지막 화면과 표면 표본을 확인할 수 있다.

### 자손의 좌표와 잘림

[자손이 있는 고정 장면](../../tests/fixtures/css/c12/position-sticky-descendants.html)에서는 정상 위치에 스크롤을 적용한 뒤 계산한 sticky 상단과 실제로 고정된 상단의 차이를 자손에 한 번만 더한다. 상대 위치는 원본 레이아웃에 포함된다. 이 장면에서는 그리기 순서와 무관하게 같은 기준 상자와 스크롤 조상 목록을 요구한다. sticky와 그 안에서 생긴 clip만 같은 양만큼 옮긴다. 바깥 스크롤 상자의 테두리는 위치 지정 자손의 입력을 받지 않도록 자손의 입력 영역에서 제외한다.

[Chrome 159 비교 자료](../../tests/fixtures/css/references/c12-5-sticky-descendants.json)는 바깥과 안쪽의 스크롤 위치 14쌍, 상자 7개의 좌표와 크기, 입력 대상과 PNG 색상 9개씩을 담는다. 원점으로 되돌릴 때도 스크립트로 스크롤 값을 지정했다. 물리적인 손가락 동작은 재현하지 않았다. [모바일 실행 결과](./evidence/c12-5-sticky-descendants-2026-12-20/README.md)에서 기본 장면과 자손 장면을 구분한다.

### 고정 블록 안의 독립 스크롤

[비교 문서](../../tests/fixtures/css/c12/position-sticky-scroller.html)의 자식은 2px 테두리와 4px 패딩이 있는 스크롤 영역이다. 고정 보정은 영역과 콘텐츠에 함께 적용한다. 영역 자체의 스크롤은 콘텐츠에만 적용하며, 테두리는 콘텐츠의 그리기·입력 영역에서 제외한다. 안쪽 스크롤을 96, 자식의 이동량을 가로 36, 세로 10으로 지정하면 손자의 원점은 (22, 100)이다. (35, 124)는 테두리, (36, 124)는 손자, (164, 124)는 바깥 구역이 입력을 받는다.

검증 빌드의 `RuntimeScrollClipLayer::with_sticky_scrollport(node)`는 `with_sticky_motion`으로 고정 조상을 지정한 잘림에 실제 스크롤 영역의 ID를 기록한다. 렌더 단계에서 자손의 스크롤 조상 목록을 안에서 밖으로 따라간다. 각 영역을 움직이는 고정 조상이 해당 잘림의 소유자여야 하고 영역의 바깥 스크롤 목록이 그 잘림의 목록과 일치해야 한다. 확인한 내부 영역을 제외한 나머지는 가장 바깥 고정 조상의 스크롤 목록과 같아야 한다. 누락·순서 오류와 고정 분기 혼동은 `InvalidScrollState`로 거부한다. 가장 가까운 스크롤 영역의 해당 축이 움직일 수 없으면 `UnsupportedComputedValue`로 거부한다.

[Rust 검사](../../crates/spinon-style-to-render/src/stacking/tests/c12_5_sticky_descendants/scroller.rs)에서 [Chrome 159의 23개 상태](../../tests/fixtures/css/references/c12-5-sticky-scroller.json)를 대조했다. `auto`를 `scroll`로 바꿔도 같은 결과가 나왔다. 일반 배치의 손자도 테두리 입력을 가로채지 않는다.

검증용 `spinon_runtime_gpu_host_eval_c12_5_sticky_scroller_fixture`는 다른 장면과 같은 호스트 수명, 제한 시간, 출력 버퍼와 오류 계약을 사용한다. 자손 검사 후 `spinonC125SetScroller()`를 호출하고, 바깥과 안쪽의 세로 이동량에 자식의 가로·세로 이동량을 추가해 같은 스냅샷에 적용한다. 자식 이동량이 누락되거나 유한한 두 숫자가 아니면 레이아웃 오류를 반환한다. Android는 `spinon_c125_scroller`, iOS는 `--spinon-c125-scroller`를 고정 장면 옵션과 함께 지정한다. 두 앱은 `descendant_matrix`와 `scroller_matrix`가 모두 `passed`일 때만 성공 로그를 남긴다. [실행 기록과 화면](./evidence/c12-5-sticky-scroller-2026-12-20/README.md)에 실제 이동량과 표본을 기록했다.

### 움직이는 스크롤 영역의 고정 요소

[안쪽 고정 예제](../../tests/fixtures/css/c12/position-sticky-inner.html)에서는 안쪽 상자의 일반 배치 좌표와 기준 상자가 가장 가까운 고정 조상의 이동을 받는다. 고정 기준선은 **스크롤 영역을 옮기는** 고정 조상의 이동을 받는다. 같은 영역 안의 다른 고정 요소가 얻은 보정을 기준선에 다시 더하지 않는다. 자식 스크롤량이 (36, 30)이고 바깥 고정 요소의 상단이 90일 때, 안쪽 요소의 정상 상단은 80이며 고정된 상단은 102다.

스크롤 영역이 직접 부모인 경우에만 부모의 이동량 계산에서 해당 영역 자체의 스크롤을 제외한다. 부모의 원본 상자, 바깥 스크롤 목록과 고정 조상이 해당 영역과 일치해야 한다. 중간 고정 블록을 건너뛰거나 잘림의 소유자를 잘못 연결한 경우 `InvalidScrollState`를 반환한다. [상태 검사](../../crates/spinon-render/src/runtime/scroll/sticky/tests.rs)와 [Chrome 비교](../../crates/spinon-style-to-render/src/stacking/tests/c12_5_sticky_descendants/inner.rs)로 확인한다.

검증 전용 `spinon_runtime_gpu_host_eval_c12_5_sticky_inner_fixture`의 호스트 수명, 제한 시간, 버퍼와 오류 규칙은 독립 스크롤 장면과 같다. 자손 검사 후 `spinonC125SetInner()`로 안쪽 요소와 자손을 추가한다. 이동량 4개를 같은 스냅샷에 적용해 27개 상태에서 좌표와 입력 대상을 대조한다. Android는 고정 장면에 `spinon_c125_inner`를, iOS는 `--spinon-c125-inner`를 함께 지정한다. 두 앱은 `descendant_matrix`와 `inner_matrix`가 모두 `passed`일 때만 성공을 기록한다. [실행 기록과 화면](./evidence/c12-5-sticky-inner-2026-12-20/README.md)에서 경계 전후의 입력과 최종 표면을 확인할 수 있다.

### 한 요소의 여러 방향 고정

[네 방향 예제](../../tests/fixtures/css/c12/position-sticky-multi.html)에서 `top:8px; bottom:12px; left:8px; right:8px`을 함께 지정했다. [비교 기준](../../plan/c12-5-sticky-multi.md)은 좌우 여백이 모두 자동일 때 중앙 정렬한 일반 배치부터 시작한다.

`RuntimeStickyConstraint::with_edge(edge, content, padding, inset)`로 같은 제약에 다른 방향을 추가한다. 같은 방향의 중복, 같은 축에서 부모 콘텐츠 경계의 불일치, 비유한 값과 음수인 콘텐츠 경계 두께 또는 패딩은 `InvalidScrollState`로 거부한다. 두 축을 지정하면 같은 스크롤 영역에서 두 축 모두 움직일 수 있어야 한다. 한 축만 유효해도 나머지가 잘못됐다면 전체 상태를 거부한다.

각 축에서 시작과 끝을 모두 지정한 경우, 정상 위치를 끝 기준선 이하로 옮긴 후 시작 기준선 이상이 되도록 이동한다. 두 기준선이 충돌할 때 가로는 왼쪽, 세로는 위쪽을 우선한다. 마지막으로 부모 콘텐츠를 벗어나지 않게 조정한다. 자손과 잘림은 두 축의 이동을 한 번씩만 받는다. [호스트 비교](../../crates/spinon-style-to-render/src/stacking/tests/c12_5_sticky_descendants/multi.rs)에서 15개 조합, 부모 한계와 역방향 이동을 확인했다.

검증 전용 `spinon_runtime_gpu_host_eval_c12_5_sticky_multi_fixture`는 같은 호스트 수명, 출력 버퍼, 시간 제한과 오류 규칙을 따른다. 자손 검사를 마치면 `spinonC125SetMulti()`로 네 방향 거리를 지정한다. 27개 상태에서 실제 이동량, 상자와 입력 대상을 대조한 뒤 마지막 상태를 그린다. Android는 고정 장면에 `spinon_c125_multi`를, iOS는 `--spinon-c125-multi`를 함께 지정한다. 두 앱은 `descendant_matrix`와 `multi_matrix`가 모두 `passed`일 때만 성공을 기록한다. [양쪽 앱의 화면과 실행 근거](./evidence/c12-5-sticky-multi-2026-12-20/README.md)에서 파란 자손의 잘림과 빨간 상자의 위치를 확인할 수 있다.

### 같은 스크롤 영역의 중첩 고정

[중첩 예제](../../tests/fixtures/css/c12/position-sticky-nested.html)의 부모와 자식은 같은 스크롤 조상 목록을 가진다. 고정 하위 트리의 `overflow:clip`은 스크롤 영역을 만들지 않는다. 자식은 가장 가까운 고정 조상의 누적 이동을 일반 배치 좌표와 기준 상자에 먼저 적용한다. 스크롤 영역의 기준선에 이 이동을 더하지 않는다. 다른 축으로 고정한 경우 그 축만 다시 계산한다. 자손에게는 가장 가까운 고정 조상의 최종 누적 이동을 한 번만 더한다.

각 잘림은 자신을 만든 블록을 포함해 가장 가까운 고정 조상의 ID를 기록한다. 그리기와 입력 모두 해당 조상의 이동을 사용한다. 순환 참조, 관계없는 분기의 잘림, 내부 영역으로 설명되지 않는 스크롤 조상 차이는 `InvalidScrollState`로 거부한다. [호스트 검사](../../crates/spinon-style-to-render/src/stacking/tests/c12_5_sticky_descendants/nested.rs)에서 [Chrome 23개 상태](../../tests/fixtures/css/references/c12-5-sticky-nested.json)와 두 축 조합, 중간 상대 위치 블록, 세 단계 중첩을 확인했다.

검증용 `spinon_runtime_gpu_host_eval_c12_5_sticky_nested_fixture`는 다른 장면과 같은 호스트 수명, 제한 시간, 출력 버퍼와 오류 계약을 사용한다. 자손 검사 후 `spinonC125SetNested()`로 두 단계 중첩을 구성한다. Android는 `spinon_c125_nested`, iOS는 `--spinon-c125-nested`를 고정 장면 옵션과 함께 지정한다. 두 앱은 `descendant_matrix`와 `nested_matrix`가 모두 `passed`일 때만 성공 로그를 남긴다. [실행 기록과 화면](./evidence/c12-5-sticky-nested-2026-12-20/README.md)에 비교 조건과 측정 범위를 기록했다.

### 서로 겹치는 고정 블록

서로를 포함하지 않는 고정 블록은 각자의 정상 위치와 크기, 선택한 방향의 제약과 부모의 콘텐츠 경계로 이동량을 결정한다. 겹침을 피하려고 서로 밀어내지 않는다. 이동량은 그리기 전에 블록 ID별로 계산한다. 이 장면의 자손은 자신의 고정 조상과 스크롤 계층이 일치해야 하며 그 조상의 이동량만 받는다. 중복된 고정 블록 ID, 누락된 고정 조상, 소속이 뒤섞인 스크롤 계층은 `InvalidScrollState`로 거부한다.

[형제 예제](../../tests/fixtures/css/c12/position-sticky-siblings.html)에서 두 블록이 겹치면 기본 쌓임 순위에서는 문서상 나중에 나온 블록의 하위 트리가 위에 그려진다. 안쪽 스크롤이 96 CSS px일 때 (52, 100)은 그 블록, (52, 109)는 그 자손이 입력을 받는다. [Chrome 기록](../../tests/fixtures/css/references/c12-5-sticky-siblings.json)과 [실행 결과](./evidence/c12-5-sticky-siblings-2026-12-20/README.md)는 세로 고정의 제한된 장면을 다룬다.

검증 전용 `spinon_runtime_gpu_host_eval_c12_5_sticky_siblings_fixture`는 기존 자손 검사와 같은 호스트·제한 시간·출력 버퍼를 받아 기존 장면과 형제 장면을 순서대로 비교한다. 성공하면 상태 0 및 `sibling_matrix`의 `passed`를 반환한다. 호스트가 없거나 제한 시간 또는 버퍼 용량이 0이면 인자 오류, 비교 실패 시 레이아웃 오류를 반환한다. Android와 iOS의 GPU 검사에서 자손 장면과 형제 장면의 선택 옵션을 동시에 주면 실행을 거부한다.

## revision·오류·격리

- `ScrollStateRevision` mismatch, stale document/style/environment/layout revision, duplicate/missing scroll owner, reparented/removed NodeId, unsupported sticky style 또는 non-finite geometry에서는 새 snapshot 전체를 오류로 반환한다.
- offset update는 C13.2와 동일하게 immutable snapshot으로 계산한다. 입력 `scrollTop`/`scrollLeft`, 공개 API, gesture callback이나 DOM event를 직접 발생시키지 않는다.
- `display:none` 자체/ancestor 아래 sticky는 paint tree와 scroll constraint에서 제외되며 viewport owner로 승격하지 않는다.
- C12.4의 computed z-index, visibility, paint ordering, source preflight 및 stacking trigger validation을 사용한다. sticky auto stacking context는 positive rule이며 다른 미지원 context trigger는 계속 거부한다.
- 이 profile의 FFI/scene/payload는 전용 `c12-5-sticky-fixture-test` build에서만 존재한다. 기본/product artifact는 fixture-free negative control, opt-in artifact는 positive control로 확인한다.

## 비교 및 검증 규칙

- 기존 장면의 비교 원본은 [2026-10-26 Chrome precomparison](./evidence/c12-5-sticky-precomparison-2026-10-26/README.md)이다. 이 observation은 Agent Browser HeadlessChrome 156의 고정 input과 geometric output이며 WPT result나 Spinon 구현 output이 아니다.
- supported node frame의 axis 최대 차이는 `0.5 CSS px` 이하, 계산된 position과 선택한 inset, nearest owner identity, revision tuple, node count와 clip/hit-test ownership는 exact다.
- reverse offset은 동일한 final scroll offset에서 동일 state를 복원하는 runtime invariant다. 기존 장면에서 Chrome reverse gesture를 직접 관찰하지 않았으므로 browser comparison이 필요해지는 결과가 있으면 추가 관찰 전까지 pass하지 않는다.
- Android 검증은 API 37 ARM64 AVD, iOS 검증은 iPhone 17 Pro / iOS 26.2 Simulator만 사용한다. AVD software renderer, iOS compositor 제출 전 Metal drawable sample은 실기기/hardware GPU/scanout 근거가 아니다.
- parent content-edge runtime sample은 `inner.scrollTop=212`에서 `(200,78)` section `(245,245,245,255)` / hit `section`, `(240,100)` section-after `(204,221,238,255)` / hit `section-after`를 요구한다. sticky top `40`은 client clip top `76` 위에 있어 paint가 clipping 된다.
- [PR #639](https://github.com/ohah/spinon/pull/639)에서 제한 구현을 병합했다. [실행 기록](./evidence/c12-5-sticky-runtime-2026-10-26/README.md)과 [변경 검토](./evidence/c12-5-sticky-runtime-2026-10-26/pr-diff-review-30-2026-10-26.md)는 2026-10-26 당시의 입력과 빌드를 대상으로 한다. 두 플랫폼에서 읽은 두 점은 부모와 그 다음 요소의 색이다. 이 측정으로 sticky 상자 자체의 색은 확인할 수 없다.
- Runtime fixture는 기본 parent와 content-edge variant를 각각 검증한다. content-edge variant에서 `inner.scrollTop=212`일 때 sticky border box는 `[40,68]`이고 inner client clip은 `y=76`에서 시작하므로 `(200,42)`에서는 잘린 sticky와 자손이 입력 대상에서 빠져야 한다. 이 위치에서 바깥 요소가 입력을 받을 수 있다. `(200,78)`은 section `#f5f5f5`, `(240,100)`은 section-after `#cde`여야 하며 두 표본의 hit target과 RGBA는 Android PixelCopy 및 iOS Metal drawable에서 Chrome 156과 exact 비교한다.
- spinon WPT runner, 실기기, hardware GPU, 일반 author CSS admission, iOS compositor 이후 픽셀, CSSOM/public DOM event와 전체 C12/CSS 적합성은 이 계약의 검증 결과가 아니다.

## 관련 자료

- [C12.5 implementation plan](../../plan/c12-5-sticky-positioning.md)
- [Plan review · 20 perspectives](./evidence/c12-5-sticky-plan-review-20-2026-10-26.md)
- [Chrome precomparison](./evidence/c12-5-sticky-precomparison-2026-10-26/README.md)
- [C13.2 scroll state contract 0062](./0062-c13-2-scroll-state.md)
- [C12.4 stacking contract 0058](./0058-c12-4-stacking-context.md)
