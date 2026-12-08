# C11.4 · one-fit repeated-text row-span item별 mixed min-height:0|auto

**상태:** bounded 구현 PR #1381 Rebase and merge · 2026-11-14T00:42:53Z · merge SHA `416bd54519269851f07192bfc15a8c539154d866` · RuntimeSession 120,960/120,960 scene · C11.4/C11 미완료 · 공식 완료 78/214 유지

**선행 uniform 구현:** [positions 1–3](./c11-4-root-html-repeated-text-row-span-one-fit-auto-minimum.md) · PR #1326 · [positions 4–6](./c11-4-root-html-repeated-text-row-span-positions-4-6-auto-minimum.md) · PR #1331

**인접 mixed 구현:** [three-fit](./c11-4-root-html-repeated-text-row-span-three-fit-mixed-auto-minimum.md) · PR #1378 · [four-fit](./c11-4-root-html-repeated-text-row-span-four-fit-mixed-auto-minimum.md) · PR #1375 · [five-fit](./c11-4-root-html-repeated-text-row-span-five-fit-mixed-auto-minimum.md) · PR #1372 · [six-fit](./c11-4-root-html-repeated-text-row-span-mixed-auto-minimum.md) · PR #1369

**사전 비교:** [Chrome 157 120,960-scene matrix](../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-precomparison-2026-11-14/README.md) · 고정 fixture `tests/fixtures/css/c11/root-html-grid-repeated-text-row-span-one-fit-mixed-auto-minimum-precomparison.html`

