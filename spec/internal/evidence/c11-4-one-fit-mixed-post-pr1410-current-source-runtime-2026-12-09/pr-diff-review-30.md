# C11.4 현재 소스 재검증 문서 PR 변경분 · 실패 관점 검토

- 검토 대상 PR: [#1411](https://github.com/ohah/spinon/pull/1411)
- 검토 대상 head: `6567a58be264a161146c33f9e941cbc988ddd707`
- 비교 base: `b2315773b5bf8ecd288fda0ec48a740c76ebc64a`
- 검토 범위: PR #1411의 27개 변경 파일. 이 검토 결과 문서는 재검토 대상 변경분에서 제외하고, 최종 diff에는 검토 기록만 추가한다.

| # | 공격 관점 | 검증 및 판정 |
|---:|---|---|
| 1 | PR이 예상하지 않은 파일을 함께 포함 | PR 파일 목록은 계획·상태·내부 계약·정적 roadmap·현재 실행 증거뿐이다. **통과.** |
| 2 | 사용자 작업 중이던 Rust module을 실수로 stage | PR 파일 목록에 runtime/style 소스나 사용자의 untracked module이 없다. **통과.** |
| 3 | 저장소 빌드·의존성·CI 설정이 바뀜 | Cargo, Bun, Xcode, Gradle, workflow 파일은 diff에 없다. **통과.** |
| 4 | Maru 또는 다른 저장소의 파일이 섞임 | diff 경로는 Spinon 저장소 안에 한정된다. **통과.** |
| 5 | 이전 PR merge base와 잘못 비교 | PR base는 `main`, head는 검토한 commit이며 실제 GitHub PR 파일 목록과 local merge-base diff가 일치한다. **통과.** |
| 6 | 검증 source SHA가 PR base와 다름 | evidence는 base `b2315773b5bf8ecd288fda0ec48a740c76ebc64a`와 tree를 고정한다. **통과.** |
| 7 | working-tree WIP가 소스 snapshot에 섞임 | index/HEAD tree가 같을 때 tracked snapshot을 사용했고 사용자 WIP를 stage하지 않았다. **통과.** |
| 8 | PR 로그가 다른 selector 실행에 속함 | matrix와 각 회귀 selector가 별도 명령·별도 파일로 기록돼 있다. **통과.** |
| 9 | feature가 꺼져 0 tests인 실행을 통과로 셈 | feature·`--lib`를 명시하고 모든 preflight가 한 건을 선택했다. **통과.** |
| 10 | preflight 목록만으로 실행 성공을 주장 | 모든 selector에는 본 실행 로그가 있으며 `1 passed; 0 failed`를 포함한다. **통과.** |
| 11 | 전체 matrix 분모를 축소하거나 다른 결과와 합산 | full matrix 120,960 scenes, 900 track lists, 169,344 eligible item occurrences를 구분한다. **통과.** |
| 12 | adjacent automatic-minimum 대조군의 pair 수를 scene 수로 오표기 | 2,880 baseline/candidate pairs와 5,760 observations를 구분한다. **통과.** |
| 13 | 계획에 있던 회귀 selector 누락 | legacy, position 4–6, control-auto 거부, all-zero 거부, 두 recovery, unsupported input, positive control을 모두 연결했다. **통과.** |
| 14 | regression 결과를 matrix denominator에 중복 합산 | 별도 selector 9개를 독립 표로 기록하고 full matrix와 합산하지 않는다. **통과.** |
| 15 | fixture hash가 계획의 원본과 다름 | snapshot에서 세 fixture SHA-256을 재확인하고 evidence에 기록했다. **통과.** |
| 16 | 실행 프로필이나 host 정보를 숨김 | Rust/Cargo 버전, macOS/arm64, 기본 unoptimized+debuginfo 프로필과 시간 비용을 적었다. **통과.** |
| 17 | debug 실행을 성능 benchmark로 표현 | 문서는 기능 회귀로 한정하고 실행 시간을 벤치마크 주장에 사용하지 않는다. **통과.** |
| 18 | 긴 실행 또는 조기 종료를 완료로 계산 | 전체 test process가 종료됐고 final output에 `1 passed`, 12,170.32초가 있다. **통과.** |
| 19 | rounding 진단을 숨기거나 실패로 과장 | 동일 진단 192건을 보존하고 pass/fail과 영향 미판정을 분리했다. **통과.** |
| 20 | 진단으로부터 미검증 fallback 의미를 단정 | 코드가 출력하는 조건만 기록하고 최종 fallback 영향은 열어 두었다. **통과.** |
| 21 | docs의 C11.4 완료 표기가 테스트 근거를 넘어섬 | 현재-source 재검증 단계 통과만 기록하고 C11.4/C11은 미완료다. **통과.** |
| 22 | 공식 완료 수 또는 internal contract 숫자가 변함 | `78/214`와 internal contract `0.1.0`을 유지했다. **통과.** |
| 23 | Android/iOS 앱을 실행했다고 암시 | 앱·실기기 결과가 이 PR에 없다고 명시한다. **통과.** |
| 24 | GPU/hardware/surface pixel 검증을 주장 | pixel readback과 hardware GPU는 미검증으로 분리했다. **통과.** |
| 25 | WPT 전체 적합성 또는 CSS Grid 전부를 주장 | WPT와 일반 CSS Grid 지원을 명시적으로 제외했다. **통과.** |
| 26 | 내부 계약 문서가 public API 변경처럼 보임 | internal 0059는 결과를 추가할 뿐 public API/FFI와 버전을 바꾸지 않는다. **통과.** |
| 27 | 로드맵 링크가 다른 경로나 일반 release site를 가리킴 | 정적 Tailnet roadmap source의 plan/evidence 경로가 repo 문서와 일치한다. **통과.** |
| 28 | GitHub Pages 또는 문서 사이트 자동 배포를 수행 | workflow·Pages source·RSPress package 변경이나 Pages 배포는 없다. **통과.** |
| 29 | PR 설명이 사용자의 Tailnet 링크 금지를 어김 | PR 본문에 Tailnet URL을 넣지 않았다. **통과.** |
| 30 | 검토 결과·CI 상태를 성공이라고 부풀림 | GitHub check은 보고되지 않았다. PR은 CLEAN 상태이며 CI 통과로 서술하지 않는다. **통과.** |

**판정:** scope, test denominator, source pin, 문서 간 상태, 검증 제한을 대조했다. 발견한 결함은 없다. Cargo 원본 로그의 마지막 빈 줄은 원시 출력을 바꾸지 않도록 유지했으며, Markdown 변경분의 whitespace check는 통과했다.
