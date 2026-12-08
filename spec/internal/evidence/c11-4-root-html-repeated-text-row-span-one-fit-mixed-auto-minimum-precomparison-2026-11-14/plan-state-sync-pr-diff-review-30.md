# one-fit mixed-minimum 계획 상태 갱신 · PR 변경분 검토

**검토 대상:** PR #1407 이후 재검증을 추가한 계획 및 해시 고정 계획 검토 문서

**변경 계획 SHA-256:** `98315f8a472e89fffdb0e81b3200be4095bcf7e469736f438daadedc8a157a35`

**검토 범위:** 이 PR의 계획 문구·검토 근거·링크 변경. RuntimeSession matrix와 제품 구현을 실행하거나 확인한 결과가 아니다.

| # | 독립 공격 관점 | 변경분 검토와 판정 |
|---:|---|---|
| 1 | 이미 끝난 PR #1381을 미완료로 되돌림 | 계획 상태는 #1381의 과거 구현 완료를 보존하고 별도 post-#1407 재검증만 추가한다. **통과.** |
| 2 | PR #1407의 범위를 과장 | 복구 조건은 계획에서 legacy endpoint로 분리되고, 기존 STATUS/PR 근거와 같은 1,920/2,880/4,320 분모를 쓴다. **통과.** |
| 3 | 실제 코드 변경을 이번 문서 PR에 숨김 | PR 범위는 계획과 검토 기록이다. product source 편집은 포함하지 않는다. **통과.** |
| 4 | 과거 120,960 pass를 새 source 결과로 재표현 | 계획은 #1381 결과를 역사 근거라고 분명히 쓰고 최신 실행을 별도 요구한다. **통과.** |
| 5 | 재검증이 신규 기능 개발로 확대 | 결과가 계약과 다를 때만 별도 코드 범위를 제안한다고 고정했다. **통과.** |
| 6 | 실제 실행 HEAD가 PR #1407 수정을 포함하지 않음 | 구현 commit `cc1ad7123` 포함을 실행 baseline 조건으로 명시한다. **통과.** |
| 7 | 문서 merge SHA를 product source identity로 혼동 | 실행 HEAD와 입력 manifest를 기록하게 하며 code revision 확인을 분리한다. **통과.** |
| 8 | 현재 main의 미추적 사용자 코드가 test target에 끼어듦 | pinned tracked-source snapshot을 요구하고 dirty main 직접 실행을 금지한다. **통과.** |
| 9 | Git metadata 누락을 임의 fallback으로 가림 | snapshot이 Git metadata 때문에 실행 불가하면 blocker로 남기며 main 증거로 부르지 않는다. **통과.** |
| 10 | 공유 Cargo target 결과를 새 source 실행으로 오인 | 별도 `CARGO_TARGET_DIR`와 lockfile/toolchain identity를 계획에 넣었다. **통과.** |
| 11 | test filter가 비슷한 이름의 다른 matrix 실행 | canonical Rust function name과 구체적인 cargo selector를 기록한다. **통과.** |
| 12 | 120,960 scene 수가 fixture metadata에만 존재 | 실제 RuntimeSession 실행 수와 기대 수를 비교하고 pass/fail/not-run을 나누도록 했다. **통과.** |
| 13 | 900 track-list 분모를 scene count와 합산 | track-list batch count는 scene 수와 별도 지표로 관리한다. **통과.** |
| 14 | 테스트가 장시간 실행되어 truncated tail을 놓침 | 이전 2,633초 실행을 근거로 외부 timeout 중단을 pass로 치지 않게 했다. **통과.** |
| 15 | 반복 run 간 fixture나 production source가 바뀜 | 실행 전·후 tracked source 및 fixture hash 동일성을 요구한다. **통과.** |
| 16 | Chrome 157 observation file이 바뀌어 oracle drift 발생 | pinned observation/hash 및 기존 고정 fixture를 비교 기준으로 유지한다. **통과.** |
| 17 | CSSOM serialization과 raw Taffy trace를 같은 값으로 대조 | 계획은 기존 trace/geometry 구분과 허용 오차를 유지하고 기준 완화를 금지한다. **통과.** |
| 18 | item별 computed minimum은 맞지만 eligibility가 틀림 | computed minimum과 automatic-minimum eligibility를 각각 확인한다. **통과.** |
| 19 | track order/size가 맞아도 span/payload/text 배치가 틀림 | row, span, item, payload frame과 text-line 관계를 비교 대상에 남겼다. **통과.** |
| 20 | source-order 뒤집기로 mask가 다른 semantic item에 붙음 | 기존 semantic ID별 mask ownership과 forward/reverse 비교를 유지한다. **통과.** |
| 21 | `align-content:stretch`에서 non-auto row까지 변함 | alignment와 visible overflow를 기존 invariant로 비교한다. **통과.** |
| 22 | legacy 결과가 mixed 결과에 중복 계상 | legacy 1,920 scene은 120,960 mixed matrix와 별도 분모로 적도록 명시했다. **통과.** |
| 23 | adjacent 2,880 regression이 생략됨 | 최신 source에서 2,880/2,880을 재확인하도록 plan gate에 포함했다. **통과.** |
| 24 | six-row position 4–6 입력이 legacy 예외로 빠짐 | 4,320/4,320 scene을 distinct boundary gate로 유지한다. **통과.** |
| 25 | positive matrix만 확인하고 invalid/recovery 경로는 빠짐 | rejection과 same-session recovery를 별도 selector·분모로 보고해야 한다. **통과.** |
| 26 | 테스트 fail 뒤 frame publication 여부를 과장 | 완료 상태는 RuntimeSession evidence로 한정하며 reject/recovery를 별도 관측한다. **통과.** |
| 27 | Android/iOS 이전 smoke를 PR #1407 이후 current-source 앱 실행으로 표현 | 이 후속은 app/GPU/device 검증이 아니라고 분명히 제외했다. **통과.** |
| 28 | C11.4 또는 공식 완료 수가 따라 올라감 | `78/214`, C11.4/C11 미완료와 contract `0.1.0`을 변경하지 않는다. **통과.** |
| 29 | 기존 plan review와 PR #1407 복구 plan review가 서로 대체됨 | 각 기록을 구분해 링크하며 새 plan hash에 대한 pass02 review를 추가했다. **통과.** |
| 30 | 계획의 Tailnet/Pages 배포 규칙이 과거와 충돌 | 사용자가 정한 Tailnet 선택 경로만 동기화하고 GitHub Pages 배포는 추가하지 않는다. **통과.** |

**판정:** 계획 갱신 diff에서 scope 확장, 상태 승격 또는 증거 종류 혼합을 발견하지 못했다. 이 기록은 후속 matrix 실행이나 구현/runtime 검토를 대신하지 않는다.
