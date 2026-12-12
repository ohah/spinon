# C11.4 four-fit auto 행 잔여 배분 계획

**상태:** 계획 후보. 이 문서의 새 20관점 검토가 통과하기 전에는 제품 코드나 테스트 계약을 수정하지 않는다.

**공식 상태:** C11.4/C11 미완료 · `78/214` · 내부 계약 `0.1.0` 유지

## 목적

앞선 총량 양자화 작업에서 full-oracle harness를 Cargo test graph에 연결한 뒤, Chrome 157 scene `36929`의 행 단위 1 LayoutUnit 차이가 드러났다. 현재 총합은 Chrome 관측과 같지만 잔여 단위가 다른 행에 배정된다. 이 계획은 four-fit mixed-minimum 경로의 동률 잔여 행 선택만 조사하고 수정한다.

이번 장면에서 관측된 사실은 제한적이다. CFT 공개 geometry에서 환산한 행 단위 벡터는 `[640, 1920, 1920, 2560, 853, 854, 853]`이고 RuntimeSession은 `[640, 1920, 1920, 2560, 853, 853, 854]`를 만들었다. 둘 다 총합은 `9600`이다. 현재 trace에서 잔여 후보 행은 `[4, 5, 6]`, 후보별 growth-potential은 모두 `853` LayoutUnit, 남은 잔여는 `1`이다. row 5는 auto 행이며 row 4와 6은 fit-content 행이다. 현재 `UpLaterTrack` 동률 규칙은 auto 여부를 보지 않고 가장 뒤의 row 6을 선택한다. CFT 관측은 row 5에 1단위를 둔다.

이 장면의 pre-alignment 세 fractional row는 모두 f32 `13.333333015441895` CSS px다. 각 row는 `853.3333129882812` LayoutUnit이며 fractional 합은 `0.99993896484375`다. 따라서 `floor_total=9599`에서 nearest와 ceil 모두 `target_total=9600`을 만든다. 이 재현의 차이는 총량 반올림 정책이 아니라 잔여 1단위를 받을 동률 행 선택에서 나온다.

이 관측은 Blink 내부 정렬 순서나 모든 동률의 보편 규칙을 증명하지 않는다. 이 계획은 고정 CFT 관측과 네이티브 코드를 대조해 해당 프로파일에서 검증 가능한 정책을 찾는다. 총량 양자화 정책, 전체 Grid 적합성, CSS 전체 지원 범위를 다시 정의하지 않는다.

## 재현 자료와 고정 경계

- 기준 checkout: branch `docs/c11-4-apfs-budget-pass09`, HEAD `912a7e4cd5544d8c060c93642d270f2e676ffd2e`. 사전 dirty 상태와 기존 evidence는 보존한다.
- 고정 Chrome 관측: `spec/internal/evidence/c11-4-root-html-repeated-text-row-span-four-fit-mixed-auto-minimum-precomparison-2026-11-12/chrome157-four-fit-mixed-observation.ndjson.gz`, SHA-256 `312497ced752c543ba367b57995c49bf00fe51bb5bcdd22f5302af0d7fc22570`.
- 실패 실행: `spec/internal/evidence/c11-4-four-fit-mixed-total-quantization-2026-12-12/validation-matrix-pass03.json`, SHA-256 `d4e071e52a05d0521886f84df0743d0863928da4c4af6c9a4ebd6b1044257377`. scene `36929`의 테스트 결과는 `four-fit-known-scene-36929-pass03.stdout.log`에 보존한다.
- 원인 trace: `scene36929-pass12-diagnostic-pass01.stderr.log`, SHA-256 `de1fab751b884336fd3085ead4ee6a15871fbf89ef3de2426202d0942fcd962b`. 이 trace의 현재 상태는 `target=9600`, `floorTotal=9599`, `leftover=1`, `candidateOrder=[4,5,6]`, `selectedRows=[6]`, 최종 row vector `[640,1920,1920,2560,853,853,854]`다.
- 선행 CFT 40 scene 결과는 pass03 manifest의 `cft-candidate-pairs` 항목에 기록되어 있다. 40 scene과 균형 표본 3,840 scene은 선행 총량 변경에서는 통과했고, 이번 row-order 변경 후 다시 실행해야 한다.
- 현재 구현 파일 `rounding.rs` SHA-256 `e8bd9e3e8eec17acd654d214b0c10cabd7f0f9c706bc36b60f141f98b9f467c0`; 순수 정책 회귀 `rounding/remediation_tests.rs` SHA-256 `4817d9aeed2d0aa6b0fd6550564aa6a4ab16e66dcc046b30b4ff1530961186c9`.
- 고정 RuntimeSession harness: parent `four_fit_mixed_auto_minimum.rs` SHA-256 `91f2c4f1f4ca06fb21d70ad4034e7aed13861cf233e3c87402e15d5bc4766ffb`; full matrix `full_matrix.rs` SHA-256 `d03d9d041a6ed75bc368efebc793abbcc1980fa86dd1d34fb7db5669fdc308b4`.
- 조사 실행 `parsed_root_html_four_fit_mixed_pass12_prealignment_join_is_recorded`는 1개 테스트가 성공했고 stdout/stderr를 위 evidence 폴더에 보존했다. 전달 시점에 feature-on matrix pass03은 7개 command 중 2개가 실패/중단되어 전체 통과가 아니다.

