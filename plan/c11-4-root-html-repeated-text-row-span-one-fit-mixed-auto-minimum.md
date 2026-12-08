# C11.4 · one-fit repeated-text row-span item별 mixed min-height:0|auto

**상태:** bounded 구현 PR #1381 Rebase and merge · 2026-11-14T00:42:53Z · merge SHA `416bd54519269851f07192bfc15a8c539154d866` · RuntimeSession 120,960/120,960 scene · C11.4/C11 미완료 · 공식 완료 78/214 유지

**선행 uniform 구현:** [positions 1–3](./c11-4-root-html-repeated-text-row-span-one-fit-auto-minimum.md) · PR #1326 · [positions 4–6](./c11-4-root-html-repeated-text-row-span-positions-4-6-auto-minimum.md) · PR #1331

**인접 mixed 구현:** [three-fit](./c11-4-root-html-repeated-text-row-span-three-fit-mixed-auto-minimum.md) · PR #1378 · [four-fit](./c11-4-root-html-repeated-text-row-span-four-fit-mixed-auto-minimum.md) · PR #1375 · [five-fit](./c11-4-root-html-repeated-text-row-span-five-fit-mixed-auto-minimum.md) · PR #1372 · [six-fit](./c11-4-root-html-repeated-text-row-span-mixed-auto-minimum.md) · PR #1369

**사전 비교:** [Chrome 157 120,960-scene matrix](../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-precomparison-2026-11-14/README.md) · 고정 fixture `tests/fixtures/css/c11/root-html-grid-repeated-text-row-span-one-fit-mixed-auto-minimum-precomparison.html`

