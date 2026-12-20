# C12.5 · 제한된 sticky positioning 계획

[상태 대장](../spec/STATUS.md) · [내부 계약 0082](../spec/internal/0082-c12-5-sticky-positioning.md) · [모바일 검증 기록](../spec/internal/evidence/c12-5-sticky-runtime-2026-10-26/README.md)

## 목표와 경계

C12.5는 이미 연결된 C13.2 scroll snapshot에서 가장 가까운 스크롤 영역에서 선택한 축의 이동량을 읽어, 제한된 Block fixture의 상단·하단·왼쪽·오른쪽 중 지정한 방향을 기준으로 하는 `position: sticky` 상자를 in-flow frame과 sticky 제약 사이에서 배치한다. sticky box는 layout flow에 남고 CSS px geometry·paint·hit-test가 같은 immutable scroll revision을 사용해야 한다. scroll gesture, public CSSOM, 공개 CSS 지원 완료 또는 C12 전체 완료를 뜻하지 않는다.

고정 블록은 다음 조건으로 제한한다.

- `horizontal-tb`, LTR, Block root와 요소 전용 tree를 사용한다. 텍스트, inline fragment, Grid, Flex item, replaced content, anonymous/pseudo box는 허용하지 않는다.
- `position:sticky`는 `top`, `bottom`, `left`, `right` 중 한 방향 이상을 음수를 포함한 유한한 절대 길이나 백분율로 지정한다. 지정하지 않은 방향은 `auto`다. 고정 상자의 패딩과 단색 실선 테두리는 허용한다. 고정 거리에 CSS math와 논리 속성은 허용하지 않는다. 여백은 오른쪽 고정의 왼쪽 자동 여백과 좌우 동시 고정의 양쪽 자동 여백을 제외하고 0이어야 한다.
- 자식이 없는 상자, [블록 자손이 있는 상자](c12-5-sticky-descendants.md), [서로 겹치는 형제](c12-5-sticky-siblings.md)를 검사한다. 자손은 static, relative 또는 sticky다. 일반 블록 자손은 `auto` 또는 `scroll`로 별도 스크롤 영역을 만들 수 있다.
- sticky element는 현재 HostDocument parent를 containing block으로 사용한다. containing block은 static/relative/sticky 블록이며 부모의 해당 축 양끝에 사용한 패딩과 테두리를 반영한 content box 안에 sticky box를 유지한다. 부모 border-box frame만 clamp에 쓰지 않는다. edge가 누락·음수·non-finite이거나 선택한 축의 콘텐츠 크기가 0 이하 또는 sticky box보다 작으면 fail closed한다.
- 가장 가까운 스크롤 조상에서 좌우는 `overflow-x`, 위아래는 `overflow-y`가 `auto` 또는 `scroll`이어야 한다. 해당 축의 스크롤 범위는 양수여야 한다. 바깥 스크롤은 블록과 고정 기준선을 함께 옮긴다. 안쪽 스크롤은 블록의 정상 위치만 바꿔 고정 여부를 결정한다.
- scrollport/containing block geometry, sticky inset, scroll offsets, ancestor transforms 및 모든 결과는 finite CSS px여야 한다. tree·style·layout·scroll revision이 섞이면 전체 snapshot을 거부한다.
- sticky는 C12.4 paint model에서 `z-index:auto`라도 stacking context를 만든다. 제한 profile은 CSS stacking 전체를 구현하지 않으며 supported/unsupported trigger를 computed style과 source preflight 양쪽에서 판정한다.

모든 미지원 sticky 조합은 `position` 또는 해당 inset/ancestor property와 NodeId를 보이는 오류로 거부한다. static/relative fallback, viewport 고정 fallback, 0 offset, 이전 revision 재사용은 금지한다.

## 선행 계약 검증

