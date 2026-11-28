# C11.4 fixture와 기본 Root HTML 텍스트 렌더 경계

2026-11-22에 C11.4 fixture feature가 기본 Root HTML의 익명 Grid 텍스트 frame을 제거해 기본 렌더 attach가 실패하는 교차 경로를 분리하고 수정했다.

## 원인과 수정

`c11-4-grid-track-sizing-fixture-test`를 켠 실행에서 Node 17의 `root_html_default_render_owner_frame_missing`이 발생했다. 사전에는 feature-off 대조를 실행하지 않았으므로, 해당 비교를 이미 수행한 것처럼 기록하지 않는다. `runtime_layout.rs`가 진단용 anonymous Grid text frame을 `LayoutOutput.frames`에서 분리한 다음, `root_html_default_render::attach`가 같은 map에서 paragraph owner frame을 조회하는 순서였다. 분리된 frame은 진단 구성에는 전달됐지만 렌더 attach에는 전달되지 않았다. 이 detach 경로는 검증 전 HEAD에도 있어 Rust 1.100 경고 정리의 회귀로 취급하지 않는다.

수정은 detached frame map을 Root HTML text attach의 fallback 입력으로 전달한다. attach는 기존 `LayoutOutput.frames`를 우선 조회하고, 해당 map에 frame이 없을 때만 C11.4 fixture map을 조회한다. 진단용 frame 분리와 generic render builder 입력은 그대로 유지한다. feature off에서는 fallback이 `None`이다. revision 검증·중복 owner 오류·missing frame 오류는 그대로 둔다.

## 실행 결과

- 수정 전 feature on: 기본 익명 Grid text test 0/1, Node 17 `root_html_default_render_owner_frame_missing`.
- 수정 후 feature off: 같은 test 1/1 통과 (`feature-off-regression.log`).
- 수정 후 feature on: 같은 test 1/1 통과 (`feature-on-regression.log`).
- C11.4와 C11.3.3 fixture feature 동시 활성: 같은 test 1/1 통과 (`combined-features-regression.log`).
- feature on `anonymous_grid` 필터: 29/29 통과 (`anonymous-grid-suite.log`).
- two-fit mixed-minimum 대표 RuntimeSession: 1/1 통과 (`two-fit-representative.log`).
- feature on layout/runtime all-targets strict Clippy: 종료 코드 0 (`package-clippy.log`).
- `cargo fmt --all -- --check`, `git diff --check`: 둘 다 종료 코드 0.

## 20개 구현/runtime 적대 관점

새 관점별 판정은 [`implementation-review-20.md`](implementation-review-20.md)에 기록했다. 결과는 19 PASS / 1 PARTIAL / 0 BLOCKER다. PARTIAL은 C11.4 cyclic fit-content calc 장면에서 별도 scene-specific test를 실행하지 않은 범위다. 해당 호출부는 strict Clippy에서 컴파일됐고 fallback을 전달한다.

## 남은 검증 경계

이번 수정 뒤 current-source two-fit full matrix를 별도 pass04로 실행해 92,160/92,160 scene·8/8 chunk가 통과했고, 실행 전후 26개 입력 hash가 일치했다([pass04 manifest와 원본 로그](../c11-4-two-fit-mixed-runtime-current-source-pass04-2026-11-22/README.md)). pass01은 argument bundling·revision assertion·이 fallback 수정 전의 역사 실행이다. Android/iOS Simulator, hardware device, full workspace tests, PR diff 30관점 검토, PR 생성/병합은 여전히 이 evidence 범위 밖이다. C11.4/C11 미완료, 공식 완료 `78/214`, internal contract `0.1.0` 유지.

검증 시점은 `run-manifest.json`에 기록했다. source hash는 검증 후 파일 상태이며 실행 전 hash closure를 주장하지 않는다.
