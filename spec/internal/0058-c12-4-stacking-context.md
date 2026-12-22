# 0058 · C12.4 쌓임 맥락과 `z-index`

**문서 ID:** `0058` · **내부 계약 숫자 버전:** `0.1.0` 고정 · **상태:** 제한 구현 · 전체 미완료 · **공개 API:** 아님

`0058`은 문서 ID다. 이 문서는 CSS stacking 전체를 지원한다고 선언하지 않는다. 내부 제한 runtime 구현 계약이며 [전용 계획](../../plan/c12-4-stacking-context.md), [깊이 안전성 계획](../../plan/c12-4-layout-depth-safety.md), [계획 실패 관점 검토](evidence/c12-4-stacking-plan-review-2026-10-11.md), [profile 계약 검토](evidence/c12-4-stacking-profile-review-2026-10-11.md), [고정 Chrome 사전 비교](evidence/c12-4-stacking-precomparison-2026-10-11.md), [구현 후 실패 관점 검토](evidence/c12-4-stacking-implementation-review-2026-10-11.md), [WPT 후보 런타임 의미 확인](evidence/c12-4-wpt-candidate-runtime-2026-10-11.md), [20개 WPT 회귀 검토](evidence/c12-4-wpt-runtime-implementation-review-2026-10-11.md), [플랫폼 실행 근거](evidence/c12-4-stacking-runtime-2026-10-11/README.md), [깊이 실행 근거](evidence/c12-4-layout-depth-safety-platforms-2026-10-11.md), [깊이 안전성 구현 검토](evidence/c12-4-layout-depth-safety-implementation-review-2026-10-11.md)와 함께 갱신한다.

## 입력과 범위

확정 profile `RuntimeBlockFlexStackingV1`은 같은 full cascade/layout revision에서 현재 지원 Block/Flex geometry, C12.1–C12.3 `position`, C10.3 Flex `order`, 단색 background paint와 Stylo computed z-index를 함께 전달한다. 새 profile은 초기 구현에서 전체 cascade를 계산하고 이전 profile의 cache 결과를 재사용하지 않는다. 기존 Block-only와 Flex-only snapshot을 나중에 합쳐 mixed document를 만들지 않는다. Root 및 box는 요소-only tree다. Text/inline fragment, float, table, Grid, replaced/anonymous/pseudo boxes, `display:contents`, sticky, top layer, computed `visibility:collapse` 및 현재 WGPU가 표현하지 않는 paint effects는 미지원 경계다.

Z-index는 문자열이 아닌 typed snapshot `Auto | Integer(i32)`로 보존한다. 구현은 잠금된 Stylo 0.22.0의 `ComputedValues::clone_z_index()`와 `GenericZIndex<Integer>`를 사용하며 raw declaration을 재파싱하지 않는다. `visibility`도 같은 computed style에서 typed enum으로 복사한다. 배치되는 `Visible` 요소는 페인트 대상이다. 루트를 포함해 아래에서 허용한 HTML 요소에 `Hidden`이 계산되면 각 요소의 레이아웃 프레임을 유지하고 페인트와 입력 판정에서 제외한다. 자손은 가시성을 상속한다. 배치되는 자손에 `visibility:visible`을 지정하면 그리기와 입력 판정에 복귀한다. 숨긴 조상의 실제 쌓임 맥락은 유지하며, 위치 지정된 `z-index:auto` 조상은 일반 흐름 자손의 페인트 순서만 묶는다. CSS 변수·등록 사용자 지정 속성·cascade layer·specificity·inline 우선순위는 Stylo computed result가 소유한다. fallback 문자열 추측, 잘못된 typed value의 0 대체는 금지한다.

