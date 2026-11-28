# C11.4 · five-fit repeated-text row-span item별 `min-height:0|auto`

**상태:** PR #1372는 bounded slice로 2026-11-12 Rebase and merge 완료(merge SHA `15b7263c7045c7f55f02d74307605a6d85b35ee5`). 현재 후속 검증은 five-fit mixed residual-rounding 범위이며 C11.4/C11 완료 판정이 아니다. pass04의 12/12 full matrix와 68개 입력 hash closure는 공유 checkout HEAD `a4207f9`에서 나온 역사적 current-source 근거이며 이 PR commit `08b6873` 검증은 아니다. pass04 focused layout 80/80, RuntimeSession selector 1/1, 인접 profiles 6/6, feature-scoped Clippy 두 crate, `cargo fmt`/`git diff --check` 통과 기록도 같은 checkout의 결과다. 기본 `spinon-layout` suite는 569 pass/1 unchanged C15 failure였다. five-fit 구현 검토는 20 PASS/0 PARTIAL/0 BLOCKER로 기록됐으며 PR diff 필수 30관점 검토와는 별개다. 포함된 fixture-only default-render frame fallback 검토는 19 PASS/1 PARTIAL/0 BLOCKER이며 cyclic fit-content calc scene은 미실행이다. C11.4/C11 미완료, 공식 `78/214` 유지.

