# `% - px` 계획 PR 변경 검토

**기준 커밋:** `7712e4a99d7e9701c7b252a1b0596fc67b3a7109` (`origin/main`)
**검토 범위:** 계획, 계획 검토, Chrome 사전 비교 근거, 상태 대장·CSS 범위·내부 계약·공개 로드맵 동기화. 기능 코드는 포함되지 않는다.

| 관점 | 검증 질문 | 판정 |
|---|---|---|
| 1. 변경 범위 | 이 PR이 계획 단계인데 런타임 기능을 완료로 표시하는가? | 계획과 문서만 다룬다. 구현은 별도 PR로 남겨 통과. |
| 2. 계획 검토 연결 | 계획이 20개 검토 기록과 정확히 연결되는가? | 계획이 최신 검토 파일을 링크하고 검토 파일에 대상 SHA-256이 기록되어 통과. |
| 3. 계획 hash | 검토 대상 hash가 현재 계획과 일치하는가? | 대상 계획 SHA-256을 재계산해 `25d5d76e…a229bc5`와 일치함을 확인해 통과. |
| 4. 계획 결함 수정 | 서로 다른 oracle와 제품 case의 수가 모순되는가? | Chrome 8개 oracle, 제품 geometry 6개, reversed syntax rejection 1개, minimum-floor 회귀 1개로 분리해 통과. |
| 5. 경로 일관성 | 계획 링크가 실제 파일을 가리키는가? | 계획·검토·사전 비교 파일이 모두 존재하는 경로로 연결되어 통과. |
| 6. 계획 범위 | `% - px`가 전체 CSS `calc()` 지원으로 읽힐 수 있는가? | 허용 AST를 direct ordered sum 하나로 제한하고 다른 AST 거부를 기록해 통과. |
| 7. 동등 입력 경계 | `-px + %`의 거부가 Chrome 미지원처럼 오해되는가? | Chrome에서는 유효함을 oracle에 기록하고 Spinon slice 경계로 거부한다고 분리해 통과. |
| 8. 지원 syntax | accepted AST의 자식 형태와 순서가 구체적인가? | `Sum(Percentage, Negate(LengthPx))` 직접 자식·순서를 명시해 통과. |
| 9. Stylo 확인 gate | 실제 parser AST 확인 전에 구현해도 된다고 쓰였는가? | cascade typed AST 관찰을 구현 시작 전 중단 조건으로 두어 통과. |
| 10. 양수 resolved cap | definite/cyclic 기준 장면에서 양수 cap을 검증하는가? | cyclic 두 축 및 40px·10px definite basis 장면의 독립 기대값으로 통과. |
| 11. 0 cap | 0 결과를 성공·Ready로 보는가? | Chrome 0px used track 장면을 유효 성공으로 분리해 통과. |
| 12. 음수 cap | 계산 결과 음수와 잘못된 CSS 입력을 혼동하는가? | 유한 음수 결과는 Grid used track에서 0px 성공이며 malformed AST는 별도 거부로 통과. |
| 13. 최소 기여 floor | 낮은 cap이 Grid item minimum을 자르는가? | 50px contribution이 16px cap을 넘는 독립 floor 회귀를 고정해 통과. |
| 14. 공통 산술 회귀 | Grid 이외 CSS의 signed 결과까지 clamp되는가? | 공통 resolver 변경을 금지하고 Grid fit-content 경계에만 0 하한을 적용해 통과. |
| 15. 축 분리 | row 결과를 column 결과에서 추정하는가? | cyclic row를 독립 fixture와 frame으로 비교해 통과. |
| 16. 입력 topology | 한 축·node·child만 허용하던 기존 profile이 넓어지는가? | 기존 owner·property·axis·topology 검사를 유지해 통과. |
| 17. invalid AST | extra term·곱셈·중첩 함수가 allowlist를 통과하는가? | 명시 rejection matrix와 두 경계의 재검증을 계획에 둬 통과. |
| 18. overflow 처리 | NaN·무한대·연산 overflow가 성공 snapshot에 게시되는가? | 결과 유한성, 오류 revision 무게시와 이후 valid recovery를 요구해 통과. |
| 19. 기존 `% + px` | 새 음수 항이 #1396의 양수 합을 손상시킬 수 있는가? | 기존 네 scene을 regression으로 유지해 통과. |
| 20. 오차 좌표 | viewport offset이 geometry 비교를 숨기거나 키우는가? | root-relative frame과 typed track을 비교하고 global offset을 제외해 통과. |
| 21. Chrome oracle 고정 | 브라우저·fixture가 바뀌어 결과를 재현할 수 없는가? | Chrome full version·binary hash·환경·fixture hash를 기록해 통과. |
| 22. 결과 원본 보존 | 표의 숫자를 독립 원본과 대조할 수 있는가? | JSON 원본과 screenshot을 연결하고 각각 SHA-256을 기록해 통과. |
| 23. fixture 의미 | browser screenshot을 Spinon 또는 모바일 동작 증거로 과장하는가? | README가 Chrome DOM 관측만 증명한다고 한계를 적어 통과. |
| 24. RuntimeSession 증거 | 계획 단계 문서가 미실행 runtime을 완료로 서술하는가? | 계획과 status 모두 구현 전·미실행임을 명시해 통과. |
| 25. 모바일 검증 분모 | Android/iOS 검증에서 거부 scene이나 recovery가 빠지는가? | 앱 route는 accepted six와 reversed rejection/recovery를 요구하며 floor는 독립 회귀로 분리해 통과. |
| 26. GPU·pixel 주장 | simulator smoke를 hardware GPU 또는 surface parity로 읽을 수 있는가? | 미측정 항목을 명시하고 완료 기준도 과장하지 않아 통과. |
| 27. artifact 경계 | fixture 경로가 기본 제품 빌드에 들어갈 수 있는가? | #1396의 opt-in fixture-test artifact 경계를 유지하도록 요구해 통과. |
| 28. 상태 집계 | 문서 수정만으로 공식 완료 수나 버전이 오르는가? | `78/214`, C11.4/C11 미완료, contract `0.1.0`을 유지해 통과. |
| 29. 공개 로드맵 | 로드맵이 계획 후보와 이미 병합된 #1396을 구별하는가? | #1396을 최근 병합 항목으로 기록하고 `% - px`는 구현 전 계획 후보로 표시해 통과. |
| 30. 배포·개인망 | PR이 GitHub Pages를 배포하거나 private Tailnet 주소를 공개하는가? | Pages 실행과 Tailnet URL을 PR 본문·추적 파일에 포함하지 않도록 범위를 제한해 통과. |

## 판정

계획 초안에서 발견한 scene count 혼용을 고친 뒤 변경 문서와 oracle 연결을 다시 확인했다. 수정 범위는 계획 후보를 더 구체화한 것이며 제품 기능을 구현하거나 공식 지원 수를 늘리지 않는다. 이 검토는 계획 자체의 20개 검토와 별도이며, 계획 PR의 최종 diff에 대해 수행했다.
