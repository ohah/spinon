# C11.4 · 기본 Root HTML `fit-content(calc())` 실행 계획

**상위 계획:** [C11.4 Grid track sizing](./c11-4-grid-track-sizing.md) · [현재 Chrome 158 기준 관찰](../spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/chrome-reference.md) · [원시 Chrome 수집값](../spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/chrome-capture.json) · [기존 attach 검사](../spec/internal/evidence/c11-4-default-render-anonymous-grid-frame-guard-2026-11-22/cyclic-calc-attach-followup-2026-11-29.md)

**상태:** 계획은 2026-12-07에 main 커밋 `46763dc90254c7d04aae50707822ad736bf1202a`로 병합됐다. 제한 기능 구현은 `feat/c11-4-fit-content-calc-runtime` 작업 트리에 있으며 아직 main에 병합되지 않았다. Chrome 158의 네 고정 scene을 기본 Root HTML runtime 경로에 연결했다. pass25에서 projection/layout의 20px 반대 축 계약 불일치를 수정하고 pass26에서 row calc 거부의 오류 property가 열로 잘못 보고되던 결함을 고쳤다. pass26 focused 결과는 layout 9/9·직접 content child profile 5/5·projection 4/4·축 진단 1/1·cascade 1/1·RuntimeSession geometry 1/1·profile 거부 1/1, rustfmt/diff check 통과다. Android API 37 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 네 scene 및 같은 세션 revision `1 → 2(거부) → 3(복구)`를 확인했고, 기본/opt-in Debug artifact 경계를 다시 검사했다. [현재 소스 근거와 pass26 수정](../spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/README.md)은 화면·로그·해시·검토와 제한을 기록한다. 전체 C11.4/C11 완료, WPT 적합성, 실기기, Release bundle 또는 mobile surface pixel을 주장하지 않는다. 공식 `78/214`와 내부 계약 `0.1.0`은 유지한다.

## 목표와 지원 모양

기본 `RuntimeSession::new_runtime_gpu_with_root_html()`의 CSS Cascade → style-to-layout projection → `spinon-layout` 입력 검증 → Taffy → render snapshot에서 아래 네 장면을 지원하고 Chrome과 비교한다. 계획 병합 뒤 진행 상태를 반영한 현재 문서 해시는 [계획 검토 20개 pass08](./c11-4-cyclic-fit-content-calc-root-html-runtime-plan-review-20-pass08.md)에서 다시 검토한다.

| 장면 | Root 크기 | explicit tracks | 검증 목적 |
| --- | --- | --- | --- |
| cyclic column | `width:max-content;height:20px` | columns `fit-content(calc(50% + 4px))`; rows `auto` | 순환 column 한도와 실제 CSS의 반대 축 auto 결합 |
| cyclic row | `width:20px;height:max-content` | columns `20px`; rows `fit-content(calc(50% + 2px))` | 순환 row 한도 |
| definite column | `40px × 20px` | columns `fit-content(calc(50% + 4px))`; rows `20px` | definite percentage basis 대조 |
| definite small cap | `10px × 20px` | columns `fit-content(calc(50% + 4px))`; rows `20px` | 낮은 한도에서 min/max clamp 대조 |

네 장면은 공통 fixture 규칙으로 Grid container의 `align-content:start`와 `justify-content:start`를 사용한다. 이는 트랙과 item의 시작점을 고정해 Chrome 기준 frame을 비교하기 위한 입력이다. 이 후보에서 허용하는 추가 정렬 값은 이 두 속성의 `start`뿐이며, 같은 제한 calc 트랙 모양을 가진 Root HTML Grid container에만 적용한다. layout typed input에서는 `align-content: Position(Start, safety=None)`와 `justify-content: Position(Start, safety=None)`만 이 CSS 값을 나타내는 허용 표현이다. `normal`, `flex-start`, 안전 한정 정렬, `center`, `end`, `stretch`, 분배형 정렬, item 정렬은 이 후보에서 허용하지 않는다.