- 기본 빌드의 스타일 변환은 `position:sticky`를 거부한다. `c12-5-sticky-fixture-test`를 켠 검증 빌드에서만 `RuntimeBlockFlexOverflowClipV1`으로 제한된 입력을 받는다. [배치 변환](../crates/spinon-style-to-layout/src/projection/style_values/positioning_values.rs)은 일반 흐름에서 공간을 확보하고 [렌더러](../crates/spinon-style-to-render/src/stacking/sticky.rs)는 스크롤에 따른 위치 제약을 계산한다.
- C13.2 내부 계약 0062는 `RuntimeScrollContainer`의 client scrollport, `ScrollStateRevision`, immutable snapshot, scroll offset request, frame/clip의 scroll ancestor transform을 제공한다. `RuntimeScrollRenderMetadata`에는 원 frame, scroll ancestor와 움직이는 clip layer가 보존된다. 따라서 C12.5는 C13 scroll plumbing을 복제하지 않고 sticky constraint metadata만 추가한다.
- C13.2의 `clip`은 offset을 만들지 않으며 C12.5는 C13.2의 clip/hit-test 결과를 유지해야 한다. ink-only overflow, C13.3 platform gesture, public `scrollTop`/`scroll` event는 sticky 계산의 전제나 이번 구현 scope로 끌어오지 않는다.
- [C12.4의 쌓임 순서](../spec/internal/0058-c12-4-stacking-context.md)를 재사용한다. C12.5 검증 경로에서 `position:sticky`는 `z-index:auto`여도 별도 쌓임 맥락을 만든다. 일반 `RuntimeBlockFlexStackingV1`은 여전히 sticky를 거부한다.

## 구현 전 oracle

기준은 macOS의 Agent Browser가 띄운 HeadlessChrome 156에서 읽은 [고정 fixture](../tests/fixtures/css/c12/position-sticky.html)다. Agent Browser viewport는 1280×633 CSS px, DPR 1이고, fixture의 `html`/`body` content extent는 360×260px로 고정했다. body는 `overflow:hidden`이라 document scroll은 없고, 328×228 outer scroller 아래에 260×148 inner scroller, 36px leading block, 176px relative containing block, 28px sticky child가 있다. sticky child는 `top:8px`이다. viewport 크기에 의존하는 media query나 percentage sizing은 없다. fixture bytes SHA-256은 precomparison README에 고정한다.

Agent Browser에서 먼저 `outer.scrollTop=0`, `inner.scrollTop=0`의 frame을 읽고, 이후 outer 또는 inner offset 하나씩 바꾸어 두 scrollport의 frame, containing block frame, sticky frame, client top/height를 관찰했다. 고정된 observation은 [Chrome JSON](../spec/internal/evidence/c12-5-sticky-precomparison-2026-10-26/chrome156-observation.json), 실행 조건·hash·캡처 출처·한계는 [precomparison README](../spec/internal/evidence/c12-5-sticky-precomparison-2026-10-26/README.md)에 둔다.

고정 Chrome 결과의 필수 geometry는 다음과 같다.

| 상태 | outer / inner scrollTop | section top | sticky top | 판정 |
| --- | ---: | ---: | ---: | --- |
| 초기 | 0 / 0 | 118 | 118 | natural in-flow frame |
| outer 이동 | 24 / 0 | 94 | 94 | inner offset이 0이므로 inner 기준으로 pin하지 않음 |
| inner 이동 | 0 / 20 | 98 | 98 | threshold 전에는 content와 함께 이동 |
| inner 경계 | 0 / 36 | 82 | 90 | inner top constraint 도달 |
| inner pinned | 0 / 48, 96, 128, 160 | 70, 22, -10, -42 | 90 | nearest scrollport의 top에 유지 |
| containing-block 끝 | 0 / 212 | -94 | 54 | border/padding이 0인 기본 fixture의 content bottom 82에서 sticky height 28을 뺌 |

