# Stylo AST 정규화 반영 계획 PR 변경 검토

**기준 커밋:** `6b40dd22cd59692b1c29a5e429d98e990497ccff` (`origin/main`)
**계획 hash:** `a6bf690c9ca4d1d5dea4fa80bea9cd4250d00098a47f19bcac2480e949766cb6`
**검토 범위:** 계획 수정, 새 20관점 검토, Stylo 관측, Chrome oracle 설명, 상태·계약·로드맵 동기화.

| 관점 | 공격 질문 | 판정 |
|---|---|---|
| 1. 변경 경계 | 계획 PR이 product runtime을 바꾸거나 지원 완료로 표시하는가? | 계획·근거·상태 문서만 수정한다. 통과. |
| 2. 새 plan hash | pass02 review가 실제 수정 계획을 가리키는가? | SHA-256 `a6bf690c…766cb6`가 계획과 일치한다. 통과. |
| 3. 재검토 이유 | 계획을 바꾼 실제 증거가 기록되어 있는가? | Stylo cascade가 reversed source도 같은 typed AST로 정규화한 관측을 근거로 적었다. 통과. |
| 4. source/AST 구분 | author order를 AST 경계에서 보존한다고 잘못 약속하는가? | 두 표현이 같은 canonical AST로 바뀌며 source order로 거부하지 않는다고 명시한다. 통과. |
| 5. 계산식 allowlist | 정규화 수용으로 arbitrary math까지 허용되는가? | canonical two-term AST와 finite nonnegative coefficient만 허용한다. 통과. |
| 6. direct layout boundary | 직접 `LayoutInput`에서 noncanonical term order가 열리는가? | direct typed AST 경계는 canonical order를 별도로 검증하고 다른 shape를 거부한다. 통과. |
| 7. source alias denominator | reversed alias를 새 geometry 축으로 중복 계산하는가? | 6 기본 geometry + 동등 alias 1로 구분하고 geometry 동일성을 확인한다. 통과. |
| 8. Chrome case 분모 | Chrome oracle 8개에 floor가 중복 누락되는가? | 6 base + alias 1 + floor 1로 합계 8이 맞는다. 통과. |
| 9. cyclic column | cyclic column 21px와 definite 16px를 혼동하는가? | 각각 다른 basis와 expected frame으로 둔다. 통과. |
| 10. cyclic row | row-axis percentage 결과를 열 결과로 추정하는가? | 독립 cyclic-row 18px scene을 유지한다. 통과. |
| 11. definite small basis | 1px cap과 zero/negative cap 사이 경계가 빠졌는가? | 10px basis의 1px·0px 결과와 negative result를 따로 둔다. 통과. |
| 12. negative result | 계산된 negative cap을 CSS parse error로 바꾸는가? | 유한 negative result는 Grid fit-content에서 0px used cap으로 둔다. 통과. |
| 13. clamp locality | signed margin 등 공통 CSS math가 영향을 받는가? | 공통 resolver는 clamp하지 않고 Grid sizing 경계에만 하한을 둔다. 통과. |
| 14. fixed minimum | 16px cap 아래로 item min contribution이 잘릴 수 있는가? | 50px minimum floor와 다음 track x=50px 회귀를 별도 유지한다. 통과. |
| 15. prior `% + px` | 새 Negate path가 merged sum profile을 바꾸는가? | 기존 `% + px` four-scene regression을 유지한다. 통과. |
| 16. cascade invalidation | 이전 style revision의 AST가 새 revision에 섞이는가? | cascade update 중 canonical AST와 revision 분리를 검사하도록 계획한다. 통과. |
| 17. owner/property gate | canonical AST가 잘못된 node/property/axis를 통과하는가? | projection과 direct LayoutInput에서 owner·property·axis를 모두 검사한다. 통과. |
| 18. malformed neighbor | extra term·nested math·다른 function이 허용되는가? | rejection matrix에서 fail-closed하고 alias만 허용한다. 통과. |
| 19. finite arithmetic | overflow/NaN이 Ready 또는 stale snapshot을 게시하는가? | nonfinite 결과 무게시와 valid recovery를 요구한다. 통과. |
| 20. RuntimeSession success | 성공 count가 6과 7 사이에서 혼동되는가? | 7 accepted input = 6 geometry + 1 same-geometry source alias라고 정의한다. 통과. |
| 21. error recovery | 다른 AST 거부 후 같은 세션에서 다시 성공하는가? | invalid neighbor rejection 뒤 valid revision을 요구한다. 통과. |
| 22. Android scope | AVD 결과를 전체 Android 지원으로 확대 해석하는가? | app-owned 7 inputs와 invalid case만 요구하고 hardware GPU 미측정을 분리한다. 통과. |
| 23. iOS scope | simulator 결과를 compositor pixel parity로 확대하는가? | route marker/frame/revision만 증거로 삼고 pixel·실기기는 미측정이다. 통과. |
| 24. fixture artifact | app fixture가 제품 기본 artifact에 포함될 수 있는가? | #1396 opt-in feature 경계를 그대로 확인하도록 한다. 통과. |
| 25. Chrome oracle provenance | Chrome result가 version 또는 fixture drift로 재현 불가한가? | binary/version/environment/fixture/JSON/screenshot hash를 보존한다. 통과. |
| 26. Stylo provenance | AST 관측이 소스 경로나 lock version에 연결되는가? | 0.22.0 code path와 source hash를 관측 문서에 적었다. 통과. |
| 27. 관측 재현 | 기록된 AST가 test assertion 실패를 제품 실패로 오해하게 하는가? | 실패 원인이 reversed AST가 달라야 한다는 probe assertion임을 분명히 쓴다. 통과. |
| 28. 공식 상태 | 계획 수정이 `78/214` 또는 contract version을 올리는가? | 완료 수와 contract `0.1.0`을 그대로 둔다. 통과. |
| 29. 문서 일관성 | STATUS·CSS compatibility·0059·parent plan·roadmap이 같은 scope를 말하는가? | 모두 canonical AST alias 지원과 product 미구현 상태를 반영한다. 통과. |
| 30. 배포·비공개 정보 | GitHub Pages 배포 또는 Tailnet 주소 노출이 생기는가? | Pages 실행과 private endpoint를 변경 파일·PR 본문에 넣지 않는다. 통과. |

## 판정

이 PR은 Stylo의 실제 canonicalization 결과에 맞춰 merged plan의 source-syntax 경계를 수정한다. 기존 20관점 계획 검토는 다른 hash에 대한 기록으로 남기고, 새 hash에 대해 pass02 20관점을 별도로 완료했다. 이 문서는 계획 변경 diff만 검토하며 기능 실행이나 구현 완료를 뜻하지 않는다.
