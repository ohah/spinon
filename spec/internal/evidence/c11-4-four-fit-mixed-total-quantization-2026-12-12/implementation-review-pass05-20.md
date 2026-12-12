# C11.4 four-fit mixed-minimum 잔여 행 구현 검토 20관점

- 대상 계획: `plan/c11-4-four-fit-auto-row-residual-tie-break.md`
- 계획 SHA-256: `5bc4d9d6f271fbd11139285270e981435b0e6d6f575ef05900ea4225523a54b3`
- 검토 대상 코드 SHA-256:
  - `rounding.rs`: `1bd5a62a1d917897e73e575373e5fa19e5e9746964528e67083ea6dad1126282`
  - `layout_unit_total.rs`: `cffa75bfc621a171b377dd27cf36b2f4d8d0d961811ad7eb2734d9fa61faa251`
  - `remediation_tests.rs`: `3370481a6eaa5c0be3fef2a14afdc4cf452bf5e8c230524b629b0068849df1d9`
  - `full_matrix.rs`: `127a5fb150e68cbda4a4b255d0d8351d05fa2d74ed8991846c65f5b616154238`
  - `four_fit_mixed_auto_minimum.rs`: `1a64be2a05b6d138d688835b504b85a7bc8a079a8e6c2370da4c5e15f14d5b6e`
  - `cft_candidate_pairs.rs`: `c836032f0fabd4b69639dc9531113e5fca0757d81675c177f26440d9fe7cad55`
  - `trace.rs`: `b7ed833ac45a292d90289d8b5d289db9f99e8572ad88840b3260081af57015af`
- 검토 방식: 계획 리뷰 20개를 재사용하지 않고 실제 코드의 분기, residual 선택, 오류 경계와 실행 관측을 별도 관점으로 대조했다.
- 검토 판정: 별도 20개 코드·런타임 관점에서 blocker를 찾지 못했다. pass05 행렬의 10개 명령이 모두 통과했으며, 이는 이 제한 profile 검증 결과다. 전체 Grid/CSS 지원 판정으로 확대하지 않는다.

