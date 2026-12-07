# C11.4 두-fit mixed minimum 계획 검토 · pass03

**검토 대상 SHA-256:** `0f0b1b7c8e45a194e80596f8735fd53a58af6f03d0a4a5d2b30087886c2dcdd8`

계획의 범위 누락과 거부 의미를 다시 공격했다. 기존 pass02의 문구만 반복하지 않고 cap 표본과 현재 RuntimeSession 상태 전이를 대조했다. 이 검토는 구현 통과나 병합 승인이 아니다.

| 관점 | 공격 질문 | 판정과 필요한 근거 |
|---|---|---|
| 1. cap 표본과 지원 범위 | 4개 대표 cap 표본을 임의 수치 전체의 지원으로 해석할 수 있는가? | 새 mixed 경로에 네 쌍과 역순만 허용한다고 고정했다. 임의 cap 지원을 배제한다. 통과. |
| 2. 기존 all-auto 회귀 | 새 allowlist가 기존 all-auto min-content-floor cap domain까지 좁히는가? | gate를 zero-containing mixed-minimum 후보에만 적용하고 기존 all-auto 양성 회귀를 요구한다. 통과. |
| 3. px·percentage 단위 | 숫자는 같지만 단위가 다른 값이 실수로 허용되는가? | 단위 variant를 포함한 ordered pair를 분류하고 단위 변경 음성 대조를 요구한다. 통과. |
| 4. 양방향 배치 | 네 cap pair에서 track 순서 역전이 누락되는가? | 8개 ordered assignment를 480-list 산식과 비교한다. 통과. |
| 5. 예외·비유한 값 | NaN, 무한대, 음수, 계산식 cap이 allowlist를 우회할 수 있는가? | 기존 finite/non-negative 검증을 보존하고 `calc()`와 미등록 direct pair를 거부 목록에 넣었다. 구현 검증 필요. |
| 6. track multiset | 두 fit track 외의 min/max/auto 개수나 tail 순서가 cap 통과와 함께 바뀌는가? | 기존 6-member·tail order 검증을 유지한다. 통과. |
| 7. candidate 도달성 | unlisted cap이 candidate 탐지 실패로 다른 일반 Grid 경로에 흘러갈 수 있는가? | style projection과 layout admission 양쪽에서 mixed candidate일 때 gate를 요구한다. 구현 검증 필요. |
| 8. 계산식 활성성 | `calc()` 음성 테스트가 실제 computed calc를 활성화하지 않은 채 통과할 수 있는가? | 활성 computed track의 typed `Calc` 판정을 요구한다. 통과. |
| 9. mutation 신뢰성 | media rule이 mask나 topology를 바꿔 원래 입력 경계를 흐리는가? | 고정 sample의 topology·mask를 유지하고 computed cap mutation 자체를 확인한다. 통과. |
| 10. denominator 산식 | cap allowlist가 480 list 및 92,160 scene 수와 모순되는가? | 4쌍×양방향, 15개 위치쌍, 4개 tail order와 두 topology의 mask/order/alignment 식이 일치한다. 통과. |
| 11. oracle 무결성 | 실행 중 입력·collector·관측이 고정 Chrome 결과와 달라질 수 있는가? | 고정 hash와 test-side track/cap/mask 검증을 보존한다. 통과. |
| 12. semantic mask 소유권 | reverse DOM order에서 mask bit가 item ID 대신 위치에 붙는가? | mask의 `A–E` 소유자와 forward/reverse 대조를 유지한다. 통과. |
| 13. visibility·overflow | text overflow가 Grid item이나 used row overflow로 잘못 귀속되는가? | payload, line rect, item frame, Grid edge를 분리하고 zero-cap visible sentinel을 유지한다. 통과. |
| 14. alignment | stretch가 non-auto track까지 늘리는 잘못된 결과를 숨기는가? | `start|stretch` paired scenes와 non-auto row invariant를 각각 요구한다. 통과. |
| 15. rounding·trace | 허용 오차가 오차 원인을 가리거나 trace 분모를 숨기는가? | row/span/frame tolerance와 trace 및 rounding 관측을 구분한다. 실제 실행값은 evidence에 남겨야 한다. 통과. |
| 16. 실패 revision 일치 | 오류가 요청한 revision과 cascade가 계산한 revision이 달라도 rejection이 통과하는가? | cascade `requested`와 `completed.key`를 실패 layout `requested`에 맞춰 확인하도록 명시한다. 구현 검증 필요. |
| 17. 실패 중 이전 결과 | pending/failure 이후 이전 frame이 계속 RuntimeSession snapshot에 남는다고 잘못 가정하는가? | 코드가 새 요청에서 `layout_completed`를 비우는 점을 반영해 실패 revision의 결과 부재만 주장한다. 이전 화면 보존은 주장하지 않는다. 통과. |
| 18. 실패 후 복구 | 거부 후 동일 세션의 새 유효 revision이 실제 모든 semantic owner를 복원하는가? | 동일 RuntimeSession recovery, 새 revision, 모든 item/payload owner를 검사한다. 통과. |
| 19. 플랫폼 증거 | simulator log의 이전 성공 마커나 software renderer가 현재 기능을 증명하는가? | 실행 시각 이후의 정확한 scene marker와 fixture hash를 요구하고 visual smoke 한계를 적었다. 캡처 재실행 필요. |
| 20. 완료 상태 과장 | 이 bounded slice가 전체 CSS Grid/WPT/C11.4 완료로 표시될 수 있는가? | 공식 `78/214`, C11.4/C11 미완료, contract `0.1.0` 및 PR·Tailnet 후속 절차를 유지한다. 통과. |

## 판정

계획의 cap allowlist와 실패 revision 계약은 현재 확인된 구현 공백에 맞게 좁혔다. 구현 전제는 projection/layout 이중 gate, four-pair 양성 검사, 미등록 cap·`calc()` 음성 검사, revision key 일치 assertion, 같은 세션 recovery다. Android/iOS의 새 로그 캡처와 RuntimeSession 전체 matrix가 끝나기 전에는 실행 완료로 판단하지 않는다.
