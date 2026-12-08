# 계획 적대 검토 · one-fit mixed fallback lazy evaluation

대상: [`c11-4-one-fit-mixed-fallback-lazy-evaluation.md`](./c11-4-one-fit-mixed-fallback-lazy-evaluation.md)

## 20개 독립 실패 관점

| # | 공격 관점 | 확인 및 보완 | 결과 |
|---:|---|---|---|
| 1 | 계획이 실제 호출 경로를 잘못 짚음 | `rounding.rs` one-fit branch에서 replay/fallback 선택을 분리해 지정한다. | 통과 |
| 2 | 192 로그를 제품 경고로 과장 | README에서 fixture 전용 `eprintln!`와 test 결과를 분리한다. | 통과 |
| 3 | 로그가 fixture 전용이라는 사실로 runtime 비용까지 무시 | fallback 호출 자체는 제품 구성에도 있으므로 계산을 줄이는 범위를 명시한다. | 통과 |
| 4 | 현재 통과 matrix와 다른 소스를 비교 | 기준 commit과 고정 Chrome observation evidence를 명시한다. | 통과 |
| 5 | replay match 판정이 target total만 확인 | 현재 closure가 total과 final Taffy track 조건을 함께 검사하는지 유지 조건으로 둔다. | 통과 |
| 6 | final track 비교가 stretch 경로에서 달라짐 | stretch 적용 뒤 final track match를 기존 기준 그대로 유지한다. | 통과 |
| 7 | fallback이 replay 실패 시 두 번 호출됨 | replay 실패 경로에서 정확히 한 번만 실행하는 호출 횟수 검증을 계획한다. | 통과 |
| 8 | fallback 반환 `None`을 정상 replay와 혼동 | replay 실패 시 `None`은 기존 fail-closed이며, replay 성공/capture off에서만 미실행한다. | 통과 |
| 9 | capture mode의 trace 데이터가 사라짐 | capture on에서는 replay가 맞아도 trace용 fallback을 수행하도록 명시한다. | 통과 |
| 10 | `fallback_units=None` 의미가 모호해짐 | capture off 성공 replay에서 `None`이 미실행을 뜻함을 내부 trace 해석으로 적는다. | 통과 |
| 11 | fixture-only `cfg` 분기만 컴파일됨 | fixture on/off 양쪽 compile 검증을 둔다. | 통과 |
| 12 | 숫자 허용치나 알고리즘이 슬쩍 바뀜 | `Nearest`, 0.01px, sorting, cap 및 LayoutUnit 연산을 비범위·불변으로 고정한다. | 통과 |
| 13 | 192개 입력과 새 코드의 인과가 미확정 | 기존 전체 matrix 재실행 또는 현실적 제한을 투명하게 분리해 판정한다. | 통과 |
| 14 | 행렬 전체 재실행이 과도해 증거를 거짓 대체 | 완전 실행과 선택 경계 단위 검사, 저장 baseline의 증거 수준을 구분한다. | 통과 |
| 15 | filter가 0 test를 골라도 통과로 오인 | preflight에서 selector 정확히 하나 선택과 실제 실행을 요구한다. | 통과 |
| 16 | atomic rejection·same-session recovery 회귀 | 관련 거부·복구 selector를 별도로 포함한다. | 통과 |
| 17 | 비동기/동시 실행에서 전역 상태가 섞임 | closure 호출 관찰은 호출별 로컬 test state로 하고 전역 계측을 추가하지 않는다. | 통과 |
| 18 | 내부 fixture 수정이 공개 API 완료로 오인 | 공개 API·FFI·지원 표 변경을 금지하고 C11.4 미완료를 유지한다. | 통과 |
| 19 | unrelated dirty workspace 변경이 PR에 섞임 | 새 변경을 지정 파일만 선택해 검토·stage하고 기존 WIP 해시를 보존한다. | 통과 |
| 20 | 구현 검토를 계획 검토 재사용으로 대체 | 구현/runtime 20과 PR diff 30을 별도 산출물로 작성한다. | 통과 |

## 판정

계획 범위는 선택 경계의 계산 지연으로 제한되고 fallback 의미·capture trace·fail-closed 동작을 보존한다. 구현을 진행할 수 있다. 실제 코드는 계획과 별도로 새 20개 구현/runtime 실패 관점 검토를 거친다.
