# C11.4 pass04 구현 최종 적대 검토 20관점

2026-11-28의 pass04 current-source 기준으로 서로 다른 구현 실패 관점 20개를 정리했다. I01–I07은 layout 산술·입력·실패 원자성, R08–R14는 RuntimeSession 관측·oracle 대조·완료 행렬, A15–A20은 artifact 경계·운영 경계·주변 회귀·문서 주장을 각각 검토했다. 독립 검토자들의 초기 판정에서 pass04 실행 근거가 필요했던 두 항목은 전체 행렬과 인접 profile 실행 및 source-hash closure 완료 뒤 재판정했다.

**최종 판정: 20 PASS / 0 PARTIAL / 0 BLOCKER.** 이는 구현 검토이며 PR diff 필수 검토 30회를 대신하지 않는다. C11.4/C11은 미완료이며 공식 집계 `78/214`는 유지한다.

| 관점 | 판정 | 확인한 실패 경로와 근거 |
| --- | --- | --- |
| I01 — 빈 Grid line-name 그룹 | PASS | 두 축의 빈 그룹 크기는 허용하고 빈 문자열 member는 거부한다. [layout 회귀](../../../../crates/spinon-layout/src/grid_root_html_fit_content_auto_rows_tests.rs) |
| I02 — floor 합계 overflow | PASS | 개별 표현 가능한 큰 row floor의 합산 overflow를 checked arithmetic으로 거부하며 회귀 입력이 있다. [산술 회귀](../../../../crates/spinon-layout/src/grid/root_html_fit_content_auto_rows/repeated_text/track_trace/rounding/remediation_tests.rs) |
| I03 — span/share/prefix 산술 | PASS | 합계·share·growth·prefix 누적은 checked arithmetic으로 오류를 전파한다. 최종 base/growth-limit 대입 자체를 넘치는 값으로 직접 유도하는 별도 vector는 없지만 두 대입도 checked path다. [분배](../../../../crates/spinon-layout/src/grid/root_html_fit_content_auto_rows/repeated_text/track_trace/rounding/fit_content_span_distribution.rs) |
| I04 — row-size restoration | PASS | 목표 초과 복원은 거부하고 남은 차이가 0일 때만 성공한다. [rounding 회귀](../../../../crates/spinon-layout/src/grid/root_html_fit_content_auto_rows/repeated_text/track_trace/rounding/remediation_tests.rs) |
| I05 — auto stretch overflow | PASS | row 합계, 남은 공간, row 수 변환 및 row 증분에 checked guard가 있고 overflow vector가 있다. [rounding 구현](../../../../crates/spinon-layout/src/grid/root_html_fit_content_auto_rows/repeated_text/track_trace/rounding.rs) |
| I06 — 부동소수 입력 변환 | PASS | 음수·NaN·양/음 infinity 및 범위 밖 변환을 guard한다. 양의 infinity는 unbounded-growth sentinel로 구별한다. [회귀 입력](../../../../crates/spinon-layout/src/grid/root_html_fit_content_auto_rows/repeated_text/track_trace/rounding/remediation_tests.rs) |
| I07 — 오류 시 부분 결과 노출 | PASS | normalization 실패는 output 반환 전에 전파되며 local trace/output은 오류 반환 시 버려진다. [compute 경계](../../../../crates/spinon-layout/src/compute.rs) |
| R08 — 실제 row-unit 출처 | PASS | oracle 비교는 fixture가 복제한 값이 아니라 완료된 RuntimeSession diagnostic의 row units를 사용한다. [RuntimeSession 경로](../../../../crates/spinon-runtime/src/session/tests/root_html_grid_fit_content_auto_rows/repeated_text_span/three_fit_auto_minimum/dynamic.rs), [trace](../../../../crates/spinon-layout/src/grid/root_html_fit_content_auto_rows/repeated_text/span.rs) |
| R09 — 요청 revision과 실행 revision | PASS | 결과는 요청한 layout environment revision과 완료 revision이 같은지 확인한다. [matrix](../../../../crates/spinon-runtime/src/session/tests/root_html_grid_fit_content_auto_rows/repeated_text_span/five_fit_mixed_auto_minimum/full_matrix.rs) |
| R10 — source order 비교 | PASS | forward/reverse pair는 RuntimeSession의 실제 row-unit vector를 semantic item 기준으로 비교한다. [matrix](../../../../crates/spinon-runtime/src/session/tests/root_html_grid_fit_content_auto_rows/repeated_text_span/five_fit_mixed_auto_minimum/full_matrix.rs) |
| R11 — alignment 비교 | PASS | alignment는 RuntimeSession rows로 비교하고 1 LayoutUnit tolerance 및 고정 non-auto rows를 검사한다. [matrix](../../../../crates/spinon-runtime/src/session/tests/root_html_grid_fit_content_auto_rows/repeated_text_span/five_fit_mixed_auto_minimum/full_matrix.rs) |
| R12 — final-row selector | PASS | D/E identity와 scene의 마지막 행 coverage를 직접 assertion하며 pass04 focused 결과 1/1이다. [selector](../../../../crates/spinon-runtime/src/session/tests/root_html_grid_fit_content_auto_rows/repeated_text_span/five_fit_mixed_auto_minimum/full_matrix.rs), [실행 로그](runtime-last-row-selector-pass02.log) |
| R13 — 양자화된 동률 potential | PASS | fractional candidate 두 개가 같은 양자화 potential을 갖는 focused test가 있고 pass04 layout 결과 80/80이다. [회귀](../../../../crates/spinon-layout/src/grid/root_html_fit_content_auto_rows/repeated_text/track_trace/tests.rs), [실행 로그](layout-focused-pass02.log) |
| R14 — oracle·chunk·결과 closure | PASS | 입력 metadata, 12 chunk coverage, chunk별 결과, log hash/크기와 pass04 결과가 일치한다. 414,720 scenes가 12/12 통과했다. [matrix 결과](matrix-result-pass01.json), [원본 log](full-matrix-current-row-units-pass01.log) |
| A15 — fixture artifact 경계 | PASS | 기본 artifact에는 fixture marker가 없고 opt-in artifact에는 expected markers가 있다. [경계 결과](artifact-boundary-verification.json) |
| A16 — production sorter와 진단 코드 분리 | PASS | production ordering은 shared sizing path에 남고 diagnostic collection은 feature-gated다. [sorter](../../../../crates/spinon-layout/src/grid/root_html_fit_content_auto_rows/repeated_text/track_trace/rounding.rs) |
| A17 — tie policy와 수치 guard 범위 | PASS | finite-negative guard 및 checked arithmetic을 검증했다. 잔여 동률 선택은 관찰된 Blink 순서라고 주장하지 않는 Spinon fallback이다. [negative 회귀](../../../../crates/spinon-layout/src/grid/root_html_fit_content_auto_rows/repeated_text/track_trace/rounding/remediation_tests.rs), [정책](../../../../crates/spinon-layout/src/grid/root_html_fit_content_auto_rows/repeated_text/track_trace/rounding.rs) |
| A18 — 인접 profile 회귀 | PASS | one/three/four/five/six-fit RuntimeSession 인접 profile 6/6이다. [trace log](runtime-adjacent-profiles-row-span-trace-pass01.log) |
| A19 — trace 의미·source identity | PASS | pre-stretch target과 post-stretch final units를 구분하며 manifest, focused evidence와 사후 closure hash가 일치한다. 68/68 inputs에 mismatch와 unpinned dirty inputs가 없다. [manifest](current-source-manifest-pass04.json), [사후 closure](source-hash-closure-postrun-final-pass01.json) |
| A20 — 계획·상태·로드맵 주장 | PASS | 최종 문서가 pass04 current-source 근거, bounded suite failure, 미병합 상태 및 `78/214`를 구분한다. [계획](../../../../plan/c11-4-root-html-repeated-text-row-span-five-fit-mixed-auto-minimum.md), [상태](../../../../spec/STATUS.md), [공개 roadmap](../../../../spec/public/roadmap.html) |

## 실행 근거 범위

pass04 current-source full matrix는 12/12 chunk, 414,720 scenes, 0 failure, 4,310.22초다. source/build input 68/68은 실행 전후 hash가 같다. focused layout 80/80, RuntimeSession selector 1/1, adjacent profiles 6/6, feature-scoped 두 crate Clippy, `cargo fmt --all -- --check`, `git diff --check`도 통과했다. 기본 `spinon-layout` package suite는 569 pass/1 fail이며 유일한 실패는 변경하지 않은 C15 `host_document_collects_direct_text_and_inherited_spans_in_source_order`다. [요약](README.md)