검토 뒤 checkout, 입력, source 또는 harness hash가 달라지면 구현을 시작하지 않고 새 계획 개정판을 만들어 새 20관점 검토를 한다. 계획 검토 전에 변경된 dirty 파일은 되돌리거나 정리하지 않는다.

## 변경 범위와 금지 범위

1. 변경 후보는 four-fit mixed-minimum 분기에서 동률 growth-potential 후보를 고르는 row-level tie-break다. 기존 `TotalRounding::Nearest` 집계 목표와 전체 `target_total=9600` 계약은 그대로 둔다.
2. 현 `ResidualRounding::UpAutoLaterTrack`의 auto-track tie-break를 이 프로파일에 한정해 재사용할 수 있는지 먼저 검증한다. 이 정책은 후보 자격과 growth-potential 우선순위를 유지한 뒤 동률 auto 행을 row index보다 앞세우는 것으로 현재 코드에 구현되어 있다. 결과를 가정하지 않고 실제 CFT matrix로 판정한다.
3. 수정은 `four_fit_mixed_minimum`만 대상으로 한다. one-fit, three-fit, 일반 four-fit span, five-fit, auto-row stretch 및 기본 feature 경계의 정책은 바꾸지 않는다.
4. 동일한 growth-potential 동률에 대해서만 auto 여부가 우선순위를 갖게 한다. 서로 다른 growth-potential 값의 정렬 순서를 바꾸거나 row eligibility를 완화하지 않는다.
5. 허용오차 확대, scene/input 변경, failing test 비활성화, expected row 교체는 금지한다. CFT 공개 CSS geometry는 row별 `.01 CSS px` 기준으로 판정하며 exact LayoutUnit 벡터는 고정 회귀 보조 기준으로 쓴다.
6. 현재 고정 oracle이 관측하지 않은 Blink 내부 comparator 동작을 구현 근거로 단정하지 않는다. 추가 동률 조합이 반대 결과를 보이면 그 결과를 보존하고 구현을 중단한다.
7. public API, CSS parser/cascade, Taffy 의존성, FFI, GPU, OTA, 내부 계약 버전 및 C11.4 완료 수는 변경하지 않는다.

## 구현 전에 확인할 계약

- `four_fit_mixed_minimum`의 분류가 scene `36929`뿐 아니라 고정 CFT 40 candidate/control 역할과 균형 표본의 해당 케이스에 일관되게 적용되는가.
- auto 여부 tie-break가 growth-potential 동률에서만 작동하는지 순수 Rust 회귀로 입증되는가.
- fixed/non-auto 후보가 유일하게 더 큰 potential을 가질 때 auto 후보를 선택하지 않는가.
- 같은 potential과 같은 auto 상태일 때 row index 우선 동작이 유지되는가.
- 잔여 수가 0, 1, 2 이상일 때 후보 선택이 비음수·cap·target 합계를 지키는가.
- feature-on fixture가 실제 실행되고, feature-off 기본 빌드에 검증 경로가 들어가지 않는가.

하나라도 현 구현 경계로 증명할 수 없으면 코드를 바꾸지 않고 계획을 갱신한다.

## 실행 및 통과 기준

1. 실행 직전 HEAD와 고정 입력·소스·harness hash, 새 evidence 경로 부재를 기록한다. 이 기록은 선행 pass03을 덮어쓰지 않는다.
2. 순수 Rust 회귀를 추가한다. 최소한 아래를 확인한다.
   - 동률 potential 후보 중 auto 행이 잔여 1단위를 받는다.
   - 동률이 아닌 큰 potential 후보가 auto 여부보다 우선한다.
   - 동률 non-auto 후보는 기존 row-index tie 규칙을 유지한다.
   - 잔여 0/1/복수, row cap, 총합 보존, 음수/overflow 거부가 유지된다.
   - `TotalRounding`의 nearest/up 동작 및 `UpLaterTrack` 기존 policy 회귀가 그대로 통과한다.
