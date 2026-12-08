# one-fit row-span 기존 control-auto 복구 계획 · 실패 관점 20개 재검토

**검토 대상:** [복구 계획](./c11-4-root-html-one-fit-row-span-legacy-zero-control-auto.md), [기존 one-fit mixed 계획](./c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum.md), [PR #1299 계약](./c11-4-root-html-repeated-text-later-fit-content-row-span.md)

**검토한 복구 계획 SHA-256:** `2418a85a942ba1f4d61746bc7bfe761b72d3840481c0618bbd406a8cbc9e758f`

pass02 검토가 놓친 six-row/position 4–6 예외 확장 가능성을 반례로 삼아, 수정된 계획을 구현 전에 다시 검토했다. 각 항목은 다른 실패 경계를 다루며 구현/runtime 20개 및 PR diff 30개 검토와 별도다.

| # | 공격 관점 | 확인 및 판정 |
|---:|---|---|
| 1 | control-auto 예외가 fit 개수만 보고 six-row에 적용 | 계획은 implicit row 수 3과 authored fit position 2·3을 함께 요구한다. **통과.** |
| 2 | six-row position 4–6의 all-zero span 입력이 빠져나감 | all-zero span이어도 control-auto 입력은 position 4–6에서 거부하는 별도 RuntimeSession 대조를 요구한다. **통과.** |
| 3 | three-row position 1까지 예외로 넓어짐 | legacy endpoint fit position을 2 또는 3으로 한정하고 position 1은 신규 계약과 분리한다. **통과.** |
| 4 | position 표기와 track list index가 0/1-based로 혼동 | CSS authored index는 1-based로 비교하고 fixture의 position 2·3을 전체 matrix에서 검사한다. **통과.** |
| 5 | hidden item 제거 뒤 implicit row 수가 달라짐 | 기존 visible-child 목록과 topology 계산을 그대로 사용하고 topology 밖은 거부한다. **통과.** |
| 6 | Style projection에서 legacy를 automatic-minimum candidate로 표시 | legacy predicate는 admission 전용이며 candidate/profile 합집합에 넣지 않는다. **통과.** |
| 7 | Layout direct admission과 projection의 예외 범위가 다름 | 양쪽에서 동일하게 three-row/position 2·3/control-auto/all-zero를 확인하고 각각 positive·negative를 실행한다. **통과.** |
| 8 | Layout frame normalization이 admission 조건보다 넓음 | normalization helper에도 three-row 및 position 2·3 gate를 요구하고 direct helper 단위검사를 둔다. **통과.** |
| 9 | 신규 control-zero mixed path가 legacy 처리 중 영향받음 | strict control-zero predicate와 legacy predicate를 분리하고 기존 mixed acceptance/rejection 회귀를 보존한다. **통과.** |
| 10 | span item에 `auto`가 섞인 control-auto mask 허용 | legacy predicate는 모든 span item이 exact zero인지 확인한다. mixed/auto input을 fail-closed한다. **통과.** |
| 11 | nonzero/intrinsic/calculated minimum이 zero로 오인 | typed computed value exact equality만 사용하고 해당 minimum 거부 regression을 유지한다. **통과.** |
| 12 | 첫 control의 style 또는 span item 조회 실패가 빈 전체 검사로 통과 | control lookup과 각 span item lookup의 성공을 개별 요구하고 item 수 3–6 topology만 받는다. **통과.** |
| 13 | control이 empty direct child가 아닌데 예외 적용 | three-row span profile이 첫 child의 empty payload와 명시 row placement를 검증하며 이 predicate를 넓히지 않는다. **통과.** |
| 14 | row-span order reversal이 semantic item ownership을 바꿈 | legacy minima는 semantic item별로 검사하고 source order reversal을 기존 1,920 matrix에 포함한다. **통과.** |
| 15 | cap/tail/alignment permutation 범위가 새로 허용 | PR #1299의 고정 30 tail order, cap·alignment matrix만 유지한다. **통과.** |
| 16 | 실패 revision이 partial layout을 게시하거나 recovery를 막음 | 동일-session recovery가 rejection 후 completed snapshot 부재와 후속 성공을 확인한다. **통과.** |
| 17 | 기존 1,920 matrix의 일부 장면만 통과 | 전체 fixture count 및 각 scene의 order/placement/frame assertions를 완료 조건으로 둔다. **통과.** |
| 18 | mixed 120,960 matrix 미실행을 legacy 복구 성공으로 오해 | 이번 완료 판정은 1,920 legacy matrix와 필요한 focused mixed 회귀를 구분하고 미실행 대형 matrix를 별도로 기록한다. **통과.** |
| 19 | browser 비교 자료를 CSS Grid 전체 적합성으로 확대 | Chrome 157은 동일 고정 장면의 oracle이며 WPT·일반 CSS 지원 주장을 금한다. **통과.** |
| 20 | 상태·버전이 범위보다 승격 | C11.4/C11 미완료, 공식 `78/214`, 내부 계약 `0.1.0` 유지와 문서 동기화를 같은 변경에 요구한다. **통과.** |

**판정:** 예외를 position 2·3 three-row endpoint에만 가두고 six-row position 4–6 all-zero/control-auto를 거부하는 조건으로 구현을 진행할 수 있다. 구현 조건이 달라지면 구현/runtime 검토에서 새 반례를 기록한다.