**계획 검토:** [PR #1407 반영 후 계획 재검토 20개 · pass05](./c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-plan-review-pass05-20.md) · [현재 소스 재검증 계획 검토](./c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-current-source-review-20.md) · [compile fixture 검사 추가 검토 20개 · pass04](./c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-plan-review-pass04-20.md) · [feature gate 보완 검토 20개 · pass03](./c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-plan-review-pass03-20.md) · [이전 상태 검토 20개 · pass02](./c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-plan-review-pass02-20.md) · [원래 계획 검토 20개](./c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-plan-review-20.md) · [PR #1381 계획 변경분 검토 30개](../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-precomparison-2026-11-14/plan-pr-diff-review-30.md) · [계획 상태 변경 PR diff 검토 30개](../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-precomparison-2026-11-14/plan-state-sync-pr-diff-review-30.md)

**기존 입력 호환성 후속:** [all-zero span/control-auto 복구 계획](./c11-4-root-html-one-fit-row-span-legacy-zero-control-auto.md) · [계획 검토 20개 · pass03](./c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-plan-review-pass03-20.md) · [PR #1407 실행 근거](../spec/internal/evidence/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-runtime-2026-12-08/README.md)

## PR #1407 이후 mixed matrix 재검증

PR #1381은 one-fit mixed-minimum 120,960 scene을 통과했다. 뒤이어 PR #1407이 같은 RuntimeSession/Layout admission 경계에 기존 all-zero/control-auto 입력만 복구했다. PR #1407 근거는 legacy 1,920 scene, 인접 automatic-minimum 2,880 scene, six-row position 4–6 4,320 scene과 rejection/recovery를 기록하지만, one-fit mixed 120,960 scene 전체를 새 source에서 실행하지 않았다. 따라서 PR #1381의 과거 결과만으로 PR #1407 이후 mixed 경로가 보존됐다고 결론내리지 않는다.

이 후속은 기존 기능을 다시 구현하지 않는 회귀 재검증이다. 제품 코드 수정은 결과가 현재 계약과 다를 때에만 별도 범위로 제안한다.

1. 검증 source는 PR #1407 구현 commit `cc1ad7123`을 포함한 현재 `main`에서 고정한다. 실행 직전 HEAD, index tree, tracked/untracked 상태, Cargo feature, lockfile, Rust toolchain 및 test fixture hash를 기록한다. index tree가 HEAD tree와 같은지 확인한 뒤 `git checkout-index --all --prefix=<snapshot>/`로 사용자의 dirty main에서 분리한 tracked source snapshot을 만든다. 별도 `CARGO_TARGET_DIR`로 실행한다. snapshot에 있어야 할 추적 fixture가 빠지거나 Git metadata가 필요한 build step 때문에 실행이 불가능하면 blocker를 기록하고 결과를 main 검증으로 표시하지 않는다.
2. 이 test module은 `c11-4-grid-track-sizing-fixture-test` feature에 의해 gate된다. feature가 빠지면 Cargo가 성공 코드로 `0 tests`를 반환할 수 있으므로 `--lib`와 feature를 반드시 지정한다. 먼저 아래 목록 명령에서 정확한 test가 한 번만 검색되는지 확인한다.

   ```sh
   cargo test --locked -p spinon-runtime --lib --features c11-4-grid-track-sizing-fixture-test parsed_root_html_one_fit_row_span_itemwise_mixed_minimum_matches_all_120960_chrome_scenes -- --list
   ```

   그 뒤 다음 명령으로 전체 matrix를 실행한다.

   ```sh
   cargo test --locked -p spinon-runtime --lib --features c11-4-grid-track-sizing-fixture-test parsed_root_html_one_fit_row_span_itemwise_mixed_minimum_matches_all_120960_chrome_scenes -- --nocapture --test-threads=1
   ```

   정확한 test 이름의 `running 1 test`, 최종 `1 passed`, 120,960/120,960 scene 및 900/900 track-list batch를 확인한다. 필터가 0개를 선택하거나 `0 tests`를 실행한 Cargo exit 0은 무효 실행으로 기록하며 통과로 세지 않는다. 기대 분모와 실제 통과·실패·미실행 수를 각각 기록하고, chunk 일부나 이전 PR 로그로 전체 실행을 대체하지 않는다. 함께 재실행하는 legacy·adjacent·rejection/recovery test의 정확한 이름과 분모는 다음 항목에 둔다.
3. 같은 pinned Chrome 157 observation과 비교해 item별 computed minimum·eligibility, track order/contribution trace, row/span/item/payload frame, source order, alignment, visible overflow와 text-line 관계를 보존한다. 기존 허용 오차를 변경해 mismatch를 통과시키지 않는다.
4. 위와 같은 `--lib --features c11-4-grid-track-sizing-fixture-test` 조건에서 아래 test를 각각 정확히 한 건만 먼저 목록화한 뒤 실행한다.
   - Legacy 1,920: `parsed_root_html_later_fit_content_positions_match_all_1920_chrome_scenes`
   - Adjacent automatic-minimum 2,880: `parsed_root_html_one_fit_row_span_auto_minimum_matches_all_2880_chrome_pairs`
   - Six-row positions 4–6 4,320: `parsed_root_html_later_fit_content_positions_four_through_six_match_all_4320_chrome_scenes`
   - Control-auto + mixed span rejection: `parsed_root_html_one_fit_row_span_rejects_control_auto_with_mixed_span_minimums`
   - Six-row all-zero/control-auto rejection: `parsed_root_html_six_row_control_auto_all_zero_span_minimums_remain_rejected`
   - Legacy same-session recovery: `parsed_root_html_later_fit_content_rejection_recovers_in_the_same_session`
   - Mixed same-session recovery: `parsed_root_html_one_fit_row_span_auto_minimum_rejects_atomically_and_recovers_same_session`
   - Unsupported minimum and position 4 rejection: `parsed_root_html_one_fit_row_span_auto_minimum_rejects_unsupported_minimum_and_position_four`
   - Mixed positive control: `parsed_root_html_one_fit_row_span_accepts_itemwise_mixed_minimum`

   각 실행은 정확히 한 test가 선택·실행됐는지 확인하고, matrix 분모와 개별 rejection/recovery 결과를 나눠 기록한다. 새 legacy endpoint와 one-fit mixed 경로의 분모가 중복되거나 빠지지 않았는지 확인한다.
5. test target이 untracked·modified fixture/module, 환경변수 또는 공유 build cache를 입력으로 끌어오는지 실행 전에 확인한다. 활성 feature 아래 test target의 `include_str!`·`include_bytes!` 의존을 따라 모든 입력이 snapshot에 있고 HEAD blob과 byte-identical인지 확인한다. 별도 two-fit mixed module도 컴파일되므로 해당 compile-time fixture도 확인한다.

   입력이 main에서 추적되지 않았거나 snapshot에 없으면 무시하거나 untracked 파일을 복사하지 않는다. blocker로 분류하고 입력 복구 PR을 병합한 뒤 source snapshot과 검증을 다시 만든다. 별도 snapshot과 `CARGO_TARGET_DIR`로 사용자 WIP와 공유 cache를 배제한다. 다른 source input이 compile에 들어가거나 manifest hash가 달라지면 현재 `main` 검증으로 표시하지 않는다. 이전 matrix 실행은 약 2,633초가 걸렸으므로 더 짧은 외부 timeout으로 중단된 실행은 통과가 아니다. 원인 미상 실패 artifact는 base failure와 섞지 않고 보존한다.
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

Chrome precomparison alone은 지원 완료가 아니다. PR #1381의 bounded slice는 해당 시점의 전체 mixed-mask RuntimeSession matrix, atomic rejection/recovery, endpoint·기존 profile 회귀, focused lint/format, Android/iOS simulator smoke, implementation/runtime review 20개, 실제 PR diff review 30개로 기록되어 있다. PR #1407 admission 변경과 PR #1410 fixture 복구가 포함된 현재 `main`에서 120,960-scene matrix와 계획에 명시된 회귀·거부·복구 선택자를 재실행했다. 이로써 현재 소스 재검증 단계는 통과했지만 제품 기능을 새로 구현한 것은 아니며, 과거 플랫폼 증거를 최신으로 승격하지 않는다. 이 범위는 일반 CSS Grid, WPT 전체 적합성 또는 C11.4/C11 완료로 승격하지 않는다.

## 2026-12-09 PR #1410 이후 현재 소스 재검증

검증 source는 `b2315773b5bf8ecd288fda0ec48a740c76ebc64a` (`origin/main`과 동일), tree `fe7ba7859936b5df2ba289cf51f256a4978f840b`로 고정했다. index tree도 HEAD와 같았으며 tracked source snapshot과 별도 Cargo target을 사용해 사용자 WIP를 제외했다. Rust/Cargo 1.100.0의 기본 `test` 프로필(`unoptimized + debuginfo`)에서 수행했다.

one-fit mixed RuntimeSession matrix는 120,960/120,960 scene, 900/900 track-list batch, eligible automatic-minimum item occurrence 169,344건으로 통과했다(12,170.32초). 기존 one-fit legacy 1,920 scene, automatic-minimum 2,880 baseline/candidate pairs, positions 4–6 4,320 scene과 계획의 control-auto/mixed negative·same-session recovery·unsupported minimum/position·positive control 선택자 6개를 각각 정확히 하나만 선택하도록 사전 검사한 뒤 모두 통과시켰다. 상세 명령, 시간, 출력과 hash는 [현재 소스 실행 근거](../spec/internal/evidence/c11-4-one-fit-mixed-post-pr1410-current-source-runtime-2026-12-09/README.md)에 있다.

전체 matrix 로그에는 동일한 `C11.4 residual allocation unavailable` 진단이 192회 남았다. 이 검증은 해당 진단 경로의 최종 영향이나 앱 경로를 다루지 않으므로 별도 후속 분석 대상으로 둔다. Android/iOS 앱 실행, GPU pixel readback, WPT, 실기기 및 전체 CSS Grid 적합성은 실행하지 않았다. C11.4/C11 미완료, 공식 완료 `78/214`, internal contract `0.1.0`을 유지한다.
