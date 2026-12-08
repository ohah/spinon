# C11.4 one-fit mixed fallback 지연 계산 · 구현/runtime 실패 관점 검토

**검토 대상:** `fix/c11-4-lazy-residual-fallback`의 선택 경계 및 추가 단위 테스트
**기준:** main `a73b22094a1900af88127d4efbf1cd62e80c7385` · 구현 diff의 아래 고정 SHA-256

| 입력 | SHA-256 |
| --- | --- |
| `rounding.rs` | `4dbf456d9c4149a1ed3b41b314233f143c09c1b73d311e96b2d88608ddfd7784` |
| `selection.rs` | `57675a7111d295d40a7675afbe34e1679adf88a243846221e6023aa122ae131e` |
| `selection_tests.rs` | `0cfc8a9dd17b830f94f79f29eada275d91dee71fd3611e371edcc00c8c2f5da9` |
| 고정 baseline `matrix-120960.log` | `9b382de48c581caa35619241151510a4e92a5578c59011823e750184f1f6148b` |

## 20개 독립 실패 관점

| # | 관점 | 확인 결과 |
|---:|---|---|
| 1 | replay 성공인데 fallback이 여전히 실행됨 | `simulation_matches_trace`를 계산한 뒤 closure를 전달한다. helper test에서 capture off 호출 0회 확인. 통과. |
| 2 | `bool::then`이 closure를 eager 평가함 | `then(compute_fallback)`의 인수는 `FnOnce`이며 helper test에서 미호출을 관찰했다. 통과. |
| 3 | replay 실패 시 fallback 누락 | helper test가 mismatch에서 closure 1회를 확인했다. 통과. |
| 4 | 한 fallback 요청이 중복 계산됨 | `FnOnce`로 단일 호출 경계를 강제하고 호출 수 1을 검사했다. 통과. |
| 5 | fallback이 `None`일 때 오류를 성공으로 바꿈 | 기존 `fallback_matches_trace == false` 및 fail-closed 반환 경로는 유지된다. `None` 반환·1회 호출 test 통과. |
| 6 | capture 요청 중 진단 trace가 사라짐 | `capture_residual_allocation`이 true면 replay 성공에도 closure를 실행한다. capture 호출 1회 test 통과. |
| 7 | 제품 빌드에서 fixture 전용 capture 식별자가 노출됨 | fixture cfg에서는 기존 capture 값을 쓰고 기본 cfg에서는 false를 사용한다. 두 설정 compile/test 통과. |
| 8 | `fallback_units` trace가 성공 replay를 오해하게 만듦 | fallback 미실행 시 trace 필드는 `None`; capture 활성일 때는 계산 결과를 저장한다. capture 경계 test 통과. |
| 9 | 진단 메시지를 감춰 원인을 은폐함 | `eprintln!` 또는 잔여 할당 조건은 바꾸지 않았다. 실제 fallback 계산 때 기존 로그가 유지된다. 통과. |
| 10 | fallback 선택 기준이 바뀜 | `rows_match_trace`, `fallback_matches_trace`, 선택 우선순위는 그대로다. 통과. |
| 11 | target total LayoutUnit 반올림이 바뀜 | total 계산 호출과 인수는 변경하지 않았다. 통과. |
| 12 | stretch 후 최종 Taffy track 검사가 빠짐 | replay·fallback 공통 `rows_match_trace`는 stretch 적용 후 final track 비교를 계속 수행한다. 통과. |
| 13 | 다른 fit-count 경로까지 달라짐 | fallback helper 호출은 `one_fit_mixed_minimum` branch 안에만 있다. four/five/six-fit 분기에는 변경이 없다. 통과. |
| 14 | raw row·cap·growth-potential 산술이 달라짐 | rounding, tolerance, cap 우선순위 및 후보 정렬 코드는 수정하지 않았다. 통과. |
| 15 | 불필요한 allocation을 피하지 못함 | replay 성공/capture off에서는 기존 `Vec` fallback 결과를 만들지 않는다. 조건부 closure 구조로 확인. 통과. |
| 16 | 새 전역 상태가 병렬 test를 오염시킴 | 호출 횟수 확인은 각 test의 `Cell` 로컬 상태이며 전역 counter나 lock이 없다. 통과. |
| 17 | 선택 경계에서 panic/unchecked unwrap 추가 | 새 함수에 `unwrap`/`expect`가 없고 기존 `expect`의 논리 조건은 유지된다. 통과. |
| 18 | 실제 RuntimeSession geometry가 변함 | pinned Chrome 157 fixture의 representative scene 5개가 5/5 통과했다. 통과. |
| 19 | Rust 파일 구조·formatter/lint 회귀 | helper와 테스트를 하위 모듈로 분리했다. rustfmt, 기본·fixture layout Clippy `--no-deps` 통과. dependency Clippy는 기존 `spinon-text-layout::normalize` needless-bool 경고에서 실패했다. |
| 20 | 전체 one-fit matrix에서 회귀가 남음 | 후보 RuntimeSession matrix 120,960/120,960 scenes, 900/900 track lists, 169,344 eligible item occurrences, 실패 0으로 통과했다. test 결과 `1 passed; 0 failed; 755 filtered`, elapsed 12,143.21초다. stdout 전체에서 fixture residual-allocation 진단은 0건이었다. 통과. |

## 검증 실행 기록

- 계획 검토 20개는 이 구현 검토와 별도 파일에 기록했다.
- helper 단위 테스트: 기본 cfg 4/4, fixture feature 4/4.
- one-fit RuntimeSession representative scenes: 5/5.
- 기본 `cargo check -p spinon-layout -p spinon-runtime`: 통과.
- fixture capture matrix: 120,960/120,960 scenes, 900/900 track lists, 169,344 eligible item occurrences; `1 passed; 0 failed; 755 filtered`, 12,143.21초. fixture residual-allocation 진단 0건. 전체 stdout은 같은 evidence 디렉터리의 `one-fit-mixed-matrix-candidate.log`에 보존했다.
- 전체 workspace `cargo fmt --all -- --check`: 통과.
- scoped Clippy: 변경 crate `spinon-layout` 기본·fixture 조합 `--no-deps --all-targets -D warnings` 통과. dependency를 포함한 Clippy는 변경되지 않은 `crates/spinon-text-layout/src/normalize.rs:285`의 `clippy::needless_bool`에서 중단했다.