3. feature-on harness를 실제 실행한다. 각 filter는 예상 테스트 수와 테스트 이름을 확인한다. 종료 코드만으로 통과를 선언하지 않는다.
   - `parsed_root_html_four_fit_mixed_scene_36929_runtime_rows_match_chrome`: 1개 실행. Chrome 관측 row vector 및 `.01 CSS px` row별 판정 통과, target `9600`, selected row `[5]` 확인.
   - `cft_four_fit_mixed_minimum_current_source`: candidate/control 40 scene 모두 실행, control 불변, candidate row/item frame 모두 `.01 CSS px` 이내.
   - `parsed_root_html_four_fit_mixed_minimum_matrix_chunk_matches_chrome`: 3,840 scene 표본 1개 테스트 통과.
   - `parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_01_matches_chrome`: 선행 계획의 중단된 gate를 재실행한다.
   - `parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_04_matches_chrome`: scene 36929가 속한 11,520 scene chunk를 전체 실행한다.
   - `parsed_root_html_four_fit_mixed_minimum_rejects_control_and_invalid_item_then_recovers`: 1개 실행.
   - 인접 보호: one-fit 2,880 candidate/control pair, three-fit 6,912 scene, five-fit 대표 residual 테스트 각각 1개 실제 실행.
   - pass03의 3,840 scene 측정은 409.202초다. full chunk 하나는 11,520 scene이므로 선형 환산은 약 20분이지만 실제 실행 시간의 보장은 아니다. 시간 상한으로 중단하지 말고, 실행이 중단되면 결과를 incomplete로 남긴다.
4. 전체 oracle 138,240 scene과 one-fit 120,960 전체 실행은 별도 exhaustive follow-up으로 유지한다. chunk 01과 04 성공을 전체 matrix 완료로 표현하지 않는다.
5. 고정 feature-on test binary의 경로·SHA와 실행 전후 불변, expected test name/count, stdout/stderr hash를 독립적으로 기록한다. 기존 `spec/internal/evidence/c11-4-four-fit-mixed-total-quantization-2026-12-12/verify_cft_total_quantization.py`를 독립 verifier로 재실행한다. verifier는 oracle hash, scene role/order, 모든 candidate/control row와 frame을 Rust test assertion과 별도로 확인해야 한다. 현재 verifier가 새 RuntimeSession trace 선택을 판정하지 않으면 해당 검사만 별도 독립 확인으로 추가한다.
6. 기계적 검사: `cargo fmt --all -- --check`, `cargo test --locked --offline -p spinon-layout total_rounding_policy`, feature-off `cargo test --locked --offline -p spinon-runtime --no-run`, `cargo clippy --locked --offline -p spinon-layout --all-targets -- -D warnings`, `git diff --check`.
7. 새 고정 반례, control 회귀, 실제 test 0개, frame overflow, feature 경계 위반 중 하나라도 있으면 해당 evidence를 보존하고 통과를 선언하지 않는다.

## 문서, 검토 및 배포 경계

- 이 계획 자체의 신규 20관점 검토가 먼저 필요하다. 계획 통과 뒤에만 구현한다.
- 구현 뒤에는 계획 리뷰 표를 재사용하지 않는 신규 20관점 runtime/implementation 검토를 수행한다. 결함을 고치면 영향받는 관점과 검증을 다시 확인한다.
- PR 생성 시 별도 30관점 PR diff 검토를 수행한다. 계획/구현 검토 횟수로 대체하지 않는다.
- 결과에 맞춰 `spec/STATUS.md`와 `spec/public/roadmap.html`을 동기화한다. C11.4/C11 미완료, `78/214`, 내부 계약 `0.1.0`을 결과 근거 없이 변경하지 않는다.
- Tailnet 미리보기 동기화는 별도 allowlist·backup·hash·browser plan과 신규 20관점 검토 뒤에만 한다. GitHub Pages는 배포하지 않는다.
- 이 제한 작업은 정확히 검증한 CFT scene, 40 pair, 표본 및 두 full-oracle chunk까지만 보고한다. 나머지 full oracle, 모바일 실기기, GPU pixel parity는 완료로 표시하지 않는다.
