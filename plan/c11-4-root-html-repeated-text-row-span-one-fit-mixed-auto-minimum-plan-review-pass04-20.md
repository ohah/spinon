# C11.4 one-fit mixed-minimum 재검증 계획 · 실패 관점 검토 pass04

- 검토 대상: [재검증 계획](./c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum.md)
- 대상 계획 SHA-256: `54c6b710252671117b859808cd3f43490e454a8cbccdd54ae1f171fa1cc7b490`
- 변경 배경: pass03 실행에서 Cargo feature 누락과 별도로, main의 feature-gated test source가 main에 없는 두 compile-time fixture를 참조하는 문제가 발견됐다. fixture 파일은 현재 workspace에만 있고 `HEAD` tree에는 없다. 계획에 tracked snapshot 입력 폐쇄 검사와 별도 복구 PR 경계를 추가했다.
- 검토 범위: 계획 source snapshot의 동일성, feature compile closure, selector preflight, fixture 복구 경계, 분모와 완료 주장. 기능 matrix는 아직 실행하지 않았다.

| # | 공격 관점 | 검증 및 판정 |
|---:|---|---|
| 1 | Git index에 staged 변경이 있어 HEAD snapshot이 오염 | index tree와 HEAD tree가 같아야 snapshot을 만들도록 했다. **통과.** |
| 2 | snapshot 생성이 ignored/untracked WIP를 포함 | `git checkout-index --all`로 tracked index만 복사하고 dirty main 경로를 직접 쓰지 않는다. **통과.** |
| 3 | `git archive` 속성 처리로 추적 파일이 누락 | `checkout-index`를 지정해 archive export 동작에 기대지 않도록 수정했다. **통과.** |
| 4 | tracked Rust source가 untracked fixture를 컴파일 때 포함 | feature 활성화에 따른 `include_str!`/`include_bytes!` closure 검사를 요구한다. **통과.** |
| 5 | 누락된 include를 workspace WIP에서 복사해 main 결과로 위장 | untracked source 복사를 금지하고 별도 복구 PR 및 새 snapshot을 요구한다. **통과.** |
| 6 | sibling test module의 missing assets가 target selector와 무관하다고 무시 | 선택 test만 실행해도 Rust는 crate test module을 먼저 컴파일하므로 전체 활성 compile closure를 검사한다. **통과.** |
| 7 | 두 fixture 중 하나만 복구하고 다른 오류를 놓침 | 모든 compile-time includes가 존재하고 Git blob과 byte-identical인지 확인하도록 했다. **통과.** |
| 8 | 누락 파일을 빈 파일로 대체 | 임의 placeholder 허용 없이 원본 고정 fixture 복구만 허용한다. **통과.** |
| 9 | fixture가 잘못된 scene이나 screenshot인데 경로만 추가 | 기존 test의 metadata, scene, screenshot hash assertion을 그대로 실행해야 한다. **통과.** |
| 10 | screenshot 수정 근거와 이미지가 서로 불일치 | correction JSON의 scene·경로·SHA와 PNG 실제 SHA/dimension을 별도로 확인하도록 복구 PR 검토에 포함한다. **통과.** |
| 11 | root fixture branch와 two-fit sibling 테스트 입력을 혼합 | 두 경로가 각각의 test 목적과 source path에만 쓰이는지 실제 reference를 확인한다. **통과.** |
| 12 | Cargo feature가 없는 실행을 0 tests 성공으로 계산 | `c11-4-grid-track-sizing-fixture-test`와 `--lib`를 필수 지정한다. **통과.** |
| 13 | test 이름 typo가 정상 exit 0으로 통과 | 실행 전 `-- --list`에서 exact selector가 한 번 있는지 확인한다. **통과.** |
| 14 | listing은 한 건인데 본 실행은 다른 target/feature | 목록과 본 실행에 동일한 feature·lib 조합을 쓴다. **통과.** |
| 15 | 실행 로그의 `0 tests`를 놓침 | 정확한 이름의 `running 1 test` 및 `1 passed`를 성공 조건으로 삼는다. **통과.** |
| 16 | main tree와 PR 검증 source를 혼동 | fixture 복구 PR 병합 후 새 HEAD/index를 기준으로 snapshot과 manifest를 다시 만든다. **통과.** |
| 17 | 120,960 scene와 900 list batch 분모 혼동 | 두 분모와 actual pass/fail/not-run을 독립 기록한다. **통과.** |
| 18 | 회귀 selector들이 feature gate 밖에 남음 | legacy, adjacent, six-row, reject/recovery 실행도 동일 feature 조합으로 한 건씩 사전 검사한다. **통과.** |
| 19 | 컴파일 실패를 matrix failure 또는 base failure로 분류 | missing compile-time input은 실행 전 source-fixture blocker로 분리하고 원본 compiler 로그를 보존한다. **통과.** |
| 20 | bounded RuntimeSession 결과를 플랫폼·GPU·WPT 완료로 확대 | 해당 플랫폼 검증을 추가 수행하지 않는 한 RuntimeSession 결과로만 기록하고 공식 상태 수치를 유지한다. **통과.** |

**판정:** main에 누락된 fixture를 몰래 보충하지 않는다. 원본 fixture 복구가 별도 PR에서 병합된 뒤 HEAD 기준 snapshot을 다시 만들고, compile closure와 exact selector를 확인하고서만 120,960-scene matrix를 시작한다. 이 검토는 fixture 복구 PR 검토나 matrix 실행을 대신하지 않는다.
