# C11.4 `% - px` 제한 구현 계획 적대 검토 20개

**검토 대상:** [계획 원문](./c11-4-root-html-fit-content-calc-subtraction.md)
**검토 대상 SHA-256:** `25d5d76edb9f5904a00a0f0a1a9a83501a547496b57cb5ec371be4d41a229bc5`
**검토 범위:** 계획의 입력 경계, oracle 분모, 수학 의미, 실행 경로, 완료 주장. 아래는 계획 검토이며 기능 구현·실행 검증 또는 PR diff 검토가 아니다.

| 관점 | 공격 질문 | 판정과 계획의 방어 |
|---|---|---|
| 1. 제품 경계 | 이 작업이 임의 `calc()` 또는 일반 author CSS를 허용한다고 읽힐 수 있는가? | 기존 `% + px` profile에 ordered `% - px` AST 하나만 추가하고 Root HTML topology를 그대로 둔다. 전체 admission으로 확대하지 않는다. 통과. |
| 2. 동등 문법 | `calc(-4px + 50%)`도 같은 CSS 값인데 미지원 입력을 감춘 것 아닌가? | Chrome의 유효한 동등 문법을 별도 oracle control로 공개하고 이 slice에서는 명시적으로 거부한다. 추후 지원 후보로 남긴다. 통과. |
| 3. 실제 AST | 구현자가 CSS 소스만 보고 AST 형태를 추측할 위험이 있는가? | 구현 전에 실제 Stylo typed AST를 cascade test로 확인한다. 예상과 다르면 코드를 쓰지 않고 계획과 hash 검토를 갱신한다. 통과. |
| 4. 항 순서 | 중첩·교환·추가 항이 우연히 새 allowlist를 통과할 수 있는가? | `Sum(Percentage, Negate(LengthPx))` 직접 자식과 순서를 고정하고 변형 입력은 모두 rejection matrix에 둔다. 통과. |
| 5. 0 결과 | 0 cap이 잘못 invalid 처리되거나 intrinsic fallback이 되는가? | Chrome의 `40% - 4px` 0px used track을 성공 장면으로 고정하고 RuntimeSession `Ready`를 요구한다. 통과. |
| 6. 음수 결과 | 음수 cap을 오류로 취급하거나 임의 fallback으로 바꾸는가? | Chrome의 `20% - 4px` 관측은 유효 계산 후 used track 0px다. 비유한 산술 결과만 실패로 나눈다. 통과. |
| 7. clamp 범위 | 음수 clamp가 signed margin 등 다른 CSS math까지 바꿀 수 있는가? | 하한은 `fit-content()`의 Grid track-sizing 경계에만 둔다. 공통 CSS resolver와 signed 값 회귀는 수정하지 않는다. 통과. |
| 8. minimum contribution | 작은 cap이 item의 minimum contribution을 잘라 track을 잘못 줄이는가? | 별도의 fixed-minimum oracle control에서 16px cap보다 큰 50px contribution과 두 번째 track x=50px를 보존한다. 통과. |
| 9. cyclic column | column percentage가 definite basis로 잘못 해석되는가? | cyclic column scene의 used track과 root/item/content frame을 별도 기준으로 비교한다. 통과. |
| 10. cyclic row | row percentage가 column 사례만으로 대체 검증되는가? | 별도 cyclic row scene과 overflow child geometry 18px를 고정한다. 통과. |
| 11. definite basis | 40px와 10px basis의 차이 및 zero 경계를 놓치는가? | definite 40px의 16px cap, small 10px의 1px cap, zero/negative 결과를 각 장면으로 분리한다. 통과. |
| 12. 축·topology | 행·열 동시 calc, 반대 축 변화 또는 새 topology가 admission을 넓히는가? | 한 축 calc와 기존 exact topology를 유지하고 owner/property/axis/scene 변경을 거부한다. 통과. |
| 13. owner와 property | 다른 node의 계산식 handle이나 다른 Grid property로 검증을 우회하는가? | style projection과 direct `LayoutInput` 양쪽에서 owner, property, axis, AST를 재검증한다. 통과. |
| 14. 변형 AST | extra term, 음수 percentage, 양수 길이, nested/product/min/max 등이 빠져 있는가? | 계획의 명시 rejection matrix로 malformed 및 인접 AST를 fail-closed 처리한다. 통과. |
| 15. overflow와 stale 결과 | finite 항의 overflow·NaN이 `Ready` 또는 지난 revision snapshot으로 게시되는가? | 결과 finiteness와 오류 revision의 무게시를 확인하고 같은 세션 다음 valid revision 복구를 요구한다. 통과. |
| 16. 장면 분모 | Chrome oracle, 제품 성공 scene, 거부 case, 독립 layout 회귀의 수가 서로 모순되는가? | 계획을 고쳐 총 8 oracle case(제품 geometry 6, reversed syntax 1, minimum-floor 1), RuntimeSession 성공 6+거부/복구 1, floor 독립 layout 회귀로 분리했다. 이전 7/6 혼용을 제거했다. 통과. |
| 17. oracle 재현 | 브라우저 교체, fixture 수정 또는 global page offset이 기대값을 바꾸는가? | Chrome 전체 버전·실행 파일 hash·fixture/JSON/screenshot hash·viewport/DPR를 기록하고 root-relative geometry만 비교한다. 통과. |
| 18. 기존 기능 회귀 | 새 `Negate` path가 이미 병합한 `% + px` 또는 Grid floor를 손상시키는가? | 네 기존 `% + px` scene 및 fixed-minimum floor 회귀를 별도로 유지한다. 통과. |
| 19. 모바일·artifact 증거 | simulator smoke가 pixel parity·hardware GPU·기본 artifact 포함을 과장할 수 있는가? | Android/iOS는 지정 app route marker/frame/revision만 증거로 삼고 pixel·실기기·hardware GPU 미측정을 명시한다. fixture opt-in artifact 경계도 확인한다. 통과. |
| 20. 완료 주장 | 제한된 calc slice가 C11.4/C11, 전체 CSS 또는 WPT 완료로 승격될 수 있는가? | 공식 `78/214`, C11.4/C11 미완료, 내부 contract `0.1.0`을 유지하고 별도 20 implementation/runtime 검토와 30 PR diff 검토를 요구한다. 통과. |

## 판정

장면 수의 앞선 불일치를 수정한 계획 hash를 대상으로 위 20개 관점을 다시 검토했다. Chrome oracle는 8 case이고 제품 geometry 비교는 그중 6 accepted scene이며, reversed-term 거부·복구와 minimum-floor 회귀는 각각 별도 경로로 확인한다. Stylo의 실제 AST 모양은 아직 확인하지 않았으므로, 구현 시작 전 명시된 gate를 통과하기 전까지 기능 구현에 착수하지 않는다. 이 문서는 계획만 검토하며 구현 완료를 승인하지 않는다.