순환 column 장면은 `grid-template-rows:auto`를 유지한다. 이전 시도처럼 `20px` explicit row로 바꿔 projection 거부를 피하지 않는다. 고정 height 20px는 현재 Grid layout 검증의 반대 축 definite 조건을 만족하며 Chrome에서의 사용 geometry가 기존 기준과 같은지 다시 확인한다. Grid item은 `width/height:auto`, `min-width/min-height:0`인 실제 CSS 입력으로 두어 max-content contribution, stretch, automatic minimum을 우회하지 않는다. 각 item은 fixture처럼 양의 고정 px `width`와 `height`를 가진 직접 자식 하나만 허용한다. content child의 min/max constraint는 `auto`, `aspect-ratio`는 없고, root/item/content 모두 positioning은 초기 static/inset-auto 값이어야 한다. item `order`는 0이고 `align-self`·`justify-self`는 `auto`여야 한다. 추가 자식·중첩 Grid·장식·position·margin/padding/border·다른 intrinsic sizing은 이 제한 slice에서 거부한다.

## Admission 및 layout 계약

### Cascade와 projection

- Root HTML `fit-content(calc())`는 computed typed track과 `LayoutCssMath`로 전달한다. 이번 slice가 허용하는 AST는 최상위 정확히 두 항인 `Sum`, 유한하고 0 이상인 `LengthPx` 1개와 유한하고 0 이상인 `Percentage` 1개다. 두 항은 직접 항만 허용하며 음수 항·단항 `Negate`는 거부한다. 중복 차원·누락·추가 항·중첩/곱셈/Min/Max/Clamp·비유한 값도 거부한다. 이 좁은 양수 profile 밖의 계산식은 별도 계획과 Chrome 기준을 먼저 추가한다.
- 양 축의 `ComputedCssMath`와 `LayoutCssMath` 표현은 각 crate 경계에서 각각 검사한다. ID 존재/중복, node 소유자, GridTemplateColumns/Rows property binding은 기존 layout-wide validator가 계속 검사한다.
- `grid-template-rows:auto`와 단일 column `fit-content(calc())` 결합은 정확한 Root HTML row-flow shape에서만 허용한다. 역방향 row `fit-content(calc())`는 단일 fixed-px column과 결합할 수 있다. auto-repeat, named lines, areas, dense/column flow, implicit column sizing, 추가 intrinsic explicit track은 이 slice에서 허용하지 않는다.
- fixture의 `align-content:start`와 `justify-content:start`는 위의 제한 calc track 후보에 속한 Grid container에 한해서만 허용한다. Cascade/projection 값뿐 아니라 직접 `LayoutInput`에서도 typed `Position(Start, safety=None)` 표현만 각각 허용한다. item `order:0`, `align-self:auto`, `justify-self:auto` 이외 값은 거부한다. fixed-size content child도 min/max constraint와 aspect ratio를 확인하며, 세 노드의 positioning과 content의 grid metadata가 profile 밖이면 거부한다. 유효 track 모양에 다른 정렬 값을 넣거나, 무효 이웃 track 모양에 `start`를 넣은 projection 거부와 direct layout 경계 거부를 확인한다.
- Grid 입력의 값과 AST 검사 뒤에도 mode별 admission을 유지한다. column cyclic 결합은 `RootHtmlIntrinsicTrackSizingV1`, 다른 세 장면은 `RootHtmlFitContentV1`로 전달되므로 양 mode를 각각 테스트한다.
- 계산식·track·child admission 실패는 해당 요청의 revision과 연결된 오류로 끝나야 하며 실패 revision을 `Ready` snapshot으로 게시하지 않는다. 같은 `RuntimeSession`에서 잘못된 이웃 입력 뒤 유효한 네 scene을 다시 실행해 전체 typed track·frame·revision key가 복구되는지 확인한다. 실패 직전 화면/frame 보존은 이 계약의 일부로 주장하지 않는다.

### Layout과 Taffy