**계획 검토:** [PR #1407 반영 후 계획 상태 재검토 20개 · pass02](./c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-plan-review-pass02-20.md) · [원래 계획 검토 20개](./c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-plan-review-20.md) · [PR #1381 계획 변경분 검토 30개](../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-precomparison-2026-11-14/plan-pr-diff-review-30.md) · [이번 상태 갱신 PR diff 검토 30개](../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-precomparison-2026-11-14/plan-state-sync-pr-diff-review-30.md)

**기존 입력 호환성 후속:** [all-zero span/control-auto 복구 계획](./c11-4-root-html-one-fit-row-span-legacy-zero-control-auto.md) · [계획 검토 20개 · pass03](./c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-plan-review-pass03-20.md) · [PR #1407 실행 근거](../spec/internal/evidence/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-runtime-2026-12-08/README.md)

## PR #1407 이후 mixed matrix 재검증

PR #1381은 one-fit mixed-minimum 120,960 scene을 통과했다. 뒤이어 PR #1407이 같은 RuntimeSession/Layout admission 경계에 기존 all-zero/control-auto 입력만 복구했다. PR #1407 근거는 legacy 1,920 scene, 인접 automatic-minimum 2,880 scene, six-row position 4–6 4,320 scene과 rejection/recovery를 기록하지만, one-fit mixed 120,960 scene 전체를 새 source에서 실행하지 않았다. 따라서 PR #1381의 과거 결과만으로 PR #1407 이후 mixed 경로가 보존됐다고 결론내리지 않는다.

이 후속은 기존 기능을 다시 구현하지 않는 회귀 재검증이다. 제품 코드 수정은 결과가 현재 계약과 다를 때에만 별도 범위로 제안한다.

1. 검증 source는 PR #1407 구현 commit `cc1ad7123`을 포함한 현재 `main`에서 고정한다. 실행 직전 HEAD, tracked/untracked 상태, Cargo feature, lockfile, Rust toolchain 및 test fixture hash를 기록한다. 사용자의 dirty main을 직접 시험하지 않도록 고정 HEAD의 tracked source snapshot에서 별도 `CARGO_TARGET_DIR`로 실행한다. Git metadata가 필요한 build step 때문에 snapshot 실행이 불가능하면 그 blocker를 기록하고 결과를 main 검증으로 표시하지 않는다.
2. `cargo test --locked -p spinon-runtime parsed_root_html_one_fit_row_span_itemwise_mixed_minimum_matches_all_120960_chrome_scenes -- --nocapture --test-threads=1`로 기본 test target을 실행해 120,960/120,960 scene 및 900/900 track-list batch를 확인한다. 실행 근거에는 함께 재실행한 legacy·adjacent·rejection/recovery test의 정확한 Rust test 이름과 각각의 분모도 적는다. 기대 분모, 실제 통과·실패·미실행 수를 각각 기록하며 chunk 일부나 이전 PR 로그로 전체 실행을 대체하지 않는다.
3. 같은 pinned Chrome 157 observation과 비교해 item별 computed minimum·eligibility, track order/contribution trace, row/span/item/payload frame, source order, alignment, visible overflow와 text-line 관계를 보존한다. 기존 허용 오차를 변경해 mismatch를 통과시키지 않는다.
4. 같은 최신 source에서 legacy 1,920/1,920, adjacent automatic-minimum 2,880/2,880, six-row position 4–6 4,320/4,320 및 rejection/same-session recovery의 PR #1407 결과를 다시 확인한다. 새 legacy endpoint와 one-fit mixed 경로를 같은 fixture family로 병합해 분모가 중복되거나 빠지지 않았는지 기록한다.
5. test target이 untracked·modified fixture/module, 환경변수, 또는 공유 build cache를 입력으로 끌어오는지 실행 전 확인한다. 소스 snapshot 및 별도 target directory로 이를 배제한다. 다른 source input이 compile에 들어가거나 manifest hash가 달라지면 결과를 현재 `main` 기준으로 표시하지 않는다. 이 matrix의 직전 실행은 약 2,633초가 걸렸으므로 더 짧은 외부 timeout에 의한 중단은 통과가 아니며, 원인 미상 실패 artifact는 base failure와 섞지 않고 보존한다.
6. 이 작업은 RuntimeSession 회귀 판정이다. Android/iOS 앱 실행, GPU surface pixels, hardware GPU, 실기기, WPT, Release, 전체 CSS Grid 적합성을 증명하지 않는다. 플랫폼 app smoke를 추가하면 source revision과 evidence scope를 별도 기록한다.
7. 결과에 따라 이 계획, `spec/STATUS.md`, 내부 계약 0059와 public roadmap의 범위·분모·남은 한계를 함께 갱신하고, 사용자가 정한 Tailnet preview에 선택 경로만 백업·hash 검증 후 반영한다. C11.4/C11 상태, 공식 `78/214`, 내부 contract `0.1.0`은 유지한다.

## 현재 경계와 선택 이유

기존 one-fit row-span 경로는 span text item 전체가 min-height:0인 baseline 또는 전체가 min-height:auto인 candidate를 지원한다. 일부 text item만 auto인 mask는 거부된다. 그런데 CSS Grid automatic minimum은 grid item마다 독립적으로 판정한다. 기존 one-fit track list와 row-span topology 안에서 각 span text item의 computed min-height를 0px|auto로 조합하는 제한 slice를 검증한다.

이번 범위는 기존 six-member grid-auto-rows profile의 one fit-content()와 기존 cap·tail 순열만 사용한다. positions 1–3의 three-row 및 positions 4–6의 six-row topology를 포함해, 기존 one-fit row-span의 여섯 fit 위치를 모두 보존한다. 신규 mixed-mask 경로의 첫 explicit-row empty control은 min-height:0px다. 다만 PR #1299의 position 2·3, 모든 span item `min-height:0`, empty control computed `min-height:auto` 조합은 기존 경로로 유지한다([복구 계획](./c11-4-root-html-one-fit-row-span-legacy-zero-control-auto.md)). Two-fit 이상, zero-fit, 새로운 Grid topology, auto-placement, flex/grid item 교차 profile, 새 text grammar 및 arbitrary author CSS는 추가하지 않는다.

## 기준과 비교 결과

기준은 [CSS Grid Layout Module Level 1 · 2025 CRD §6.6](https://www.w3.org/TR/2025/CRD-css-grid-1-20250326/#min-size-auto), [§7.2](https://www.w3.org/TR/2025/CRD-css-grid-1-20250326/#track-sizing), [§11.5](https://www.w3.org/TR/2025/CRD-css-grid-1-20250326/#algo-spanning-items)다. Item의 scrollable overflow, span track의 automatic minimum, flexible-track 예외와 fit-content minimum floor를 각각 적용한다. min-height:auto item이 모두 eligible일 것이라고 가정하지 않는다.

독립 검증 결과 `spec/internal/evidence/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-precomparison-2026-11-14/verification.json`:

- 120,960 Chrome scene, 900 unique six-member track list, 기존 one-fit positions 1–6, 30 tail order, topology별 4–32개 minimum mask를 확인했다.
- 기존 uniform min-height:0|auto oracle 14,400 endpoint와 대조해 row, item/payload frame 및 text line rectangle 차이가 모두 0 CSS px였다.
- Eligible item 169,344회 중 payload content-floor 위반은 0건이다. Zero baseline에서 geometry가 바뀐 mixed scene은 90,096개다.
- Source-order 60,480쌍과 alignment 60,480쌍을 비교했다. Source-order geometry 차이와 non-auto row stretch 차이는 각각 0 CSS px; auto-row 최대 stretch는 180px다.
- 이 입력 범위에서 Grid content edge 바깥으로 넘친 payload는 0 scene이었다. Pixel fixture는 overflow를 강제로 만들지 않는다.
- 독립 원본과 재현 명령은 [evidence README](../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-precomparison-2026-11-14/README.md)에 있다. 이 결과는 Chrome CSS 동작이며 Spinon 구현 근거가 아니다.

## 고정 지원 profile

- Root HTML RootHtmlFitContentAutoRowsV1, 단일 Grid owner, definite 40×220px Grid, 40px explicit column과 10px explicit row를 유지한다. LTR, sparse row flow, row-gap:0, column-gap:0, visible overflow와 align-content:start|stretch를 사용한다.
- 기존 six-member list fit-content(cap), min-content×2, max-content×2, auto를 유지한다. 기존 one-fit position별 finite non-negative px/direct-percentage cap profile과 30개의 중복 제거 tail 순열만 허용한다. Cap 사전 표본은 지원값 allowlist가 아니다.
- Positions 1–3은 기존 one-fit three-row의 두 span-2와 span-2/span-3 source-order topology를 쓴다. Positions 4–6은 기존 six-row의 다섯 span-2 item 및 span-2/span-3 topology를 쓴다. 각 topology의 forward/reverse order를 유지한다.
- 신규 mixed-mask profile의 첫 explicit-row control은 empty direct child이며 min-height:0px여야 한다. 기존 PR #1299의 all-zero span 입력은 empty control이 computed `auto`여도 이전 계약대로 유지한다. 다른 direct text item은 기존 fixed 10px monospace text payload 하나만 가질 수 있고, 새 mask path에서는 min-height `0px|auto`만 허용한다.
- Minimum mask는 semantic item ID에 고정한다. Authored DOM 순서 변경이 mask 소유권을 바꾸지 않는다. Runtime admission은 정확히 one-fit row-span track-list predicate와 위 topology에서만 활성화한다.
- Scrollable overflow, flexible track span, unsupported Grid owner/revision, line placement·span·child·style·cap 변형은 계속 fail-closed한다. Public API/FFI는 추가하지 않고 internal contract 0.1.0을 유지한다.

## 구현·검증 계획

1. Style projection과 Layout에 one-fit mixed-mask 전용 predicate를 연결한다. 새 mask path에서는 explicit control의 0px를 강제하고 각 span item의 0px|auto만 보존한다. 기존 #1299 all-zero span/control-auto 입력은 별도 legacy path로 둔다. 두-fit, 세-fit 이상 profile predicate를 넓히지 않는다.
2. 기본 Root HTML RuntimeSession에서 이 계획의 120,960 Chrome scene을 모두 실행한다. 같은 fixture/revision에서 computed track order, per-item computed minimum, eligibility, track trace, row/span/payload frame, visible overflow, source order와 alignment를 대조한다. Browser observations와 mask IDs는 immutable fixture hash로 결합한다.
3. Positive controls는 기존 uniform one-fit positions 1–3 및 4–6 full matrices다. Negative/recovery controls는 span item이 `auto` 또는 mixed mask일 때의 control auto, span item의 min-height:min-content·nonzero length, unsupported cap·calc(), zero/two-fit, list/tail·span·flow·alignment·payload 변형, extra Grid owner, missing/stale/reordered/duplicate trace를 포함한다. 기존 all-zero span/control-auto 예외는 [별도 후속 계획](./c11-4-root-html-one-fit-row-span-legacy-zero-control-auto.md)의 1,920-scene 회귀로 확인한다. Reject 전후 published revision/frame 무변경과 same-session recovery를 확인한다.
4. 기존 one-fit row-span uniform 5,760 및 8,640 scenes, two-fit row-span 3,840 scenes, one-/two-fit auto-placement, repeated-text 810 corpus, Grid track-sizing/projection 회귀를 보존한다. Focused Rust tests, 변경 crate scoped Clippy -D warnings, cargo fmt --all -- --check를 실행하고 base에서 확인되는 실패는 candidate 실패와 분리 기록한다.
5. Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 동일 source revision의 Root HTML route를 실행한다. Chrome 사전 비교의 mixed item mask를 고정한 화면, layout-ready, draw/present와 앱 입력 hash를 기록한다. 화면은 visual smoke이며 fixture matrix 전체, PixelCopy/Metal drawable readback, compositor parity, 실기기 또는 hardware GPU를 뜻하지 않는다.
6. 한정 구현 뒤 별도 실패 관점 20개 implementation/runtime review와 실제 변경 PR diff의 서로 다른 실패 관점 30개를 기록한다. PR 본문에는 범위·측정 분모·남은 검증 경계와 raw Android/iOS screenshot을 commit-pinned 링크로 넣고 Agent Browser에서 실제 로드를 확인한다.
7. 구현 PR이 병합된 뒤 spec/STATUS.md, 이 계획, 내부 계약 0059와 공개 roadmap을 같은 상태로 갱신한다. 공식 78/214, C11.4/C11 unchecked, internal contract 0.1.0을 유지한다. 사용자가 정한 Tailscale preview만 선택 경로 백업·hash 검증과 Agent Browser desktop/mobile 확인으로 갱신한다.

## 2026-11-14 구현 실행 결과 · PR #1381 병합

- 기본 Root HTML RuntimeSession matrix: 120,960/120,960 scenes, unique track-list batch 900/900, eligible automatic-minimum item occurrence 169,344; 실행 2,633.00초.
- 별도 회귀: one-fit uniform positions 1–3 2,880 pairs, positions 4–6 4,320 pairs, two-fit row-span 3,840 scenes, one-fit auto-placement 1,440 scenes, two-fit auto-placement 및 repeated-text 810 corpus 통과. 관련 rejection/recovery와 invalid-trace controls도 통과했다.
- 수정 발견: empty trace owner index의 panic을 fail-closed 오류로 바꾸고 layout regression 56/56을 재실행했다. five-fit position helper 테스트의 오래된 기대값도 고쳤고 projection 관련 5/5 통과했다. 전체 matrix의 한 장면이 5초 제한에서 Pending으로 반환되어 wait를 30초로 늘린 뒤 전체 matrix를 다시 통과했다.
- Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 같은 입력 SHA-256 `a944c85929ac16065cd950d4edc58788f8eb98ab2759644aa6ceb23874b57676`를 사용한 app light/dark 화면 smoke를 완료했다. 모두 `layout=ready`, 12 boxes, `draw status=0 presented`를 기록했다. Android는 Vulkan llvmpipe 소프트웨어 renderer다. 화면은 pixel parity 검증이 아니다. [플랫폼 화면·정리 근거](../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-runtime-2026-11-14/platform-visual-smoke.md).
- 구현/runtime 20개와 실제 PR #1381 diff 30개 실패 관점 검토를 작성했다. PR source head `886e1b586c405f061f9cc10946a2818e244086b8`는 `2026-11-14T00:42:53Z` Rebase and merge됐고 main에 반영된 SHA는 `416bd54519269851f07192bfc15a8c539154d866`다. GitHub workflow/status check는 0개, main 필수 status check도 없어 CI green으로 기록하지 않는다. iOS light PR 이미지 `src`의 SHA 오타를 수정해 네 장을 Agent Browser에서 재확인했다. [병합 근거](../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-runtime-2026-11-14/merge-PR1381.md)와 최종 Tailnet roadmap 동기화가 남아 있다. 공식 `78/214`, C11.4/C11 미완료 및 내부 계약 `0.1.0`은 유지한다.

## 완료 판정

Chrome precomparison alone은 지원 완료가 아니다. PR #1381의 bounded slice는 해당 시점의 전체 mixed-mask RuntimeSession matrix, atomic rejection/recovery, endpoint·기존 profile 회귀, focused lint/format, Android/iOS simulator smoke, implementation/runtime review 20개, 실제 PR diff review 30개로 기록되어 있다. 다만 뒤이은 PR #1407 admission 변경 이후에도 mixed slice가 보존됐다고 확인하려면 위 120,960-scene current-source 재검증이 추가로 필요하다. 재검증은 제품 기능을 새로 구현하거나 앞선 플랫폼 증거를 최신으로 승격하지 않는다. 이 범위는 일반 CSS Grid, WPT 전체 적합성 또는 C11.4/C11 완료로 승격하지 않는다.
