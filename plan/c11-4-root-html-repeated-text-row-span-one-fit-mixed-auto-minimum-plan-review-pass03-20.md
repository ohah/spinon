# C11.4 one-fit mixed-minimum 재검증 계획 · 실패 관점 검토 pass03

- 검토 대상: [재검증 계획](./c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum.md)
- 대상 계획 SHA-256: `880a7df0d68146ffa48b09168e227572e2ac75468580920900d6ae219e01b9ac`
- 변경 배경: 계획의 초기 Cargo 명령이 fixture 전용 feature를 빠뜨려 exit code 0과 `0 tests`가 나왔다. 해당 실행은 무효로 보존하고, 기능 gate와 테스트 선택을 계획에 추가했다.
- 검토 범위: feature 조건, target 고정, 테스트 선택·실행 판정, 행렬 분모, 회귀 명령, 실행 자료와 주장 경계. 테스트는 아직 실행하지 않았다.

| # | 공격 관점 | 검증 및 판정 |
|---:|---|---|
| 1 | feature가 빠져 0개 테스트를 성공으로 오인 | fixture module의 `cfg(all(test, feature = ...))`와 feature 정의를 확인했다. 명령에 정확한 feature를 요구하고 0 tests를 무효로 판정한다. **통과.** |
| 2 | Cargo exit code만 통과 기준으로 사용 | exit code 외에 `running 1 test`, 정확한 test 이름과 `1 passed`를 검사하도록 했다. **통과.** |
| 3 | 라이브러리 외 integration target의 0개 실행을 실제 대상과 혼동 | `--lib`를 명시해 선택 대상 test binary를 고정했다. **통과.** |
| 4 | 필터 오타로 다른 테스트 0개 실행 | 실행 전에 같은 feature·lib 조건으로 harness 목록에서 정확한 selector를 확인하도록 했다. **통과.** |
| 5 | 이름이 비슷한 test 둘 이상 실행 | 사전 목록에서 selector가 한 번만 나타나야 하며 실행에서도 `running 1 test`를 확인한다. **통과.** |
| 6 | test discovery와 본 실행의 feature 불일치 | 목록 검사와 실제 실행에 동일한 `--lib --features` 조건을 요구한다. **통과.** |
| 7 | Cargo feature 이름이 crate 정의와 달라짐 | `crates/spinon-runtime/Cargo.toml`에서 `c11-4-grid-track-sizing-fixture-test` 이름과 dependency feature forwarding을 확인했다. **통과.** |
| 8 | fixture test 전용 feature가 product source 변경으로 오인 | 계획과 evidence는 RuntimeSession fixture test이며 제품 지원 범위 승격을 막는다. **통과.** |
| 9 | `--locked` 누락으로 lockfile이 바뀜 | corrected command에 `--locked`를 유지한다. **통과.** |
| 10 | shared target stale artifact가 source를 숨김 | 전용 `CARGO_TARGET_DIR` 사용과 lockfile·toolchain 기록을 유지한다. **통과.** |
| 11 | 사용자의 untracked source/test가 입력으로 섞임 | 고정 HEAD의 `git archive` tracked snapshot에서 실행한다. **통과.** |
| 12 | snapshot이 다른 fixture archive를 포함 | gz observation, HTML fixture, test source 각각 SHA-256을 manifest에 기록한다. **통과.** |
| 13 | 120,960 scenes를 900 batches와 혼동 | 장면과 track-list batch의 독립 분모 및 각각의 결과를 확인한다. **통과.** |
| 14 | 일부만 실행된 행렬을 전체 분모로 보고 | 한 개의 전체 matrix test가 completion summary와 분모를 출력해야 한다. **통과.** |
| 15 | 시간이 긴 실행을 중간 종료해 통과 처리 | 예상 약 2,633초와 외부 timeout 중단 무효 조건을 유지한다. **통과.** |
| 16 | 회귀 명령의 feature 생략 | legacy, adjacent, six-row 및 rejection/recovery 모두 같은 feature·lib 조건을 명시했다. **통과.** |
| 17 | 회귀 test 이름이 저장소와 불일치 | 변경된 모든 exact selector를 현재 source와 대조했다. **통과.** |
| 18 | 회귀 test를 한 selector로 뭉쳐 일부만 실행 | 각 분모와 회복 경계를 따로 실행·기록하도록 했다. **통과.** |
| 19 | 실제 test failure 로그를 재현 실패나 baseline과 혼합 | no-feature 0-test 실행은 invalid attempt JSON과 raw output으로 분리하고 통과 근거에서 제외한다. **통과.** |
| 20 | RuntimeSession 결과를 모바일·GPU·WPT 범위로 확대 | 기존 플랫폼·GPU·WPT 비주장 및 C11.4/C11 미완료 상태를 유지한다. **통과.** |

**판정:** 무효 selector 실행을 통과로 계산하지 않으며, corrected feature-gated selector가 한 건을 실제 실행하는지 먼저 검증한 뒤 전체 행렬을 시작한다. 이 검토는 corrected test 실행이나 결과 확인을 대신하지 않는다.
