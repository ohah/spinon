# C11.4 one-fit mixed-minimum 현재 소스 재검증 계획 · 실패 관점 검토

- 검토 대상: [현재 소스 재검증 계획](./c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum.md)
- 검토 대상 SHA-256: `5ef470571c16254e5c3a4c7d0946cedfba4be9581c8c2e5ef267e55402804717`
- 검토 범위: PR #1410 이후 소스 고정, Rust fixture 실행, 분모·로그, 남은 경계와 문서 판정. 제품 구현은 변경하지 않았다.

| # | 공격 관점 | 검증 및 판정 |
|---:|---|---|
| 1 | 검증 단계 완료를 CSS 기능 완료로 승격 | 현재 소스 재검증 단계만 통과했다고 적고 C11.4/C11은 미완료로 둔다. **통과.** |
| 2 | PR #1410 이전 source를 현재 source라 부름 | HEAD와 `origin/main`이 모두 `b2315773b5bf8ecd288fda0ec48a740c76ebc64a`임을 기록한다. **통과.** |
| 3 | commit SHA는 맞지만 tree 또는 index가 다름 | tree SHA `fe7ba7859936b5df2ba289cf51f256a4978f840b`와 index/HEAD 일치를 기록했다. **통과.** |
| 4 | 사용자 WIP가 검증 source에 섞임 | dirty main 대신 tracked index snapshot과 별도 Cargo target을 사용했고 untracked WIP를 복사하지 않았다. **통과.** |
| 5 | 관찰 fixture가 다른 파일로 바뀜 | one-fit observation, two-fit correction JSON, screenshot의 SHA-256을 snapshot에서 다시 확인했다. **통과.** |
| 6 | feature-gated module이 compile되지 않음 | 모든 Cargo 실행에 `c11-4-grid-track-sizing-fixture-test`와 `--lib`를 넣었다. **통과.** |
| 7 | 잘못된 selector가 0 tests로 성공 | 전체 matrix와 9개 후속 selector 각각 `-- --list`를 남겼고 정확히 하나가 선택됐다. **통과.** |
| 8 | matrix를 일부 batch 실행으로 대체 | 본 matrix 종료 로그가 120,960 RuntimeSession scene 전체를 기록한다. **통과.** |
| 9 | scene 수와 track-list 수를 혼동 | 120,960 scenes와 900 track lists를 별도 분모로 적었다. **통과.** |
| 10 | eligible automatic minimum 수가 빠지거나 candidate 수와 혼동 | 로그에 기록된 169,344 item occurrence를 eligible occurrence라고 명시했다. **통과.** |
| 11 | adjacent matrix의 2,880 pair를 2,880 scene으로 잘못 표기 | baseline/candidate 2,880 pairs, 즉 5,760 records라고 분리했다. **통과.** |
| 12 | legacy 및 position 4–6 대조군 누락 | 1,920 legacy와 4,320 position 4–6 selector를 각각 preflight/run 로그로 남겼다. **통과.** |
| 13 | rejection 또는 same-session recovery를 positive matrix에 섞음 | 거부, recovery, unsupported input, positive control 6 selector를 독립 run으로 분리했다. **통과.** |
| 14 | 한 selector의 상세 로그가 없는 성공 주장 | 9개 selector별 preflight와 run 로그를 보존하고 20개 로그의 SHA-256 목록을 만든다. **통과.** |
| 15 | preflight만 실행하고 본 test 통과라고 표기 | 각 run 로그에 `1 passed; 0 failed`를 확인했다. **통과.** |
| 16 | 결과가 빠른 Release 또는 최적화 벤치마크인 것처럼 해석 | 기본 `unoptimized + debuginfo` 프로필과 각 소요 시간을 기록하고 성능 비교로 부르지 않는다. **통과.** |
| 17 | matrix의 긴 시간 또는 timeout을 숨김 | 실제 완료 시간 12,170.32초와 별도 matrix 소요 시간을 쓴다. **통과.** |
| 18 | fixture 전용 rounding 진단을 무시하거나 test 실패로 오해 | 같은 residual-allocation 진단 192건을 남기고 영향은 미판정이라고 제한한다. **통과.** |
| 19 | 로그 진단만으로 fallback 또는 CSS 동작을 추론 | 진단 발생 코드 경계만 설명하고 최종 fallback 영향은 후속 분석으로 둔다. **통과.** |
| 20 | Tailnet/GPU/WPT/앱 검증과 완료 집계를 과장 | 앱·GPU·WPT·실기기 검증은 없다고 쓰며 공식 `78/214`, contract `0.1.0`, 미완료 상태를 유지한다. Tailnet 배포 전이라고 판단한다. **통과.** |

**판정:** 계획의 현재 소스 재검증 항목은 지정한 RuntimeSession 증거로 닫을 수 있다. residual-allocation 진단 영향과 플랫폼·WPT 검증은 별도 작업으로 남으며, C11.4/C11 전체 완료 근거로 사용하지 않는다.
