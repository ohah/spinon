# C11.4 one-fit mixed-minimum PR #1407 이후 재검증 계획 · 실패 관점 20개

- 검토 대상: [재검증 계획](./c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum.md)
- 대상 계획 SHA-256: `98315f8a472e89fffdb0e81b3200be4095bcf7e469736f438daadedc8a157a35`
- 검토 종류: 이전 계획 승인과 별개인 post-PR #1407 상태 재검토. 제품 코드나 테스트는 실행하지 않았다.

| # | 공격 관점 | 검증 및 판정 |
|---:|---|---|
| 1 | PR #1381의 과거 성공을 현재 source 성공으로 재사용 | 계획은 #1407가 같은 admission 경계를 바꿨고 그 뒤 full mixed matrix를 실행하지 않았다고 분리한다. 최신 source의 120,960-scene 재실행을 요구한다. **통과.** |
| 2 | PR #1407 변경 commit을 놓친 채 실행 | 기준 source에 구현 commit `cc1ad7123` 포함을 요구하고 실행 HEAD를 고정하도록 했다. **통과.** |
| 3 | 문서 전용 commit 뒤 main hash를 product source hash로 오인 | 실행 HEAD, 코드 입력 manifest, fixture와 toolchain을 별도 기록하도록 계획했다. **통과.** |
| 4 | dirty main의 untracked full-matrix/test 모듈이 결과를 오염 | 사용자의 dirty main을 직접 실행하지 않고 pinned tracked-source snapshot을 요구한다. Git metadata 필요로 snapshot이 실패하면 main 검증이라 부르지 않는다. **통과.** |
| 5 | 공유 Cargo target의 오래된 산출물이 source 변경을 숨김 | 별도 `CARGO_TARGET_DIR`를 요구하고 lockfile과 toolchain을 manifest에 넣는다. **통과.** |
| 6 | 선택자 필터가 다른 테스트를 실행하거나 필요한 테스트를 누락 | 계획은 실제 Rust test 함수명을 고정하고 cargo 명령을 제공하며 함께 실행한 test의 exact name도 결과에 기록하도록 했다. **통과.** |
| 7 | 120,960 분모를 900 list batch와 혼동 | scene 및 track-list 분모를 따로 명시하고 expected/pass/fail/not-run 수를 각각 보고한다. **통과.** |
| 8 | 긴 matrix 중단을 전체 통과로 표시 | 직전 실행 2,633초를 기록하고 더 짧은 외부 timeout으로 중단된 결과는 통과가 아니라고 했다. **통과.** |
| 9 | 일부 chunk의 합이 전체 행렬이라고 간주 | chunk 일부 및 이전 PR 로그를 대체 근거로 금지하고 전체 120,960 scene을 요구한다. **통과.** |
| 10 | Chrome oracle나 fixture가 바뀌어 다른 입력을 비교 | pinned Chrome 157 observation과 immutable fixture hash, 실행 전후 source hash 일치를 요구한다. **통과.** |
| 11 | geometry 일부만 비교해 minimum 오류를 놓침 | computed minimum, eligibility, track order/contribution, row/span/item/payload frame과 text 관계를 포함한다. **통과.** |
| 12 | 허용 오차를 넓혀 mismatch를 정상화 | 기존 허용 오차를 유지하고 mismatch를 넘기기 위한 완화를 금지한다. **통과.** |
| 13 | baseline endpoint와 mixed endpoint를 한 결과로 합침 | uniform endpoint와 mixed matrix를 구분하며 PR #1407의 legacy endpoint도 별도 분모로 다시 확인한다. **통과.** |
| 14 | legacy 1,920 성공을 mixed 120,960 성공으로 확대 | 계획은 두 분모를 별도 결과로 요구하고 한쪽으로 다른 쪽을 대체하지 않는다. **통과.** |
| 15 | adjacent 2,880 자동-minimum 경로에 회귀가 남음 | 최신 source에서 2,880/2,880 adjacent matrix를 다시 확인하도록 했다. **통과.** |
| 16 | six-row position 4–6의 all-zero/control-auto가 잘못 허용 | 4,320 scene을 legacy position 2·3 예외와 분리해 다시 확인하도록 했다. **통과.** |
| 17 | reject 뒤 부분 결과 게시 또는 recovery 누락 | rejection과 same-session recovery test를 별도 selector·분모로 보고하라고 명시했다. **통과.** |
| 18 | Android/iOS compile·smoke를 matrix 또는 GPU parity 근거로 과장 | 이 후속의 증거를 RuntimeSession 회귀로 한정하고 앱 실행·surface pixel·hardware GPU·실기기·WPT 주장을 명시적으로 제외한다. **통과.** |
| 19 | 코드와 공식 상태·공개 roadmap·Tailnet 간 분모 불일치 | 결과에 맞춰 계획, `STATUS`, 계약 0059와 공개 roadmap을 함께 갱신하고 선택 경로의 Tailnet 동기화를 요구한다. **통과.** |
| 20 | 검증 성공을 CSS Grid 전체 지원이나 완료율 상승으로 확대 | C11.4/C11 미완료, 공식 `78/214`, 내부 계약 `0.1.0`을 보존하며 follow-up을 재검증으로 한정한다. **통과.** |

**판정:** 문서 계획은 최신 source를 분리하고 full matrix 및 legacy 경계 결과를 각각 기록하도록 보완됐다. 이 검토는 아직 matrix 실행, 구현 검토 또는 실제 PR diff 검토를 대신하지 않는다.