- `RootHtmlIntrinsicTrackSizingV1`은 현재 calc fit-content track을 intrinsic-track profile 검사에서 거부한다. 이 경로에서는 단일 제한 calc fit-content track과 반대 축 explicit `auto`의 조합만 별도 허용하고, container는 `width:max-content`, 양의 fixed height, 무 gap/무 border/무 padding/visible overflow 등 기존 Root HTML 계약을 만족해야 한다. 다른 intrinsic track과의 혼합은 계속 거부한다.
- `RootHtmlFitContentV1`의 calc 식별·AST shape 검사와 Taffy 변환도 직접 `LayoutInput` public boundary에서 검증한다. cyclic row·definite column·small-cap은 이 mode의 독립 대조다.
- `RootHtmlFitContentV1`에서 제한 calc track을 가진 경우에만 Grid item의 auto/fixed width·height와 min-width/min-height 0을 허용한다. 이번 네 scene은 item의 auto size와 zero minimum, 한 개 직접 자식의 양수 고정 px 크기를 쓴다. 나머지 item constraint, position, placement, node ownership은 기존 검사를 유지한다. `RootHtmlIntrinsicTrackSizingV1`의 기존 auto item·zero minimum 검사는 회귀 확인한다.
- calc ID가 Taffy fit-content maximum에 실제로 연결되는지, definite basis와 intrinsic pass 뒤의 cyclic percentage 재계산이 Chrome geometry에 맞는지 실행으로 증명한다. AST admission 또는 direct layout unit test만으로 cyclic 동작을 완료 처리하지 않는다.
- CSS root dimension이 Grid percentage basis로 어떻게 판정되는지 기존 `RootSizingPolicy`/`DefiniteAxes`와 대조한다. column cyclic case의 반대 축 height를 명시하는 것이 CSS 결과를 바꾸지 않는지는 Chrome fixture에서 확인한다.
- 지원되는 Grid item은 fixture와 같은 한 개 직접 자식만 가지며 child의 양의 고정 px width/height, min/max `auto`, no aspect ratio, item auto size와 zero minimum을 함께 검사한다. root/item/content 세 노드의 positioning은 기본 static와 inset auto만 허용하고, item/content의 중첩 Grid metadata도 거부한다. 추가 child·중첩·장식·position·box edge·비유한 또는 음수 크기는 거부한다. 이 조건이 기존 admission과 일치하지 않으면 계획을 수정하고 다시 검토한 뒤 구현한다.

## 오라클과 판정 기준

독립 기준은 `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`, Chrome `158.0.8127.89`, viewport `1280×633`, DPR 1이다. 실행 파일 SHA-256은 `730b301760e6edd2455ed8adaf020114b33f144ae7eb3a347c7de7716070eab5`, 현재 저장 fixture SHA-256은 `27af65b3d25c2366d6c19f8c6135aa377abb850e41ebad7db21542f95d94a9b3`다. 수정 fixture를 Agent Browser로 재관찰했고 네 장면의 현재 geometry는 아래 표와 같다. 모든 장면에서 computed typed track, root/item/content frame, cascade/layout/render revision 일치 여부를 확인한다. frame 오차 한계는 CSS px `0.02`다.

| 장면 | Chrome 관찰값 | item/content |
| --- | --- | --- |
| cyclic column | root `[0,0,50,20]`; cap `29px`; rows auto 사용 크기 `20px` | item `[0,0,29,20]`; content `[0,0,50,20]` |
| cyclic row | root `[0,20,20,40]`; cap `22px` | item `[0,20,20,22]`; content `[0,20,20,40]` |
| definite column | root `[0,60,40,20]`; cap `24px` | item `[0,60,24,20]`; content `[0,60,50,20]` |
| definite small cap | root `[0,80,10,20]`; cap `9px` | item `[0,80,9,20]`; content `[0,80,20,20]` |

원시 관찰값과 UA Client Hints는 [Chrome capture](../spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/chrome-capture.json)에 기록했다. 이는 Chrome DOM geometry 기준이며 Spinon runtime 결과, Android/iOS surface pixel 또는 WPT 적합성 결과는 아니다.

## 구현과 검증 순서