허용 declaration은 현재 runtime Block positioning 및 Flex layout/paint/registered-property allowlist의 합집합에 `z-index`, `visibility`, `opacity`를 더한 값으로 제한하며 `background-color`는 기존 단색 runtime paint 제한을 유지한다. inline style과 author stylesheet를 모두 검사한다. author CSS는 `@layer` statement/block, `@property`, 사용자 지정 속성을 허용한다. `@media`, `@supports`, nested style rule, 외부 stylesheet 및 알 수 없는 at-rule은 거부한다. 지원하지 않는 declaration은 cascade winner 여부와 관계없이 source preflight에서 보수적으로 거부한다. C12.4의 inline 및 작성자 스타일시트에서 `visibility:var(...)`를 계산할 수 있다. 계산 결과가 `collapse`이면 거부한다. `hidden`으로 계산된 각 요소는 HTML 네임스페이스에 속하고 로컬 이름이 `div`, `main`, `section`, `article`, `aside`, `nav`, `header`, `footer` 중 하나여야 한다. 자식이 없거나 모든 직접 자식이 요소여야 한다. 이 조건을 위반하면 장면 전체를 거부한다. 단일 HostRoot 아래의 루트 요소 자체는 HTML 네임스페이스일 필요가 없다. 비어 있는 문서는 빈 결과를 만들고 복수 루트는 먼저 거부한다.

예를 들어 부모에 `position:relative`를 주고 빈 div 자식에 `position:absolute;left:8px;top:8px;width:40px;height:40px;visibility:hidden`을 적용하면 자식 프레임은 40×40으로 남는다. 같은 위치에서 입력은 아래의 표시된 요소를 선택한다. 예를 들어 Flex 행에서 너비 20px와 30px인 빈 div 두 개를 숨겨도 여유 공간이 충분하고 간격이 없으면 다음 요소는 시작점에서 50px 떨어진다. C13과 C19의 가시성 변수 허용 범위는 확장하지 않는다.

Block positioning의 viewport-root margin 동작은 C12.2/3 profile과 같이 유지한다. nonzero root margin을 Flex 전용 profile처럼 새로 금지하지 않는다. 일반 Block auto margin과 direct in-flow Flex item auto margin은 각 기존 layout 규칙을 따른다.

## 쌓임 맥락 및 순서

