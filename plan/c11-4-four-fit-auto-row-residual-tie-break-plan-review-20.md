# C11.4 four-fit auto 행 잔여 배분 계획 검토 20

- 검토 대상: `c11-4-four-fit-auto-row-residual-tie-break.md`
- 검토 대상 SHA-256: `5bc4d9d6f271fbd11139285270e981435b0e6d6f575ef05900ea4225523a54b3`
- 검토 목적: 알려진 Chrome 157 scene `36929`의 단일 LayoutUnit 행 배분 차이를 원인에 맞는 좁은 변경으로 검증하고, 이전 총량 변경·다른 Grid profile·완료 판정과 섞이지 않는지 확인한다.
- 판정: 계획 검토 통과. 아래 통과 조건을 지킨 범위에서 구현을 시작할 수 있다. 새 고정 반례나 control 회귀가 나오면 구현을 멈추고 계획을 다시 검토한다.

| # | 공격 관점 | 확인 근거와 판정 |
|---:|---|---|
| 1 | 한 scene의 오차를 전체 CSS Grid 결함으로 일반화하는가 | 계획은 고정 scene·40 pair·3,840 sample·두 chunk의 관측 범위만 허용하고 전체 138,240 scene 완료를 명시적으로 제외한다. 통과. |
| 2 | 총량 nearest 변경을 이 scene의 직접 원인으로 오인하는가 | trace의 raw f32 fractional 합은 `0.99993896484375`; nearest와 ceil 모두 floor `9599`에서 target `9600`을 만든다. 원인을 row tie-break로 분리했다. 통과. |
| 3 | 대상 총합 자체가 틀렸다고 오인하는가 | CFT 환산 vector와 RuntimeSession vector 모두 합계 `9600`; 차이는 row 5와 6 사이의 1단위뿐이다. 통과. |
| 4 | CFT 기대값과 실제 RuntimeSession vector가 다른가 | 고정 oracle scene 36929와 pass03 실패 stdout이 각각 기대 `[640,1920,1920,2560,853,854,853]`, 실제 `[640,1920,1920,2560,853,853,854]`를 고정한다. 통과. |
| 5 | row 5의 auto 분류가 이름으로만 추정되는가 | 고정 residual trace에서 row 5 `autoTrack=true`, row 4·6 `false`로 기록된다. 통과. |
| 6 | 후보들이 실제 동률인지 확인하지 않는가 | trace상 rows `[4,5,6]`의 growth-potential units가 모두 `853`이고 leftover는 `1`이다. 통과. |
| 7 | 현재 UpLaterTrack이 왜 row 6을 고르는지 근거가 있는가 | `rounding.rs`는 이 variant에서 auto tie 비교를 건너뛰고 이후 row index로 정렬한다. selected row `[6]`가 실행 trace와 일치한다. 통과. |
| 8 | 제안된 UpAutoLaterTrack이 실제 row 5를 고르는가 | 같은 파일의 comparator는 같은 potential 뒤 auto bool을 정렬하고 selection은 역순 끝에서 수행한다. 구체 선택 `[5]`는 수정 후 RuntimeSession trace와 CFT matrix로 입증하도록 계획했다. 통과. |
| 9 | auto 우선순위가 더 큰 potential을 덮어쓰는가 | 계획은 potential 비교를 먼저 유지하고 auto 순서는 동률에서만 적용하며, 더 큰 non-auto potential 단위 회귀를 요구한다. 통과. |
| 10 | 동일 상태의 동률에서 기존 row-index 순서를 불필요하게 바꾸는가 | 계획은 동률 non-auto 후보의 row-index 규칙 및 다른 residual variant 보호 테스트를 요구한다. 통과. |
| 11 | 새 정책이 one-fit·three-fit·일반 four-fit·five-fit에 퍼지는가 | 변경 경계를 `four_fit_mixed_minimum` 하나로 제한하고 인접 2,880/6,912/대표 five-fit 회귀를 실행한다. 통과. |
| 12 | total rounding과 residual ordering을 다시 결합하는가 | 계획은 `TotalRounding::Nearest`, target, aggregate 경로를 유지하고 row-level tie만 수정한다고 못박는다. 통과. |
| 13 | 4자리 CFT CSS 출력에서 LayoutUnit을 과도하게 exact oracle로 취급하는가 | 공개 geometry의 acceptance는 row별 `.01 CSS px`; exact unit vector는 회귀 보조 기준으로 구분했다. 통과. |
| 14 | known scene 검사만 통과시키고 pair control을 깨뜨리는가 | 고정 CFT 40 scene candidate/control을 모두 다시 실행하고 control 불변 및 row/item frame 허용오차를 요구한다. 통과. |
| 15 | balanced 3,840 sample을 전체 oracle로 과장하는가 | 3,840 표본과 전체 oracle을 분리하고 full chunk 성공도 전체 완료로 부르지 않는다. 통과. |
| 16 | scene 36929가 요구된 full chunk에 포함되지 않는가 | chunk size `11,520`; scene index `36929`는 zero-based chunk 3, 즉 `full_chunk_04` 범위 `34560..46079`에 포함된다. 통과. |
| 17 | 선행 chunk 01 중단을 성공으로 재사용하는가 | pass03 기록은 chunk 01을 SIGINT로 중단했고 새 계획은 01을 다시 실행한다. 통과. |
| 18 | rejection/recovery 또는 filter 0개를 놓치는가 | recovery 명령을 별도로 실행하고 expected test name/count를 검사하며 Cargo 종료 코드 단독 판정을 금지한다. 통과. |
| 19 | fixture feature가 기본 제품 build에 섞이거나 다른 바이너리를 실행하는가 | feature-on binary hash와 실행 전후 불변 및 feature-off no-run을 분리 확인한다. 통과. |
| 20 | 제한된 로컬 결과가 roadmap 완료·Tailnet 배포로 과장되는가 | C11.4 `78/214`, contract `0.1.0`, 미실행 full oracle을 유지하고 로컬 문서 갱신과 별도 reviewed Tailnet publish를 분리한다. 통과. |

## 잔여 제한

- 이 검토는 고정 Chrome 결과와 Spinon trace의 계획 적합성을 검토한다. Blink의 내부 tie comparator나 미측정 장면의 규칙을 증명하지 않는다.
- chunk별 실제 실행시간은 아직 없다. 3,840 sample의 409.202초에 따른 11,520 scene의 약 20분 추정은 순수 선형 환산이며 제한시간으로 쓰지 않는다.
- 구현 후 별도의 새 20관점 runtime/implementation 검토와, PR 작성 시 별도의 30관점 diff 검토가 남아 있다.