1. 계획 병합 커밋과 [계획 검토 20개 pass08](./c11-4-cyclic-fit-content-calc-root-html-runtime-plan-review-20-pass08.md)를 확인한다. 계획이나 입력 계약을 바꾸면 새 계획 검토를 먼저 완료한다. 현재 상태는 계획 병합 뒤 제한 구현을 진행하는 단계다.
2. fixture를 네 장면의 최종 CSS shape로 수정하고 실제 저장 hash를 계산한다. Chrome에서 geometry·computed style을 재관찰한다.
3. Cascade predicate와 incremental invalidation이 허용 AST만 보존하는지 확인한다. 단순 malformed/인접 invalid AST는 거부한다.
4. projection에서 정확한 `fit-content(calc()) + rows:auto` intrinsic 결합 및 `RootHtmlFitContentV1` calc profile을 mode별로 연결한다. named lines, repeat, 추가 intrinsic track 등의 invalid neighbor는 계속 거부한다.
5. layout public boundary에서 calc ID·owner·axis property·AST shape을 검사한다. 두 mode의 Grid item auto sizing/minimum 조건과 기존 Fixed/px/%/intrinsic 테스트를 회귀 확인한다.
6. Layout 단위 테스트로 binding, malformed AST, exact finite math, auto item 및 zero minimum을 확인한다. projection 검사는 두 alignment `start`의 허용과 잘못된 정렬값·이웃 track shape의 거부를, direct layout 검사는 정렬의 typed 표현과 item `order`·self-alignment, content min/max·aspect ratio 및 모든 참여 노드 positioning의 exact 값만 허용하는지 포함한다. 별도 Taffy direct input은 definite sizing을 검사하되 cyclic RuntimeSession 검증으로 대체하지 않는다.
7. 고정 HTML을 기본 parsed RuntimeSession으로 실행하고 네 scene의 cascade/layout Ready, typed tracks, revision key, root/item/content frame을 검사한다. wait는 5초로 제한한다.
8. Chrome과 final fixture hash·viewport/DPR·네 geometry를 비교한다. 관련 style, projection, layout, runtime 테스트와 `cargo fmt --all -- --check`를 실행한다. 저장 공간 부족이나 실행 오류는 미실행으로 기록한다.
9. fixture adapter, FFI 심볼과 payload는 전용 opt-in `*-fixture-test` feature에만 둔다. 기본 앱/runtime artifact에는 fixture ID·테스트 심볼·고정 payload가 빠지고 fixture-test positive control에는 들어가는지 Android/iOS 양쪽에서 확인한다. iOS는 Swift route뿐 아니라 Objective-C++ 브리지 선언과 구현도 compile-time feature 조건으로 제거되는지 검사한다.
10. Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator의 fixture-test 앱에 동일한 네 장면을 연결해 각각 새 설치·실행 marker, scene ID, typed track, root/item/content frame과 실패 상태를 수집한다. AVD backend와 simulator는 기록하되 이 smoke를 hardware GPU나 surface pixel parity로 부르지 않는다. 플랫폼 실행이 불가능하면 미검증으로 남기고 완료 처리하지 않는다.
11. 구현 뒤에는 실제 변경 코드와 실행 결과를 대상으로 새로운 실패 관점 20개를 검토한다. 계획 검토표를 재사용하지 않는다.
12. 현재 작업 트리의 다른 C11/R11 작업과 이전 브랜치 이력을 섞지 않도록 `origin/main` 기준 feature-only diff를 먼저 분리한다. 이 후보 파일·hunk만 포함되는지 확인하고, 실제 PR diff는 계획/구현 검토와 별개의 30관점으로 검토한다.
13. 공개 CSS 상태표와 `spec/STATUS.md`, 선택한 Tailnet 미리보기를 정확한 지원 제한 및 미검증 항목과 동기화한다. 상위 C11.4/C11 완료 체크, 공식 완료 수, 계약 버전은 올리지 않는다. GitHub Pages는 배포하지 않는다.

## 완료 판정

네 장면이 기본 RuntimeSession에서 Ready가 되고 typed calc track과 frame이 Chrome 허용 오차 안에서 일치해야 이 제한 slice를 통과로 기록한다. invalid-neighbor가 기존 admission에서 fail-closed여야 한다. direct Taffy 테스트, cascade/projection 통과만으로는 충분하지 않다. 결과는 C11.4 전체, 전체 CSS Grid, WPT 적합성, 모바일 surface pixel 또는 하드웨어 GPU 동작을 증명하지 않는다.
