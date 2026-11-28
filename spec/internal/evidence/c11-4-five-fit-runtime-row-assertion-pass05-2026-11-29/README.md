# C11.4 five-fit runtime row assertion — pass05 archive with pass06 final-candidate addendum

이 증거는 PR #1391 후보의 five-fit mixed automatic-minimum RuntimeSession/Chrome 전수 매트릭스를 기록한다.

## 실행 결과

- 후보 커밋: `3f23118747b9d6779a03f2d18924535132ff90f3`
- 후보 tree: `a6cfcf323602bb3670f53d154a5b5756cca49e1d`
- 결과: 12개 청크 통과, 0 실패, 0 무시, 718개 필터됨
- 실행 시간: 4,446.11초 (약 74분)
- 도구체인: Rust/Cargo 1.96.1
- 종료 코드: 0

정확한 실행 명령은 [matrix-command-pass01.txt](matrix-command-pass01.txt), 전체 출력은 [full-matrix-pass01.log](full-matrix-pass01.log), 종료 코드는 [matrix-exit-code-pass01.txt](matrix-exit-code-pass01.txt)에 있다.

## 소스 스냅샷 경계

[후보 소스 트리 매니페스트](candidate-source-tree-manifest.json)는 커밋의 50,198개 tracked blob을 검사했다. 누락은 0개이며 50,197개가 blob ID와 일치한다. 유일한 차이는 `platforms/android/gradlew.bat`의 줄바꿈 변환으로, 보관된 스냅샷은 CRLF, 커밋 blob은 LF다. 이 Windows Gradle launcher는 Cargo 테스트가 읽지 않는다. 실행 대상인 Rust 소스, 테스트, Cargo 설정, oracle 입력은 후보 트리와 일치한다. 추출된 스냅샷의 추가 파일은 무시된 `target/` 디렉터리뿐이다.

이 결과는 3f231 후보에 대한 로컬 테스트다. GitHub CI 결과, PR merge, 배포를 뜻하지 않는다.

## 2-fit fractional-cap adversarial probe

정적 검토가 제기한 2-fit `10.01px` cap 우려를 실행으로 확인했다. 지원되는 `span2Six-forward` RuntimeSession 장면에서 `min-height:0`, 기본 지원 text style(10px line-height), `fit-content(10.01px) fit-content(10.01px) min-content min-content max-content auto`를 적용했다. 실제 정규화 전 row sizes는 `[10.0, 10.01, 10.01, 40.0, 20.0, 30.0, 0.0]`, rounding mode는 `Up`이었다. RuntimeSession은 `Ready`를 반환했고 generic stage residual allocation은 `[640, 641, 641, 2560, 1280, 1920, 0]` LayoutUnits로 완료됐다. 따라서 검토에서 예상한 `None`/unsupported 결과는 이 지원 입력에서 재현되지 않았다. [입력 HTML](two-fit-fractional-cap-probe-input-pass01.html) · [probe 소스](two-fit-fractional-cap-probe-source-pass01.rs) · [로그](two-fit-fractional-cap-probe-pass01.log) · [명령](two-fit-probe-command-pass01.txt).

추가로 시도한 `min-height:20.02px`와 `line-height:10.01px` 변형은 `grid-auto-rows` layout projection에서 거부되어 row normalization에 도달하지 않았다. 제한 profile은 row item `min-height`를 0/auto(명시된 별도 28px 예외만)로 제한하고 `has_supported_text`는 10px line-height를 요구한다. 이 변형은 지원되는 반례가 아니다. 출력은 각각 [고정 min-height](two-fit-fixed-minimum-probe-not-admitted-pass01.log)와 [비기본 line-height](two-fit-nondefault-line-height-probe-not-admitted-pass01.log)에 보존했다.

이 probe는 적대적 반례 검증이다. 414,720-scene five-fit matrix 결과를 대체하지 않으며 PR merge/CI를 뜻하지 않는다.

### 더 작은 two-fit cap 경계

후속 검토가 10.001px를 더 좁은 반례 후보로 제안해 동일 RuntimeSession profile에서 `10.0001`, `10.001`, `10.005`, `10.007`, `10.008`, `10.009`, `10.01`, `10.015px`를 순서대로 실행했다. 8/8 모두 `Ready`였다. 10.001px는 원시 행 `[10, 10.001, 10.001, 40, 20, 30, 0]`, `Up`, target 7681, final units `[640, 640, 641, 2560, 1280, 1920, 0]`이었다. 10.008px는 target 7682이며 두 cap 행이 모두 641 units를 받았다. 이 실행은 제기된 cap-rounding failure를 재현하지 못했다. [source](two-fit-cap-sweep-source-pass01.rs) · [명령](two-fit-cap-sweep-command-pass01.txt) · [로그](two-fit-cap-sweep-pass01.log).


## 최종 후보 후속 검사 (2026-11-29)

위 12-chunk RuntimeSession 전체 행렬은 후보 commit `3f23118747b9d6779a03f2d18924535132ff90f3`에서 실행했다. 414,720 scenes, 12/12 chunk 통과, 실패 0, 4,446.11초다. 이후 PR head와 Git tree가 같다고 주장하지 않는다. 행렬 실행 후 후보에서 좁은 경고·테스트 정리를 했다. ceil helper는 `cfg(test)`로 한정했고, 진단용 `raw_total`은 opt-in feature에서만 생성하며, 중복 feature attribute는 원래의 한 개로 정리했다. last-row selector test의 정수 조건식은 Clippy가 제안한 동치식으로 바꿨다. 행렬 feature에서는 helper와 진단값이 계속 포함되며, 바뀐 selector predicate는 matrix chunk 테스트가 아닌 별도 두 장면 테스트에서 사용된다. 따라서 전체 행렬은 commit `3f231` 결과로 보존하고, 최종 후보 소스의 후속 결과는 별도로 기록한다.