이 표는 자동화된 CSS geometry observation이며 CSS 의미 전체나 WPT 통과 결과가 아니다. 초기 browser capture를 임의로 다시 구성하지 않으며 재실행된 offset 시퀀스가 저장 artifact와 다르면 해당 artifact를 재생성하고 hash를 갱신한다. Chrome의 고정 frame 네 축은 지원 장면에서 `0.5 CSS px` 이내, 지정된 scrollport·NodeId·revision은 exact 비교한다. Unsupported controls는 정확한 property/node rejection이 pass 조건이다.

이 fixture에서 `#inner` frame top은 `74px`, border top은 `2px`, padding top은 `6px`다. Chrome의 pinned top은 `74 + 2 + 6 + top(8) = 90px`이다. C13.2 `scrollport_css_px`는 border를 제외한 client area 시작(`76px`)을 저장하므로 sticky 계산은 computed padding top을 더해야 한다. 이 차이를 무시하고 `scrollport_y + top`을 사용하면 Chrome보다 6px 위에서 stick해 틀린다. containing-block lower bound는 current containing-block visual content bottom에서 sticky border-box height를 뺀 값이며, 기본 fixture 마지막 sample은 `82 - 28 = 54px`이다.

Chrome 비교에서 부모 경계도 확인한다. 동일한 fixture의 relative Block `#section`에 `padding-bottom:12px; border-bottom:2px solid #333`를 넣으면 border-box bottom은 계속 `82px`지만 content edge는 `68px`이다. [추가 고정 fixture](../tests/fixtures/css/c12/position-sticky-parent-content-edge.html)는 `inner.scrollTop=212`에서 sticky top `40px`, bottom `68px`를 요구한다. 이 sticky box는 inner client clip top `76px` 위에 있어 마지막 offset에서는 paint가 잘린다. Chrome에서 `(200,78)`의 hit target/pixel은 `section` / `(245,245,245,255)`이고 `(240,100)`은 `section-after` / `(204,221,238,255)`다. 두 RGBA는 Agent Browser screenshot에서 직접 sample했다. geometry·hit target·screenshot은 [추가 Chrome observation](../spec/internal/evidence/c12-5-sticky-precomparison-2026-10-26/chrome156-observation.json)에 고정한다.

## 런타임 및 fixture 판정

1. [프로젝트 검증 규칙](../docs/project-rules.md)에 따라 고정과 해제 조건, 비교 기준을 먼저 확인한다.
2. Chrome fixture·관찰 JSON·hash가 저장소와 맞는지 확인한다. fixture의 case ID와 예상값은 Chrome observation과 독립 계산으로 고정하고, Spinon 결과로 재생성하지 않는다.
3. `RuntimeBlockFlexStackingV1` C12.4 전체 범위를 넓히지 않는 opt-in `c12-5-sticky-fixture-test` route에서 target/control을 실행한다. default/product feature에는 fixture entry point와 scene payload가 없어야 하고 fixture-test build에는 positive control이 있어야 한다.
4. static flow control, top threshold 직전/도달/이후, nearest-vs-outer nested scroller, border-box와 padded/bordered content-edge containing-block 종료, reverse offset, no-scroll-owner, scroll owner removal/reparent, stale scroll revision, hidden ancestor, unsupported inset/writing mode/ancestor effect, invalid/non-finite/inverted parent edges를 포함한다. Reverse offset 기대값은 현재 scroll offset만으로 판정하는 runtime state invariant이며 Chrome에서 왕복을 관찰한 값이라고 주장하지 않는다. 왕복 뒤 같은 final offset의 Chrome 관찰값과 다르면 runtime 비교를 중지하고 Agent Browser precomparison을 먼저 추가한다.
5. 각 supported frame은 CSS px node별로 Chrome과 비교한다. render frame, paint clip, hit-test clip 및 fixed `NodeId`는 같은 `ScrollStateRevision`을 가리켜야 한다. old revision frame/hit-test 결과를 새 scroll revision으로 허용하지 않는다. 한 장면의 frame 오차는 `0.5 CSS px` 이하이고 판정 대상 position/inset/owner/revision identity는 exact다.
6. Android API 37 ARM64 AVD와 iOS 26.2 Simulator에서 실제 V8→Stylo→layout→render snapshot 경로를 각각 확인한다. Android PixelCopy·iOS Metal drawable 표본은 사전 고정 색 box의 내부 좌표를 읽어 Chrome RGBA와 비교한다. AVD software renderer, Simulator 결과는 실기기/hardware GPU/compositor 이후 검증으로 확대하지 않는다.
7. 기존 C12.1–C12.4와 C13.2 scroll geometry/offset/clip 회귀, Rust focused/workspace tests, Clippy, rustfmt와 Android/iOS simulator builds를 실행한다. 기본/fixture artifact 경계를 확인한다. parent edge runtime은 inner=212에서 `(200,78)` section `(245,245,245,255)`와 `(240,100)` section-after `(204,221,238,255)` PixelCopy/Metal 표본을 확인한다. 실행하지 않은 WPT·실기기·제품 CSS admission은 미검증으로 적는다.
8. 최종 변경분과 실제 실행한 코드 및 비교 자료가 일치하는지 확인한다.

