# C11.4 `% - px` 계획 수정 적대 검토 pass02 · 20개

**검토 대상:** [계획 원문](./c11-4-root-html-fit-content-calc-subtraction.md)
**검토 대상 SHA-256:** `a6bf690c9ca4d1d5dea4fa80bea9cd4250d00098a47f19bcac2480e949766cb6`
**수정 동기:** Stylo가 동등한 author term order를 동일한 typed AST로 정규화한다는 cascade 관측.
**검토 범위:** 새 canonical-AST 계약, scene 분모, 오류·복구 경계, oracle 및 완료 조건. 제품 feature 검토는 아니다.

| 관점 | 공격 질문 | 판정과 계획의 방어 |
|---|---|---|
| 1. 의미 계약 | 계획이 CSS spelling과 product AST를 같은 것으로 취급하는가? | 지원 단위는 canonical `Sum(Percentage, Negate(LengthPx))` typed AST이고 source 표기는 별도 설명한다. 통과. |
| 2. parser 관측 | `calc(-4px + 50%)`가 실제로 다른 AST를 내는가? | cascade probe가 두 author 표기 모두 같은 AST임을 관측했다. 계획은 alias를 허용한다. 통과. |
| 3. 원문 순서 판정 | 보존되지 않는 source order를 projection에서 거부한다고 약속하는가? | 두 표기를 same AST로 명시하고 원문 순서를 판정에 사용하지 않는다. 통과. |
| 4. direct boundary | 직접 `LayoutInput`에서 비정규 순서 AST까지 허용되는가? | layout 경계는 canonical 두 term과 순서를 따로 검사하며 noncanonical AST는 거부한다. 통과. |
| 5. percentage 값 | 음수·무한 percentage가 profile에 들어오는가? | percentage 계수의 finite·nonnegative 조건을 두고 malformed value를 거부한다. 통과. |
| 6. length 값 | 양수 길이 또는 음수 literal 길이를 subtraction과 혼동하는가? | AST는 `Negate(LengthPx(l))`, `l >= 0`로 고정한다. 다른 length 형태는 rejection matrix다. 통과. |
| 7. 산술 음수 결과 | 유효한 negative resolved cap을 parse error로 다루는가? | 계산 뒤 Grid fit-content used cap에서만 하한 0을 적용하도록 분리한다. 통과. |
| 8. zero 결과 | 0px cap을 success가 아닌 fallback/rejection으로 바꾸는가? | Chrome zero scene의 `Ready` 성공을 명시한다. 통과. |
| 9. negative cap | 음수 결과와 NaN/overflow를 같은 경로로 처리하는가? | 유한 음수 cap은 0px success, nonfinite 산술은 무게시 오류로 나눈다. 통과. |
| 10. cyclic column | column cyclic percentage를 definite basis로 취급하는가? | cyclic column의 root/item/content geometry를 별도로 비교한다. 통과. |
| 11. cyclic row | column 표본으로 row-axis 계산을 대신 검증하는가? | cyclic row를 독립된 used row와 overflow frame으로 고정한다. 통과. |
| 12. definite bounds | 큰·작은 basis의 cap 구간이 중복되거나 빠졌는가? | 40px definite, 10px small, zero/negative 결과를 독립 case로 둔다. 통과. |
| 13. minimum floor | cap이 item minimum contribution을 잘라 layout 결과를 왜곡하는가? | 50px contribution이 16px cap보다 큰 별도 Chrome/layout regression을 둔다. 통과. |
| 14. prior support | subtraction 추가가 merged `% + px` profile을 바꾸는가? | 기존 네 `% + px` scene과 일반 Root HTML rejection을 regression으로 유지한다. 통과. |
| 15. 오류 원자성 | 잘못된 AST 거부 뒤 stale frame이나 다음 revision 손실이 생기는가? | 같은 RuntimeSession에서 invalid neighbor 거부와 다음 valid revision 복구를 확인한다. 통과. |
| 16. oracle 분모 | 여덟 Chrome row를 제품 장면 수로 잘못 계산하는가? | 8 oracle = 기본 geometry 6 + source-order alias 1 + minimum-floor control 1; RuntimeSession accepted input은 7이며 floor는 독립이다. 통과. |
| 17. 값의 출처 | typed AST 관측이 추론이나 API 문서 설명뿐인가? | pinned Stylo source path, source hash, 재현 command와 실제 cascade output을 evidence에 기록한다. 통과. |
| 18. dependency drift | Stylo 버전이 달라지면 AST observation이 무효가 되는가? | 현재 lockfile의 Stylo 0.22.0 source hash를 명시하고 변경 시 재관측하도록 계획한다. 통과. |
| 19. 모바일·artifact | alias acceptance가 simulator smoke나 fixture artifact로 잘못 일반화되는가? | Android/iOS는 같은 7 input route evidence만 요구하고 pixel/GPU/실기기 한계를 분리한다. opt-in fixture 경계는 유지한다. 통과. |
| 20. 범위·완료 주장 | AST normalization을 계기로 arbitrary `calc()` 또는 전체 CSS Grid로 확대되는가? | canonical AST와 기존 Root HTML topology에 한정하고 `78/214`, C11.4/C11 미완료, contract `0.1.0`을 고정한다. 통과. |

## 판정

새 source observation이 기존 계획의 reversed-term 거부 조건을 불가능하게 만들어 범위를 canonical typed AST 기준으로 수정했다. 두 동등 author 표기를 허용하는 일곱 accepted RuntimeSession input case와 별도 minimum-floor regression으로 분모를 다시 나눴다. 이 hash에 대한 새 20개 계획 관점 검토를 마쳤다. 제품 layout·RuntimeSession·앱 검증은 아직 승인되지 않았으며 별도 구현/runtime 검토가 필요하다.