**기준 구현:** [five-fit row-span `min-height:auto`](./c11-4-root-html-repeated-text-row-span-five-fit-auto-minimum.md) · PR [#1360](https://github.com/ohah/spinon/pull/1360)

**선행 mixed 구현:** [six-fit row-span item별 minimum mask](./c11-4-root-html-repeated-text-row-span-mixed-auto-minimum.md) · PR [#1369](https://github.com/ohah/spinon/pull/1369)

**사전 입력:** [five-fit uniform Chrome matrix](../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-five-fit-auto-minimum-precomparison-2026-11-11/README.md) · [기본 fixture](../tests/fixtures/css/c11/root-html-grid-repeated-text-row-span-five-fit-auto-minimum-precomparison.html)

**혼합 mask 사전 결과:** [Chrome 157 관측과 독립 검증](../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-five-fit-mixed-auto-minimum-precomparison-2026-11-12/README.md)

## 결손과 목표

기본 parsed Root HTML은 six-row repeated-text row-span의 five-fit profile에서 span item 전부가 `min-height:0`이거나 전부 `min-height:auto`인 두 상태를 지원한다. 현재 한 item만 값을 바꾼 mixed profile은 `RuntimeSession`이 atomic rejection한다. CSS Grid의 automatic minimum은 grid item마다 계산된다. 따라서 다섯 `fit-content()` track을 갖는 기존 profile에서도 각 span item의 0/auto 조합을 개별적으로 표현해야 한다.

이 slice는 PR #1360의 다섯 typed cap과 singleton tail, 두 row-span topology, 고정 direct-text payload를 유지한다. 다섯 span item topology에는 32개 mask, span-2/span-3 topology에는 16개 mask를 연결한다. 첫 explicit-row empty control은 모든 경우 `min-height:0`으로 고정한다. six-fit, auto-placement, 다른 fit 개수·owner·text grammar와 일반 CSS admission은 바꾸지 않는다.

## 규범과 비교 모델

규범 기준은 [CSS Grid Layout Module Level 1 · 2025 CRD §6.6](https://www.w3.org/TR/2025/CRD-css-grid-1-20250326/#min-size-auto), [§7.2.1](https://www.w3.org/TR/2025/CRD-css-grid-1-20250326/#track-sizes), [§11.5.1](https://www.w3.org/TR/2025/CRD-css-grid-1-20250326/#algo-spanning-items)다. 이 fixture에서는 item의 computed overflow가 scrollable이 아니고, item이 `auto` minimum track을 span하며, span 내부에 flexible track이 없을 때만 `min-height:auto`의 content-based minimum이 적용된다. `fit-content()` 인자는 이 content-based minimum의 상한이 아니다. Mask bit별 eligibility를 계산하며 item끼리 minimum 값을 공유하지 않는다.

기준 구현은 Agent Browser 0.31.1이 실행하는 HeadlessChrome 157, macOS arm64, DPR 1이다. 기존 definite `40×220px` Grid, `40px` column, explicit `10px` row, zero gap, LTR sparse row flow, visible overflow, monospace 10px/line-height 10px direct-text 입력을 유지한다. 고정 item placement는 다섯 span-2 item 또는 span-2/span-3 혼합 네 item이고 각 family의 DOM source order를 forward/reverse로 바꾼다.

| 축 | 전체 고정 조합 |
| --- | --- |
| 여섯-member `grid-auto-rows` list | fit 위치 조합 6 × 다섯 typed cap 순열 120 × singleton tail 3 = 2,160 lists |
| minimum masks | span2Six A–E: 32 · span2Span3Six A–D: 16 |
| DOM order / alignment | family별 forward·reverse × `start`·`stretch` |
| 전체 관측 | 2,160 × (32×2 + 16×2) × 2 = 414,720 scenes |

Mask bit 순서는 semantic item ID 오름차순 A, B, C, D, E이며 span2Span3Six은 A–D만 쓴다. `minimumMask=0`은 기존 `min-height:0` baseline이고 all-bits-set mask는 기존 uniform `min-height:auto` candidate다. 이 두 endpoint가 기존 34,560-scene 관측과 일치해야 한다. 중간 mask는 브라우저에서 새로 관측하고 독립 검증한다. 모든 scene의 grid/item/payload frame, used row, computed track serialization, line count, overflow, mask와 owner metadata를 보존한다.

### Chrome 157 사전 관측 결과

414,720개 장면과 모든 mask·track list가 수집됐고 독립 verifier가 전체 scene을 확인했다. 기존 uniform five-fit 관측과 endpoint 34,560개를 재비교해 최대 geometry 차이 `0 CSS px`를 확인했다. Automatic-minimum eligible item의 payload content-floor 위반은 0건이었다. `min-height:0`에서는 payload-floor 미달 132,480건과 Grid block-end 초과 1,440건을 관측했고, `min-height:auto`에서는 Grid block-end 초과가 없었다. 이 차이는 후보 코드의 보장이 아니라 기준 브라우저 관측이며 RuntimeSession에서 재검증한다.

Source-order 반전과 non-auto alignment의 최대 geometry 차이는 각각 `0 CSS px`; span frame과 covered rows 합의 최대 오차는 `0.00045 CSS px`였다. 따라서 현재 범위와 판정 기준으로 제한 구현을 시작할 수 있다. 이 결과는 Chrome oracle일 뿐 Spinon 구현 결과나 일반 CSS 지원을 뜻하지 않는다.

## 구현 전 독립 판정 기준

- Observation 수는 정확히 414,720이며 track list 2,160개, topologies 4개, alignment 두 값, 32/16 masks 전부를 빠짐·중복 없이 포함한다.
- 각 mask에서 item별 computed `min-height`가 mask bit와 일치하고 empty explicit-row control은 0이다. 모든 candidate item은 기존 visible, non-scrollable overflow다.
- Automatic-minimum eligibility는 해당 item의 실제 spanned tracks에서 `auto` minimum 또는 `fit-content()`의 `auto` minimum을 찾아 계산한다. span track 중 flexible track이 있으면 eligible로 세지 않는다.
- `min-height:auto` eligible item의 content floor와 visible payload clipping/overflow를 검사한다. Baseline과 candidate의 기대 차이를 사전에 0으로 가정하지 않는다.
- Source order reversal은 semantic item ID별 row/frame/payload frame을 보존해야 한다. `stretch`는 singleton `auto` tail에서만 남은 공간을 늘릴 수 있으며 `min-content`/`max-content` tail을 늘리지 않는다.
- 기존 five-fit uniform matrix의 mask 0/all-auto endpoint, #1369 six-fit mixed matrix, three-/four-fit row-span과 five-fit auto-placement controls를 회귀로 둔다.
- Geometry 비교 오차는 최대 `0.01 CSS px`다. Chrome 관측은 독립 기준 구현일 뿐 제품 결과·시뮬레이터 결과를 대신하지 않는다.

## 제한 admission과 구현 검증 관문

1. 이 계획을 별개의 실패 경로 20개로 구현 전 검토하고 그 결과를 반영한다.
2. Style projection과 Layout admission은 exact existing five-fit row-span topology/list에서만 span item의 mixed `min-height:0|auto`를 추가 허용한다. 첫 empty explicit-row control은 0으로 고정한다.
3. Five typed caps `[0px, 10px, 20%, 30px, 40px]`는 각각 한 번, tail은 `min-content|max-content|auto` 중 하나여야 한다. List는 정확히 여섯 member며 cap authored position/type을 보존한다.
4. Uniform all-zero/all-auto input과 32/16 mixed masks를 모두 허용한다. Control auto, extra item, unsupported placement, changed text/font/edge/overflow, indefinite percentage, wrong cap/tail/list, another Grid owner와 non-five-fit row-span은 fail-closed rejection한다.
5. Chrome 기준 observation은 414,720 scenes 전체를 유지한다. RuntimeSession은 독립 검증된 균형 sample 3,984 scenes와 기존 uniform endpoint 34,560 scenes를 실행한다. Sample은 120개 typed-cap 순서를 모두 포함하고, 18개 fit-position/tail 대표 문맥에서는 두 topology family의 모든 중간 mask를 교차하며, 나머지 102개 cap 순서는 topology별 회전 mask를 사용한다. 기존 endpoint matrix는 2,160개 track list 전체에서 mask 0과 all-auto를 확인한다. Sample subset 자체를 원본 oracle과 다시 대조한 뒤 frame, row, text line, source order, alignment, automatic minimum, content floor, grid-end overflow 및 revision owner를 비교한다. 전체 Chrome matrix와 RuntimeSession sample을 같은 크기의 결과로 표현하지 않는다. Negative fixture rejection은 partial snapshot을 내지 않으며 같은 세션의 다음 유효 revision은 recovery해야 한다.
6. Track trace rounding이 mixed five-fit에서 baseline/all-auto endpoint와 맞는지 검사한다. 필요하면 rounding 정책은 새 독립 oracle와 edge tests 없이 넓히지 않는다.
7. Layout, Style projection, RuntimeSession focused tests와 existing one-/two-/three-/four-/five-/six-fit span·placement·rounding·rejection 회귀를 실행한다. 변경 Rust는 `cargo fmt --all -- --check`와 영향 crate Clippy를 확인하고 기존 baseline failure는 별도로 남긴다.
8. Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 opt-in C04.10 runtime GPU fixture-test 앱으로 C11.4 `fit-content-spanning-wpt` 인접 scene을 실행한다. 현재 harness에는 five-fit mixed profile이 직접 등록되어 있지 않다. `layout=ready`, expected frames, strict environment와 presentation-identity match를 확인하되 이 scene은 five-fit mixed RuntimeSession matrix, 414,720 scene parity 또는 표면 pixel parity를 대체하지 않는다. 실행 후 task-owned emulator/simulator와 Agent Browser를 닫는다.
9. 구현/runtime 동작을 새로운 실패 관점 20개로 검토하고 PR diff는 필수인 30개 독립 관점으로 따로 검토한다. Head SHA와 실제 PR diff를 대조하며 미통과 리뷰를 고친다.
10. Merge 후 plan, 내부 계약 0059, `spec/STATUS.md`, public roadmap과 Tailnet preview를 실제 결과에 맞춘다. C11.4/C11과 공식 `78/214`, 내부 numeric contract `0.1.0`은 변경하지 않는다.

## 제외

일반 CSS parser/admission, public API·FFI, auto-placement, six-fit 및 다른 fit-count row-span, arbitrary cap/order/topology, replaced/anonymous/nested items, scroll/clipping, WPT 전체, 실기기, hardware GPU, surface/compositor pixel parity, C11.4/C11 완료는 범위 밖이다.

## RuntimeSession sample 조정 기록

Chrome의 전체 oracle은 414,720 scenes로 보존한다. 첫 전체 RuntimeSession matrix 실행은 3,840 scenes 처리 후 약 5분 30초에 수동 중단했고, 그 실행은 완료된 검증이 아니었다. 관측 처리율 기준 전체 RuntimeSession matrix는 약 10시간으로 추정되어 반복 개발 검증에 부적합했다. 이에 RuntimeSession 혼합-mask 비교를 3,984개 균형 sample로 제한하고, 전체 Chrome oracle과 기존 34,560개 uniform endpoint RuntimeSession 회귀를 별도로 유지한다. sample 생성기와 verifier는 원본 oracle hash, 선택 규칙, 120개 cap 순서, 18개 완전 대표 문맥, 102개 회전 문맥을 고정 검증한다.

이후 sample 3,984 scenes를 40개 track-list씩 세 청크로 나눠 실행했고 세 청크가 모두 통과했다. 각 scene의 used row·item/payload frame·eligible automatic minimum·Grid-end overflow와 source-order/alignment pair를 검증했다. 집계는 `[min-height:0, min-height:auto]` 순서이며 floor shortfall 예상/실제 `[1388, 0]`, Grid-end overflow 예상/실제 `[4, 0]`으로 같았다. 즉 auto item에는 shortfall이나 Grid-end overflow가 없고 zero item의 비영 집계는 Chrome baseline 관측과 일치한다. 공유 rounding 변경 뒤 기존 five-fit uniform endpoint matrix 34,560/34,560과 six-fit uniform row-span matrix 11,520/11,520 scenes도 통과했고 두 matrix에서 candidate payload-floor 위반은 0이었다. #1369 six-fit mixed-mask matrix는 chunk 1/12의 11,520 scenes를 재실행해 rows, item/payload frames, source-order와 alignment pair가 일치했다. 전체 138,240-scene matrix 중 나머지 126,720 scenes는 재실행하지 않았다. Android/iOS 기본 Root HTML smoke는 light/dark에서 layout-ready 및 draw-presented를 확인했으나 feature matrix가 아니다. 각 범위와 실행 로그는 [RuntimeSession 근거](../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-five-fit-mixed-auto-minimum-precomparison-2026-11-12/README.md)에 기록했다. 구현/runtime 검토 20개와 실제 PR diff 적대 검토 30개를 마친 뒤 PR [#1372](https://github.com/ohah/spinon/pull/1372)가 `2026-11-12T05:20:43Z` Rebase and merge로 병합됐다(merge SHA `15b7263c7045c7f55f02d74307605a6d85b35ee5`). GitHub checks/workflows는 0개라 CI green으로 기록하지 않는다. Android API 37.2 ARM64 AVD/SwiftShader와 iPhone 17 Pro/iOS 26.2 Simulator는 light/dark 기본 Root HTML route smoke이며 five-fit mixed fixture나 pixel parity 검증은 아니다. #1369 six-fit mixed matrix는 11,520/138,240 scenes만 재실행했고 나머지 126,720 scenes는 미실행이다. [병합 기록](../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-five-fit-mixed-auto-minimum-precomparison-2026-11-12/merge-PR1372.md). 따라서 이 bounded slice만 병합 완료이며 C11.4/C11은 미완료, 공식 `78/214`와 내부 numeric contract `0.1.0`은 유지한다.

## 2026-11-28 current-source residual-rounding 후속 검증

이전 12개 chunk 실행은 고정 Chrome 157 oracle의 414,720 scene index를 처리했으나, `SceneResult.rows`가 oracle에서 그대로 만들어져 동일한 oracle 값과 비교됐다. 따라서 RuntimeSession의 정확한 행별 used size 비교는 아니며 기존 로그의 해당 assertion은 무효다. chunk 07은 미사용 enum variant 제거 전 실행이고, 다른 11개도 현재 산술 수정 전 소스다. 이전 source manifest의 주요 Rust hash도 현재 checkout과 다르므로 당시 로그는 실행 당시의 보조 기록으로만 둔다.

RuntimeSession의 `row_normalization_trace.final_units`를 직접 읽어 Chrome rows를 LayoutUnit으로 바꾸어 비교하도록 보정했다. sibling scene 207425/207432/209153은 당시 source에서 통과했고, 별도 다섯 fit-content 반례에서는 cap/base를 각각 LayoutUnit으로 양자화한 뒤 growth-potential을 계산하도록 수정했다. pass01 review 20개는 11 PASS/9 PARTIAL/0 BLOCKER였으며, 전체 12-chunk pass01 run은 당시 고정 source에 대한 역사 결과다. 이후 line-name, checked-arithmetic 및 invalid-input guard 수정이 추가됐다. pass02 matrix 시도는 blocker 확인 뒤 0/12 chunk에서 중단됐다. pass04 current-source matrix는 공유 checkout HEAD `a4207f9`에서 12/12, 414,720 scenes, 0 failure, 4,310.22초로 실행됐고 source hash closure는 68/68이었다. pass04 focused layout 80/80, selector 1/1, adjacent profiles 6/6, feature-scoped 두 crate Clippy와 fmt/diff-check도 그 checkout 결과다. 기본 spinon-layout suite는 569/1이며 실패는 변경하지 않은 C15 `host_document_collects_direct_text_and_inherited_spans_in_source_order`였다. pass04 구현 검토는 [20/20 최종 판정](../spec/internal/evidence/c11-4-five-fit-runtime-row-assertion-pass04-2026-11-28/implementation-review-final-20-pass04.md)에 기록됐다. 2026-11-29 pass06에서 PR #1391 코드 후보 534d4f0a7ef4e7ca4c352a8997e1deb77addcdeb의 전체 RuntimeSession matrix를 다시 실행했다. 아래 최종 후보 기록을 따른다.

이전 `spinon-layout` suite 557/558 결과는 최신 수정 전 기록이며 현재 결과로 승계하지 않는다. Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator의 opt-in C11.4 spanning adjacent-scene smoke는 `layout=ready`, expected frames, strict environment 및 presentation identity match를 기록했다. 이 앱 fixture는 five-fit mixed profile을 직접 실행하지 않으며 pixel readback도 하지 않았다. [simulator 근거](../spec/internal/evidence/c11-4-five-fit-runtime-row-assertion-pass04-2026-11-28/simulator-smoke-pass01.md). 이 pass04 기록 시점에서 이 후속 구현은 미병합 후보였으며 C11.4/C11 미완료, 공식 `78/214`, 내부 numeric contract `0.1.0`은 유지한다. pass04 current-source 구현 독립 검토는 [20/20 최종 판정](../spec/internal/evidence/c11-4-five-fit-runtime-row-assertion-pass04-2026-11-28/implementation-review-final-20-pass04.md)으로 기록됐다.


## 2026-11-29 pass05 후보 행렬과 최종 소스 후속 검사

PR #1391 후보 commit `3f23118747b9d6779a03f2d18924535132ff90f3`에서 RuntimeSession/Chrome 12-chunk 전체 행렬을 실행했다. 414,720 scenes, chunk 12/12, 실패 0, 무시 0, 4,446.11초, 종료 코드 0이다. 이 commit의 소스 매니페스트는 tracked blob 50,198개 중 50,197개가 일치했고 누락은 없었다. 유일한 차이는 Windows `gradlew.bat`의 CRLF/LF였으며 Cargo가 읽지 않았다. 전체 명령·출력과 probe는 [pass05 근거](../spec/internal/evidence/c11-4-five-fit-runtime-row-assertion-pass05-2026-11-29/README.md)에 있다. two-fit cap probe는 10.0001–10.015px의 8개 입력에서 모두 Ready였으며 지원 반례를 재현하지 못했다.

행렬 이후 격리 후보에서 테스트·제품 빌드 경고 정리와 last-row selector 조건식의 동치식 변경을 적용했다. 전체 행렬 결과는 `3f231`에 귀속하며 이후 PR head 전체를 실행한 것처럼 표시하지 않는다. 최종 후보 소스에서 기본 `spinon-layout --lib` check와 rustfmt가 경고 없이 통과했고, 집중 LayoutUnit 4/4, feature `line_name_groups` 3/3, feature last-row RuntimeSession selector 1/1, feature library Clippy도 통과했다. 기본 및 feature `spinon-layout --lib`는 각각 571/1, 624/1이었고 C15 text-order 테스트 하나가 실패했다. 같은 테스트의 assertion 실패를 격리한 `origin/main` (`31f30bbf`) 소스에서도 재현해 PR #1391이 만든 회귀가 아님을 확인했다. 첫 feature all-target Clippy는 PR 변경 `line_names.rs` 두 진단과 기존 UA 두 진단을 포함해 실패했다. `line_names` test initializer와 변경한 `full_matrix.rs` 산술 경고를 수정한 뒤 다시 실행한 결과 남은 것은 변경하지 않은 UA 테스트 두 곳의 `too_many_arguments`뿐이다. 실행 명령·로그·종료 코드와 baseline 원본은 pass05 근거에 연결했다. GitHub CI check는 보고되지 않았다.

C11.4/C11은 미완료이며 공식 집계 `78/214`, 내부 숫자 계약 `0.1.0`을 유지한다. 2026-11-29 pass05 검증 기록 시점에는 최종 PR diff 적대 검증을 마치지 않아 병합 전 상태였다.


## 2026-11-29 pass06 최종 PR 코드 검증

PR #1391의 코드 후보 534d4f0a7ef4e7ca4c352a8997e1deb77addcdeb (tree 959927d099a36bacb8ad964fdc5bafa8a02cacf2)에서 RuntimeSession/Chrome 전체 matrix를 다시 실행했다. 414,720 scenes, 12/12 chunks 통과, 실패 0, 무시 0, 종료 코드 0, 3,962.81초(66분 02.81초)다. pass05의 3f231 역사 실행과 구분하며, 최종 PR 코드에 전체 분모를 실행했다. [matrix 결과·source validation](../spec/internal/evidence/c11-4-five-fit-runtime-row-assertion-pass05-2026-11-29/matrix-result-pass06.json) · [실행 로그](../spec/internal/evidence/c11-4-five-fit-runtime-row-assertion-pass05-2026-11-29/full-matrix-pass06.log).

최종 후보 tracked 항목 50,244개는 모두 스냅샷에 있고 50,243개 blob이 일치했다. 유일한 차이는 Cargo가 사용하지 않는 Android Windows Gradle launcher의 CRLF/LF 줄바꿈이다. supported explicit-row control 입력의 실패 원자성과 같은 RuntimeSession 회복 focused test도 1/1 통과했다. [candidate source tree check](../spec/internal/evidence/c11-4-five-fit-runtime-row-assertion-pass05-2026-11-29/candidate-source-tree-validation-pass06.json) · [rejection/recovery](../spec/internal/evidence/c11-4-five-fit-runtime-row-assertion-pass05-2026-11-29/rejection-recovery-result-pass06.json).

final-code implementation/runtime 검토 20개 관점은 18 PASS / 2 PARTIAL / 0 BLOCKER이고, PR diff 검토 30개 관점에서 새 지원 입력 반례나 BLOCKER는 없었다. PARTIAL 범위와 판정은 [구현/runtime 검토](../spec/internal/evidence/c11-4-five-fit-runtime-row-assertion-pass05-2026-11-29/implementation-runtime-review-final-20-pass06.md) 및 [PR diff 검토](../spec/internal/evidence/c11-4-five-fit-runtime-row-assertion-pass05-2026-11-29/pr-diff-review-final-30-pass06.md)에 기록했다. PR diff 검토에서 지적된 pass05 상태 누락은 아래 공식 상태와 public roadmap에 반영했다.

최종 default/feature spinon-layout suite는 동일한 C15 text-order 테스트 하나만 실패했고, 그 assertion은 정확한 origin/main baseline에서도 재현됐다. all-target Clippy는 diff 밖 UA 테스트 두 곳의 too_many_arguments 진단만 남아 종료 코드 101이다. GitHub CI check는 보고되지 않았다. Android/iOS 그림은 인접 scene smoke이며 five-fit scene 또는 surface pixel parity가 아니다.

이 bounded PR은 C11.4/C11의 완료 판정이 아니다. 체크박스와 내부 contract 0.1.0을 바꾸지 않으며 공식 집계는 78/214로 유지한다. PR #1391은 2026-11-29 Rebase and merge로 병합됐다(merge SHA `4a989ad13e0fd9ee7a714d5c2f36798e44f8b897`). 이 병합 상태와 최종 후보 검증 결과를 이 계획 및 공개 로드맵에 반영했다. 다음 계획 후보는 별도 two-fit mixed-minimum RuntimeSession slice이며, 제품 RuntimeSession 검증은 아직 실행하지 않았다.