- 기본 제품 library `cargo check --locked -p spinon-layout --lib`와 `cargo fmt --all -- --check`: 경고 없이 종료 코드 0.
- 집중 LayoutUnit 테스트: 4/4 통과. opt-in feature의 `line_name_groups` 테스트: 3/3 통과. 최종 후보 RuntimeSession last-row selector: 1/1 통과.
- 기본 `spinon-layout --lib`: 571 통과, 1 실패. feature `spinon-layout --lib`: 624 통과, 같은 테스트 1개 실패. 실패 항목은 C15 `host_document_collects_direct_text_and_inherited_spans_in_source_order`다. [origin/main C15 baseline 재현](main-c15-baseline-pass01.md)에서 같은 assertion 실패를 확인했으므로 PR #1391이 만든 회귀는 아니다. 이 결과는 main 전체 suite가 통과한다는 주장은 아니다.
- `spinon-layout` 및 `spinon-runtime`의 feature library Clippy는 `-D warnings`로 통과했다.
- 첫 all-target Clippy 실행에는 네 진단이 있었다. 변경한 `line_names.rs`의 `field_reassign_with_default` 두 건과 변경하지 않은 UA 테스트의 `too_many_arguments` 두 건이다. 별도 수정에서 `full_matrix.rs`의 `int_plus_one`도 고쳤고, `line_names` 초기화는 struct-update로 바꿨다. 후속 pass02 실행에서 남은 진단은 변경하지 않은 UA 테스트 `anonymous_text_hyphens.rs:117`, `anonymous_text_text_transform.rs:507`의 `too_many_arguments` 두 건뿐이다. 두 번째 실행 로그는 [feature-all-targets-clippy-pass02.log](feature-all-targets-clippy-pass02.log), 종료 코드는 [feature-all-targets-clippy-pass02-exit-code.txt](feature-all-targets-clippy-pass02-exit-code.txt)에 있고, 명령은 [pass02 결과](verification-commands-results-pass02.json)에 있다. 첫 실행도 [pass01 log](feature-all-targets-clippy-pass01.log)에 보존했다.
- 정확한 명령, 종료 코드, 전체 출력은 이 디렉터리에 보존했다. GitHub CI check는 보고되지 않았으며 이 근거는 로컬 실행 결과다.

## 최종 PR 코드 후보 matrix 및 rejection/recovery (pass06)

최종 코드 후보 534d4f0a7ef4e7ca4c352a8997e1deb77addcdeb (tree 959927d099a36bacb8ad964fdc5bafa8a02cacf2)에서 RuntimeSession/Chrome 전체 matrix를 다시 실행했다. 414,720 scenes, 12/12 chunks 통과, 실패 0, 무시 0, 필터 718, 종료 코드 0, 실행 시간 3,962.81초(66분 02.81초)다. 따라서 matrix pass01의 역사 결과와 별도로 최종 PR 코드에 대한 전체 행렬 근거가 있다.

- 정확한 명령: [matrix-command-pass06.txt](matrix-command-pass06.txt)
- 전체 출력: [full-matrix-pass06.log](full-matrix-pass06.log)
- 종료 코드: [matrix-exit-code-pass06.txt](matrix-exit-code-pass06.txt)
- 결과와 source/tree 식별: [matrix-result-pass06.json](matrix-result-pass06.json)
- 최종 후보 소스 검증: [candidate-source-tree-validation-pass06.json](candidate-source-tree-validation-pass06.json)

최종 커밋 tree의 tracked 항목 50,244개를 격리 후보 스냅샷과 비교했다. 누락은 없고 불일치 하나는 platforms/android/gradlew.bat의 CRLF/LF 줄바꿈 차이다. 이는 Windows Gradle launcher이며 Rust/Cargo matrix가 읽지 않는다. 후보의 ignored target/ 산출물은 Git source tree에 포함되지 않는다.

같은 최종 코드에서 explicit-row control의 지원 불가 min-height:auto 입력에 대한 실패 원자성과 같은 RuntimeSession 복구도 확인했다. 테스트는 partial snapshot 없이 Failed를 반환하고 유효한 환경으로 돌아온 뒤 Ready와 completed snapshot을 복구했으며 1/1 통과했다. [명령](rejection-recovery-command-pass06.txt) · [로그](rejection-recovery-pass06.log) · [결과](rejection-recovery-result-pass06.json).

최종 코드의 구현/runtime 실패 관점 20개 검토는 18 PASS / 2 PARTIAL / 0 BLOCKER이며, 별도 PR diff 30개 검토에서도 BLOCKER와 새 지원 입력 반례가 없었다. 두 검토 결과와 남은 한계는 [implementation/runtime review](implementation-runtime-review-final-20-pass06.md), [PR diff review](pr-diff-review-final-30-pass06.md)에 기록했다. 남은 PARTIAL은 일반 Blink tie-order 동등성, default/fixture compiled artifact 비교, 변경하지 않은 UA 테스트의 all-target Clippy 진단, main에서도 재현된 단일 C15 suite 실패, Chrome fixture HTML과 RuntimeSession 생성 입력의 비바이트 동일성, 제한 profile 밖 calc() 입력 범위다.

이 bounded slice는 C11.4/C11 완료가 아니다. 공식 78/214, 내부 contract 0.1.0, 미보고 GitHub CI 상태와 simulator/surface 검증 한계는 그대로 유지한다.