- 호스트 루트는 최상위 쌓임 맥락을 만든다. 숨긴 루트의 배경과 테두리는 그리지 않는다. 루트와 자손이 모두 숨겨지면 그리기 및 입력 대상 목록은 비지만 루트의 배치 프레임은 남는다.
- positioned relative/absolute에서 `z-index:auto`는 paint상 pseudo-context이며 내부 일반 paint를 묶어 그리되 그 자손 stacking context를 격리하지 않는다.
- positioned relative/absolute integer 값은 자손을 원자적으로 paint하는 실제 stacking context다.
- fixed box는 `z-index:auto`에서도 실제 stacking context를 만들며 integer 값은 그 context 안 stack level이다.
- static Flex 항목의 `z-index:auto`는 항목 배경과 그 안의 일반 흐름 자손을 함께 그린다. 위치 지정 자손의 쌓임 수준은 실제 조상 맥락을 따른다.
- static Flex item의 `z-index`가 auto가 아니면 실제 stacking context를 만든다. static Block box의 z-index는 stack level 효과가 없다.
- 각 실제 context는 제한된 box 유형에 대한 CSS paint phase와 stack level 순서를 따른다. Block-level box는 기존 Block paint 순서, in-flow Flex item의 computed `order`는 해당 Flex container 안에서만 적용하고, positioned `auto` pseudo-context 및 0은 같은 context-local phase, 양수/음수는 level 오름차순으로 처리한다. `row-reverse`/`column-reverse`의 computed `order`와 front-to-back pixel 순서를 같은 값으로 추론하지 않는다. static Flex item의 non-auto `z-index`는 실제 context이며 non-context Flex item의 자손 context는 상위 context에 참여할 수 있다.
- Flex 컨테이너의 absolute·fixed 자식은 지정한 `order`를 무시하고 `order:0`으로 다룬다. 같은 쌓임 수준에서는 `order`를 반영한 문서 순서로 그린다. 예를 들어 `z-index`가 모두 0이면 `order:-1` 항목, absolute 자식, `order:2` 항목 순으로 쌓인다.
- `z-index:auto`인 static 항목은 배치한 순서로 그린다. `row-reverse`와 `column-reverse`에서는 줄 안에서만 역순이고, `wrap-reverse`에서는 줄의 순서가 뒤집힌다. 정수 `z-index` 항목과 위치 지정 상자는 뒤집지 않는다. 한 줄로 놓인 [7,596개 장면](evidence/c12-4-flex-paint-order-2026-12-22/README.md)과 여러 줄이거나 중첩된 [6,288개 장면](evidence/c12-4-flex-line-order-2026-12-23/README.md)의 그리기 순서와 입력 대상이 고정 Chrome과 같다. 대표 열 묶음은 Android 에뮬레이터와 iOS 시뮬레이터에서도 확인했다.
- 자식이 있는 static Flex 항목과 `z-index:auto`인 위치 지정 상자는 일반 흐름 자손과 한 묶음으로 그린다. `overflow`와 투명도를 다루는 프로필도 같다.
- 바깥 Flex 항목의 `order`는 그 안에 중첩된 쌓임 맥락과 위치 지정 상자에도 적용한다. 고정 Chrome은 부모가 다른 상자가 섞이면 `order`를 무시할 수 있어 결과가 다르다.
- pinned Chrome 154의 여덟 reverse/non-reverse Flex 방향·`order` 조합을 screenshot pixel로 확인했다. `row-reverse`와 `column-reverse`는 해당 겹침 fixture에서 source-first item의 pixel이 topmost였다. 이 경험적 결과를 limited runtime profile에 적용했으며 [W3C Flexbox Level 1 §4.3, §5.1](https://www.w3.org/TR/2025/CRD-css-flexbox-1-20251014/#flex-direction-property)의 reverse 값은 paint order를 바꾸지 않는다는 설명과 충돌한다. 따라서 구현은 pinned Chrome 호환 예외이고 표준 적합성이나 다른 엔진 일치를 뜻하지 않는다. Rust rank·WGPU pixel과 Android AVD `PixelCopy` 증거는 [reverse Flex 구현 근거](./evidence/c12-4-flex-reverse-paint-implementation-review-2026-10-11.md)에 기록했다.
- child context는 한 atomic item으로 부모 순서에 합친다. context 바깥에서 z-index를 전역 정렬하지 않는다. HostDocument/DOM source order, NodeId, 수명·접근성 순서는 paint rank 때문에 변경되지 않는다. 스냅샷의 좌표 판정은 최상단의 표시된 박스를 선택한다. 실제 터치 전달과 이벤트 전파 전체는 이 검증에 포함하지 않는다.

## RuntimeRenderSnapshot 및 backend

Style-to-render는 revision 검증이 끝난 HostDocument, computed styles, layout frames에서 ephemeral context staging을 만든다. 현재 `RuntimeRenderSnapshot`의 flat box 배열과 contiguous `paint_order=0..N-1`을 back-to-front CSS paint list로 유지한다. context tree는 painter 입력 생성에만 사용하고 public JS API나 native view hierarchy로 내보내지 않는다. Renderer는 계산된 순서만 소비한다. z-index parsing/sorting을 WGPU에 복제하지 않는다.

z-index·position·order·display·visibility가 바뀌면 새 style revision의 scene을 만들어야 한다. 오래된 paint order를 같은 geometry라는 이유로 재사용하지 않는다. 중복/누락 node, unsupported property, stale revision, allocation/overflow, 잘못된 style/layout node set은 부분 scene이 아니라 전체 오류다.

## 루트 프레임과 화면 표시 보고

[렌더링 스냅샷](../../crates/spinon-render/src/runtime/snapshot.rs)의 `root_frame_css_px()`는 루트에 배정된 CSS 좌표와 크기를 반환한다. [스타일 변환기](../../crates/spinon-style-to-render/src/runtime.rs)는 루트 노드 ID로 해당 프레임을 찾는다. 렌더러가 직접 만든 장면은 검증된 프레임을 `with_root_frame_css_px`로 붙일 수 있다. 빈 문서처럼 루트 정보가 없으면 `None`이다. 숨김 루트의 배치 프레임이 없거나 잘못되면 장면 생성을 거부한다.

예를 들어 화면이 320×240이고 숨긴 루트가 260×130이면 자식 110×60 하나만 표시해도 배치 보고 `root_frame_css_px`, 렌더링 보고 `render_root_css_px`, 화면 표시 보고 `root_css_px`는 모두 260×130이다. 루트 정보가 없으면 관련 크기 필드를 생략한다. 스크롤 오프셋과 화면 확대는 CSS 배치 크기를 바꾸지 않는다. 브라우저의 html·body 배경 전파는 별도 계약이다.

## 정상 장면 유지와 화면 무효화

[호스트의 장면 관리](../../crates/spinon-ffi/src/runtime_gpu/presentation.rs)는 문서 revision과 화면 요청 순번을 구분한다. 새 장면을 게시하는 중에 순번이 달라지면 장면 잠금을 풀기 전에 직전 정상 장면을 복원한다. 예를 들어 숨긴 div에 `visibility:collapse`인 자식을 붙여 변경이 거부되면 이전 장면은 **원래 revision**으로 남는다. 현재 순번의 그리기 요청은 이 장면을 다시 사용할 수 있다. 자식을 제거해 유효한 새 장면을 게시하면 그때 교체된다.

[RuntimeGpuHost의 그리기](../../crates/spinon-ffi/src/runtime_gpu/renderer.rs)는 [GPU 명령 제출](../../crates/spinon-render-wgpu/src/renderer/presentation.rs) 후에도 순번을 검사한다. 마지막 순번 검사와 표면 표시 호출은 무효화와 같은 잠금으로 직렬화한다.

- 무효화가 먼저 순번을 올리면 이전 순번의 표면 표시 호출은 실행하지 않고 그리기 요청에 `ERR_STALE`을 반환한다.
- 표시가 먼저 잠금을 확보하고 순번이 일치하면 표시 호출이 끝난 뒤 무효화가 순번을 올린다. 무효화가 성공해 반환된 뒤에는 이전 순번으로 새 표시 호출을 시작할 수 없다.

이 순서는 호스트가 관리하는 표면 표시 호출까지 적용한다. 이미 제출한 GPU 명령을 취소하거나 OS 합성기가 화면을 바꾸는 시간을 보장하지 않는다. 호스트를 거치지 않는 렌더러 직접 호출은 이 잠금을 공유하지 않는다. [두 경합 순서의 회귀 검사](../../crates/spinon-ffi/src/runtime_gpu/tests.rs)와 [GPU 제출 직후의 무효화 검사](../../crates/spinon-render-wgpu/src/renderer/surface_commit_tests.rs)를 함께 유지한다.

## 실패 입력과 미지원 trigger

C12.4는 가시성에 관계없이 최종 계산된 `opacity < 1`을 장면 생성 전에 해당 노드의 `UnsupportedComputedValue` 오류로 거부한다. 값이 없으면 `MissingComputedProperty`다. 투명도 그룹 합성은 [C19.2 전용 프로필](0069-c19-2-box-paint-opacity.md)에서 다룬다.

non-initial transform/perspective 효과, filter/backdrop-filter, layout/paint containment, `will-change` stacking trigger, blend/isolation, clip-path/mask, container-type/content-visibility, sticky, top layer 및 다른 stacking-context 생성 효과는 이 계약에서 구현하지 않는다. inline·author stylesheet source 검사와 Stylo diagnostic 검증이 CSS가 computed stage에 오기 전에 fail-closed해야 한다. 속성명만 찾고 허용/거부 값을 정하지 않는 것은 불충분하다. source preflight가 selector winner를 모르는 데 따른 보수적 과잉 거부와 computed-style 검사 경계를 구현 전 고정한다. 알려진 속성 예시만 비교하는 allowlist로 전체 입력 검사를 대체하지 않는다. `@media`/`@supports`·nested rule·custom property substitution이 검사를 우회하면 실패다.

오류에는 가능한 경우 `NodeId`, source ID, CSS property/value와 실패 경계를 포함한다. 자신 또는 조상이 `display:none`인 요소에는 `visibility`와 관계없이 배치 박스가 없다. 이 하위 트리를 그리기와 입력에서 제외한다. 일반 흐름과 최종 배치의 내부 프레임은 모두 (0, 0, 0, 0)이어야 한다. 둘 중 하나가 없거나 좌표 또는 크기가 남으면 장면을 거부한다. 너비와 높이만 0인 요소는 이 조건에 해당하지 않는다. 다시 배치할 때는 현재 가시성과 쌓임 맥락을 적용한다. paint builder의 명시적인 `Vec::try_reserve` 실패와 `u32` paint-order 변환 실패는 부분 scene 없이 반환한다. traversal은 반복형으로 구현한다. Rust의 모든 infallible allocator 호출까지 OOM 복구를 보장하지 않는다. 실패 뒤 이전 revision scene을 새 revision으로 간주하거나 일부 node만 새 순서로 제출하지 않는다.

## C12.4.1 개발 빌드의 CSS 작업 스레드 깊이

워크스페이스의 개발·테스트 빌드는 [CSS 작업 스레드](../../crates/spinon-runtime/src/session/ua_cascade.rs)에 8 MiB를 요청한다. 루트부터 세는 문서 깊이의 임시 상한은 1,024다. 예를 들어 한 변이 1px인 블록을 1,024단계 중첩하면 모든 배치 프레임과 그리기 상자를 순서대로 전달한다. 한 단계를 더 붙이면 첫 초과 노드의 ID와 `tree_depth_exceeded`를 반환하고 이전 결과를 지운다. 초과 부분을 제거한 뒤에는 같은 작업 스레드에서 새 리비전을 처리한다.

[호스트 검증](evidence/c12-4-worker-depth-debug/README.md)은 macOS arm64의 블록·Flex·고정 트랙 Grid 입력을 다룬다. 초기 HTML 파싱 한도와 모바일 앱 빌드 설정은 유지한다.

## 비교와 완료 기준

[HTML 구조 요소 비교 결과](evidence/c12-4-semantic-visibility-2026-12-20/README.md)에서 `main`의 숨김을 상속한 `section` 안에 `visibility:visible`인 `article`을 두면 그 위의 숨겨진 `nav`를 건너뛰고 article이 선택된다. 이 규칙은 요소의 이름과 부모 관계를 유지한다. 별도 기본 스타일이나 접근성 역할을 부여하지 않는다.

[루트 가시성 비교 결과](evidence/c12-4-root-visibility-2026-12-20/README.md)에 세 단계의 프레임과 마지막 화면 표시 보고, Android PixelCopy와 iOS Metal 표면 표본을 기록했다.

[배치 제외와 재표시 비교 결과](evidence/c12-4-display-suppression-2026-12-20/README.md)에서는 같은 여섯 노드를 유지하며 부모의 표시 방식을 두 번 변경했다. 세 단계의 배치와 그리기 순서, 마지막 단계의 표면 색을 비교했다.

[가시성 상속 비교 결과](evidence/c12-4-inherited-visibility-2026-12-20/README.md)는 부모 수준 2 안의 자식 수준 9가 바깥 형제 수준 3을 넘지 못하는 경우와 `auto`에서 순서가 뒤집히는 경우를 구분한다.

[여러 빈 div의 비교 결과](evidence/c12-4-multiple-hidden-leaves-2026-12-20/README.md)는 세 요소가 겹치는 장면을 기존 기하 행렬과 별도로 다룬다.

2026-12-20의 [모바일 실행 기록](evidence/c12-4-visibility-hidden-empty-leaf-runtime-2026-12-18/mobile-verification-2026-12-20.md)에서 숨긴 빈 div를 포함한 새 행렬과 검증 한계를 확인할 수 있다. [프로필 경계 검토](evidence/c12-4-visibility-hidden-empty-leaf-runtime-2026-12-18/opacity-profile-review-2026-12-20.md)는 별도 렌더러·런타임 검사를 다룬다. 아래의 21개 지원 장면과 iOS 8개 표본은 2026-10 초기 구현의 기록이다.

고정 Chromium `154.0.8037.98` / revision `b859317bf11f6be47f9b7799ec690a0a42a1fb33` fixture를 사용한다. Geometry는 node별 CSS px frame, stacking은 독립 기대값과 고정 overlap pixel로 비교한다. 여덟 reverse Flex microfixture 조합은 Rust paint-rank와 WGPU offscreen 표본 모두 기대값과 일치했다. Android API 37 AVD의 [실제 `SurfaceView` pixel run](./evidence/c12-4-android-surface-pixels-2026-10-11/run-c124-20261011T100934321Z-68d7a5c4/comparison.json)은 지원 scene 21/21, 표본 22/22, 최대 채널 오차 0이다. iPhone 17 Pro / iOS 26.2 Simulator의 [실제 WGPU Metal surface pixel run](./evidence/c12-4-ios-metal-surface-pixels-2026-10-11/run-c124-ios-20261011T105945959Z-ce5b401c/comparison.json)은 8개 reverse Flex 방향/order 조합 8/8, 채널 허용 오차 0이다. 두 실행은 Simulator/AVD의 제한 표본이며 hardware GPU 증거가 아니다. pixel channel 오차는 `1/255` 이하이며 context atomicity·rank·node set에는 pixel tolerance를 적용하지 않는다. 평균값으로 개별 실패를 덮지 않는다.

각 지원 frame의 축 오차는 `0.5 CSS px` 이하이고 기존 C10.3.2/C10.3.5 및 C12.1–C12.3 geometry는 변하지 않아야 한다. Android/iOS 실행은 해당 근거에 기록된 simulator·실기기 범위를 유지하며, 한 플랫폼 결과를 다른 플랫폼 pixel 결과로 대신하지 않는다. WPT 전체 통과·웹 CSS 전체·border/gradient/shadow/opacity/transform·성능 향상으로 확대하지 않는다.

계획 검토, profile 계약 검토, PR 문서 검토, 실제 구현 검토는 서로 대체하지 않는다. 내부 숫자 버전은 계속 `0.1.0`으로 고정한다. Android API 37 AVD 26-scene runtime matrix는 21개 지원·5개 기대 거부였고, 지원 fixture node 64개 frame은 pinned Chrome과 최대 오차 0 CSS px였다. Android `PixelCopy`는 지원 장면 21/21·표본 22/22·최대 채널 오차 0으로 끝났다. iOS Metal surface 표본은 8/8 exact pixel로 통과했다. iOS 26.2 Simulator 전체 runtime matrix도 26개 scene 중 21개 지원·5개 기대 거부가 일치했고, 지원 node 64개의 frame 최대 오차는 0 CSS px였다. 두 Simulator에서 session 0·1·2·4·8 누적 생성 및 해제 비용도 측정했다. iOS/Android process memory 결과는 CSS worker stack 단독 비용이 아니며, Android AVD `VmSize` 증가 원인은 권한 제한으로 매핑을 읽지 못해 미확정이다. AVD ANGLE/SwiftShader 결과는 hardware GPU 증거가 아니다. Chrome WPT 후보는 기준 엔진의 의미 확인이며 Spinon 적합성 결과가 아니다. 깊은 HostDocument 제한은 Android API 37 AVD와 iOS 26.2 Simulator 앱 경로에서 1,024 성공·1,025 거부·새 revision 복구를 확인했다. 실기기 RSS, thread별 stack commitment, Spinon WPT 실행, 전역 allocator OOM 복구는 미완료다. painter `Vec::try_reserve` 오류 주입은 실제 전역 allocator OOM 복구를 증명하지 않는다. C12.4와 공개 CSS/API 지원은 미완료다.

## 표준·관련 자료

- [CSS2.2 Appendix E](https://www.w3.org/TR/CSS22/zindex.html)
- [CSS Positioned Layout Level 3 · 2025-10-07 WD](https://www.w3.org/TR/2025/WD-css-position-3-20251007/)
- [CSS Flexbox Level 1 · 2025-10-14 CRD](https://www.w3.org/TR/2025/CRD-css-flexbox-1-20251014/)
- [C10.3.2 Flex order contract](0051-c10-3-2-flex-order.md) · [C10.3.5 positioned Flex contract](0056-c10-3-5-positioned-flex.md) · [C12.3 fixed contract](0057-c12-3-fixed-viewport.md)
- [C12.4 implementation plan](../../plan/c12-4-stacking-context.md)