| # | 공격 관점 | 확인과 판정 |
|---:|---|---|
| 1 | 우연히 비슷한 Grid까지 새 정책이 발동하는가 | 새 branch는 7개 행, fit-content track 4개, spanning item, mixed minimum predicate를 모두 요구한다. 제한 조건 통과. |
| 2 | explicit row를 implicit auto row로 잘못 분류하는가 | auto 검사에서 `row >= container.rows.len()`을 먼저 요구한다. explicit rows는 후보 auto 행으로 분류되지 않는다. 통과. |
| 3 | 반복 `grid-auto-rows` 목록의 행 종류가 틀리는가 | implicit index에서 explicit row 수를 빼고 track-list 길이로 나머지를 취한다. 반복 인덱스 산출이 기존 계약과 일치한다. 통과. |
| 4 | 정수 LayoutUnit인 auto 행 때문에 분기가 과도하게 켜지는가 | f32 크기를 f64 LayoutUnit으로 바꾼 값이 정수와 다른 경우에만 fractional auto row로 판단한다. 정확한 정수 경계는 기존 변환 회귀가 보호한다. 통과. |
| 5 | fractional auto row 확인이 4-fit profile 밖에서 수행되는가 | 탐색 자체가 `four_fit_row_span` 안에서만 이뤄지며, 빈 auto track 목록은 false다. 통과. |
| 6 | five-fit 또는 기존 네 fit auto-minimum 정책의 우선순위를 빼앗는가 | 새 mixed-minimum 분기는 선행 five-fit 분기 뒤에 있고, 네 fit 일반 `UpLaterTrack` fallback 앞에 있다. 통과. |
| 7 | 전체 행 target 양자화 오류를 row tie-break 수정으로 숨기는가 | four-fit mixed-minimum total은 nearest로 별도 계산하고 residual ordering만 `UpAutoLaterTrack`으로 선택한다. CFT 40장면 검증이 row와 frame을 각각 대조한다. 통과. |
| 8 | auto 우선순위가 더 큰 growth potential보다 먼저 적용되는가 | comparator는 먼저 LayoutUnit growth potential을 비교하고 auto 종류를 그 뒤에만 비교한다. 단위 회귀에서 더 큰 non-auto 후보가 선택된다. 통과. |
| 9 | auto가 동률이 아닐 때 잔여를 받는가 | equal-potential 세 후보 중 auto row 5가 선택되는 단위 회귀와 scene 36929 RuntimeSession assertion을 확인했다. 통과. |
| 10 | 동률 non-auto 후보의 기존 row 순서를 깨뜨리는가 | auto 여부가 같으면 row index 비교를 유지한다. 단위 회귀가 마지막 row 선택을 확인한다. 통과. |
| 11 | 공통 comparator 추출이 `UpLaterTrack` 의미를 바꾸는가 | `UpLaterTrack`에서는 auto 비교를 명시적으로 건너뛴다. 기존 target/residual 정책 회귀 세 개와 변경 후 rounding policy 단위 테스트 3개가 통과했고 변경 crate scoped Clippy도 통과했다. 통과. |
| 12 | fit-content cap보다 한 단위 크게 증가하는가 | residual 후보 적격성은 해당 profile의 rounded base limit과 1 LayoutUnit 허용 경계를 계속 검사한다. full CFT row/frame 비교와 인접 profile 검사가 반증 경로다. 통과. |
| 13 | 남은 단위보다 후보가 적어도 부분 배정을 반환하는가 | 음수 leftover 또는 candidate count 초과는 `None`으로 거부한다. 부분 결과를 성공으로 반환하지 않는다. 통과. |
| 14 | 한 행에 두 번 잔여 단위를 배정하는가 | 선택은 내림 정렬 후보를 한 번씩 `take(leftover)`하고 각 선택 행의 정수 unit을 하나씩 증가시킨다. 통과. |
| 15 | 행 증가가 i64 overflow를 감추는가 | 증가에 `checked_add`를 사용한다. 합산·prefix·floor 변환의 기존 overflow 회귀를 유지한다. 통과. |
| 16 | 음수·NaN·무한 입력이 새 comparator를 통과하는가 | 후보 수집 전 입력 유효성을 확인하고 기존 invalid/overflow 회귀를 유지한다. 통과. |
| 17 | 수정된 정책이 Rust 호출 경계의 인자 혼선을 만들었는가 | residual/total 선택을 `RowRoundingPolicy`로 묶고 trace·비trace 경로가 같은 값을 전달한다. 변경 후 layout crate all-target Clippy `--no-deps`가 통과했다. 통과. |
| 18 | trace가 선택 row만 보여 주고 결과 vector와 달라질 수 있는가 | scene 36929 test가 target 9600, selected row `[5]`, RuntimeSession normalized units와 CFT unit vector를 각각 assert한다. pass05 실행은 통과했다. |
| 19 | candidate 통과가 control 회귀를 숨기는가 | CFT 40 scene에서 20 candidate·20 control, input/snapshot/result 120 phase를 독립 검증했다. control 20/20 기존 Rust row를 유지했고 최대 row 오차 0.00025px, frame 오차 0px다. 통과. |
| 20 | 제한된 매트릭스 일부를 전체 CSS Grid 완료로 표현하는가 | pass05 행렬 10/10 명령이 통과했지만 full oracle 12개 chunk 중 01·04 두 개만 실행했다. 3,840 sample 및 인접 profile 검증도 고정 범위다. 전체 138,240 scene, 전체 CSS Grid, WPT, 모바일 surface pixel은 미완료이며 C11.4/C11·`78/214`·계약 `0.1.0`을 유지한다. 통과. |

## pass05 실행 상태

| 관문 | 결과 |
|---|---|
| 고정 CFT candidate/control 40 | 40/40 통과, independent verifier 통과 |
| 균형 four-fit sample 3,840 | 통과, 416.482초 |
| scene 36929 | 통과, target 9600·selected row `[5]` |
| 거부·동일 session recovery | 통과 |
| full chunk 01·04 (각 11,520 scene) | 모두 통과, 1,244.478초·1,241.998초 |
| 인접 one-fit 2,880 pairs·three-fit 6,912 scenes | 모두 통과, 302.466초·734.922초 |
| five-fit residual 보호 회귀 | 통과, 0.773초 |
| 전체 명령 행렬 | 10/10 통과, 실패 0·건너뜀 0 |
| feature-on·feature-off test binary compile | 둘 다 통과 |

Clippy 전체 crate 명령은 수정하지 않은 `spinon-text-layout/src/normalize.rs:285`의 `needless_bool` 경고로 멈췄다. 변경 crate 자체 `cargo clippy --locked --offline -p spinon-layout --all-targets --no-deps -- -D warnings`는 통과했다. `cargo fmt --all -- --check`, `git diff --check`, rounding policy 단위 테스트 3개도 통과했다. 이 둘은 별도 근거로 보존하며 외부 경고를 수정 범위에 섞지 않는다.
