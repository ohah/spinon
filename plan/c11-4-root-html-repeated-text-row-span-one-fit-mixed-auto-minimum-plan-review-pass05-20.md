# C11.4 one-fit mixed-minimum 재검증 계획 · 실패 관점 검토 pass05

- 검토 대상: [재검증 계획](./c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum.md)
- 대상 계획 SHA-256: `773990166aefb9350f800b660548840c676f7e807255f7f0b0b6c814e790170f`
- 변경 배경: 앞선 재검토에서 feature 누락으로 0개 test가 선택되는 실행과, main의 feature-gated test source가 main에 없는 two-fit fixture를 참조하는 compile blocker를 발견했다. 최신 계획에는 exact preflight 명령, fixture closure와 읽기 쉬운 회귀 selector 목록이 들어 있다.
- 검토 범위: 계획 source 고정, Cargo selector, include dependency, 실행 결과의 해석과 분모. 기능 matrix는 아직 실행하지 않았다.

| # | 공격 관점 | 검증 및 판정 |
|---:|---|---|
| 1 | fixture module의 gate를 빠뜨림 | `c11-4-grid-track-sizing-fixture-test` feature를 discovery와 본 실행에 명시했다. **통과.** |
| 2 | feature 없는 Cargo `0 tests`를 통과로 해석 | 계획은 무 feature 실행을 무효로 하고 정확한 test 실행을 성공 조건으로 요구한다. **통과.** |
| 3 | integration test target 결과를 unit test와 혼합 | `--lib`로 test target을 고정했다. **통과.** |
| 4 | test selector가 실제 이름과 불일치 | exact matrix selector를 현재 source와 비교하고, 본 실행 전에 `-- --list`를 요구한다. **통과.** |
| 5 | 비슷한 이름의 복수 test가 실행 | selector 사전 목록에서 정확히 한 건인지 검증한다. **통과.** |
| 6 | 목록 성공만으로 RuntimeSession 실행 완료 주장 | 목록과 본 실행을 별도 명령으로 두고 본 실행의 `running 1 test`·`1 passed`를 확인한다. **통과.** |
| 7 | 테스트 명령의 lockfile 변경 | 모든 Cargo 명령에 `--locked`가 유지된다. **통과.** |
| 8 | user WIP나 staged source가 snapshot에 포함 | index tree와 HEAD tree 일치를 먼저 확인하고, index의 tracked files만 snapshot에 가져온다. **통과.** |
| 9 | Git archive export 속성이 test file을 생략 | snapshot 생성법을 `git checkout-index`로 지정해 archive export 규칙에 의존하지 않는다. **통과.** |
| 10 | 활성 feature의 compile-time include가 snapshot에서 누락 | `include_str!`·`include_bytes!` dependency closure와 각 HEAD blob hash를 사전 대조한다. **통과.** |
| 11 | workspace의 untracked file로 main compile을 조용히 보수 | 누락 fixture는 blocker로 기록하고 별도 추적 복구 PR 병합 전에는 복사하지 않는다. **통과.** |
| 12 | two-fit sibling module 입력을 선택 matrix 외라며 누락 | 활성 feature가 해당 sibling module도 컴파일하므로 관련 include files까지 검사한다. **통과.** |
| 13 | 120,960 scene과 900 batch를 같은 분모로 표현 | matrix scene와 track-list batch 분모를 독립적으로 요구한다. **통과.** |
| 14 | matrix 일부 또는 0 selected를 전체 통과로 계산 | 이전 로그/chunk를 대체 근거로 금지하고 expected/pass/fail/not-run을 분리 기록한다. **통과.** |
| 15 | legacy와 adjacent 결과를 matrix 분모에 섞음 | 1,920, 2,880, 4,320 matrices와 rejection/recovery selectors를 별도 목록화했다. **통과.** |
| 16 | 회귀 test 이름 typo나 selector 누락 | 모든 recovery 및 positive control 정확한 test 이름을 current source와 대조했다. **통과.** |
| 17 | rejection 후 same-session recovery를 확인하지 않음 | legacy·mixed recovery test를 각각 별도 실행하도록 계획에 남겼다. **통과.** |
| 18 | 다른 Cargo build cache가 source 변화를 숨김 | task 전용 `CARGO_TARGET_DIR`와 toolchain·features·lockfile manifest를 요구한다. **통과.** |
| 19 | 오래 걸리는 matrix timeout을 통과로 세거나 실패와 섞음 | 직전 2,633초를 기록하고 짧은 timeout 및 원인 미상 실패 artifact를 별도 분류한다. **통과.** |
| 20 | RuntimeSession 검증을 플랫폼·GPU·WPT 지원 완료로 확대 | Android/iOS, GPU, 실기기, Release, WPT 주장을 제외하고 C11.4/C11과 `78/214`를 유지한다. **통과.** |

**판정:** 계획은 잘못된 0-test 실행과 누락된 compile-time fixture를 통과로 계산할 수 없도록 보완됐다. 추적 fixture 복구 PR 병합 뒤 새 HEAD snapshot에서 compile closure, selector 목록, 전체 RuntimeSession matrix를 실행해야 한다. 이 검토는 실행 결과가 아니다.