## 제외 항목

`calc()` inset, oversized sticky box, 텍스트, 고정 블록의 여백(오른쪽 고정의 왼쪽 자동 여백과 좌우 동시 고정의 양쪽 자동 여백은 허용), 서로 다른 scrollport axis, hidden 또는 고정 하위 트리 밖의 clip 조상, root viewport sticky, nested writing mode/RTL, transform/contain/filter fixed containing effect, fragmentainer, table/Grid/Flex/replaced/text, actual user touch/wheel, CSSOM, public DOM event, WPT suite 및 전체 C12.5/C12/CSS 완료는 제외한다. 성공적으로 구현된 고정 profile은 일반 author CSS 경로로 승격하지 않는다.

## 표준 및 고정 비교 모델

- [CSS Positioned Layout Module Level 3, 2025-10-07 Working Draft](https://www.w3.org/TR/2025/WD-css-position-3-20251007/)의 sticky positioning 규칙을 normative input으로 읽고 pinned Chrome 156 관찰과 별도 기록한다. 이 문서의 고정 date는 실행 기준 재현을 위한 snapshot이지 최신 Working Draft를 대표한다고 주장하지 않는다.

## 단계와 상태

- [x] Chrome 사전 비교·fixture hash를 고정한다.
- [x] 계획 실패 관점 20개를 검토하고 차단 결함을 반영한다.
- [x] 내부 계약 0082를 추가한다(숫자 버전 `0.1.0` 고정).
- [x] 계획 검토 뒤 제한 runtime slice를 구현하고 fixture 경계를 확인한다.
- [x] Android API 37 ARM64 AVD PixelCopy와 iOS 26.2 Simulator Metal drawable에서 source-bound 실행 근거를 수집한다.
- [x] 최종 source fingerprint `c31f9f53…`에 별도 implementation/runtime review 20개를 새로 고정했다. 이전 `5dbd898c…` review는 이전 동작 검토 기록으로 보존한다.
- [x] [변경 검토 기록](../spec/internal/evidence/c12-5-sticky-runtime-2026-10-26/pr-diff-review-30-2026-10-26.md)을 남기고 [PR #639](https://github.com/ohah/spinon/pull/639)에서 제한 구현을 병합했다.
- [x] [블록 자손의 이동](c12-5-sticky-descendants.md)을 추가하고 내부 잘림, 바깥 스크롤 경계, 입력과 표면 색을 [비교했다](../spec/internal/evidence/c12-5-sticky-descendants-2026-12-20/README.md).
- [x] [두 형제의 독립 이동과 겹침](c12-5-sticky-siblings.md)을 구현하고 [Chrome과 양쪽 앱의 영역·입력·표면 색](../spec/internal/evidence/c12-5-sticky-siblings-2026-12-20/README.md)을 비교했다.
- [x] [아래쪽 고정](c12-5-sticky-bottom.md)의 시작·해제 지점과 부모 상단 경계를 [두 앱에서 비교했다](../spec/internal/evidence/c12-5-sticky-bottom-2026-12-20/README.md).
- [x] [왼쪽 고정의 브라우저 기준](c12-5-sticky-left.md)을 정했다. [자동 검사](../tools/css-reference/c12-5-sticky-left-precomparison.test.mjs)에서 기준 입력, 좌표와 입력 대상을 대조한다.
- [x] [왼쪽 고정](c12-5-sticky-left.md)의 가로 이동, 자손 잘림과 입력 대상을 Rust 호스트에서 비교했다.
- [x] 왼쪽 고정의 [두 앱 실행과 표면 색](../spec/internal/evidence/c12-5-sticky-left-2026-12-20/README.md)을 확인했다.
- [x] [오른쪽 고정의 브라우저 기준](c12-5-sticky-right.md)을 정했다.
- [x] 오른쪽 고정의 시작·해제 지점과 잘림을 Rust에서 비교했다.
- [x] 오른쪽 고정의 [양쪽 앱 실행과 표면 색](../spec/internal/evidence/c12-5-sticky-right-2026-12-20/README.md)을 확인했다.
- [x] [중첩 고정](c12-5-sticky-nested.md)의 Chrome 기준을 정했다.
- [x] 같은 스크롤 영역에서 부모와 자식을 독립적으로 고정하고 두 잘림을 적용한다.
- [x] 중첩 고정의 [양쪽 앱 실행과 표면 색](../spec/internal/evidence/c12-5-sticky-nested-2026-12-20/README.md)을 확인했다.
- [x] [고정 블록 안의 독립 스크롤](c12-5-sticky-scroller.md)의 Chrome 기준을 정했다.
- [x] 별도의 스크롤 영역을 만드는 자손의 위치와 잘림을 Rust에서 검증했다.
- [x] 고정 블록 안의 독립 스크롤을 [두 앱에서 비교했다](../spec/internal/evidence/c12-5-sticky-scroller-2026-12-20/README.md).
- [x] [움직이는 스크롤 영역 안의 고정 요소](c12-5-sticky-inner.md)의 Chrome 기준을 정했다.
- [x] 안쪽 고정 기준선, 콘텐츠와 잘림을 Rust에서 비교했다.
- [x] [안쪽 고정 장면을 두 앱에서 실행했다](../spec/internal/evidence/c12-5-sticky-inner-2026-12-20/README.md).
- [x] [한 요소의 여러 방향 고정](c12-5-sticky-multi.md)의 Chrome 기준을 정했다.
- [x] 여러 방향의 경계 충돌과 두 축의 이동을 Rust에서 확인했다.
- [x] [네 방향 고정을 두 앱에서 비교했다](../spec/internal/evidence/c12-5-sticky-multi-2026-12-20/README.md).
- [x] [백분율 고정 거리](c12-5-sticky-percent.md)의 Chrome 기준을 정했다.
- [x] 백분율 거리를 Rust에서 가장 가까운 스크롤 영역의 패딩을 뺀 크기로 계산한다.
- [x] 소수 경계의 입력 대상 191곳을 Chrome과 대조했다.
- [x] [백분율 고정을 두 앱에서 비교했다](../spec/internal/evidence/c12-5-sticky-percent-2026-12-20/README.md).
- [x] [음수 고정 거리](c12-5-sticky-negative.md)의 Chrome 기준을 정했다.
- [x] 음수 고정 거리를 Rust에서 검증했다.
- [x] [음수 고정 거리를 두 앱에서 검증했다](../spec/internal/evidence/c12-5-sticky-negative-2026-12-20/README.md).
- [x] [고정 상자의 패딩과 테두리](c12-5-sticky-box-edges.md)의 Chrome 기준을 정했다.
- [x] 고정 상자의 패딩과 테두리를 Rust에서 확인했다.
- [x] [고정 상자의 패딩과 테두리를 두 앱에서 확인했다](../spec/internal/evidence/c12-5-sticky-box-edges-2026-12-20/README.md).

C12.5 전체는 미완료다.
