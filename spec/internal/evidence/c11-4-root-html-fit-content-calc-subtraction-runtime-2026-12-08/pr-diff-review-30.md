# C11.4 제한 `fit-content(calc(% - px))` PR 변경 검토

- 검토 기준: base `8569ff04af3418614ce759fb98bce9519298f1b7`, 후보 index diff SHA-256 `e2d91e98ff6689a453ee884b421f4f5139b4fb69a4ba3e0f4b27391b56ff32fe`
- 구현 source tree SHA-256: `32a2bb1b7bc28355b49110052fe7cf8168c5ddc97543ba16421a7f1b5cef6605`
- 계획 SHA-256: `59cfe43f712a632dc1772f44ed6a02c6c4f88b939b9c9506bc0ae4953878614d`
- 검토 범위: 현재 index의 단일 C11.4 제한 slice 코드, 테스트, 계획·명세·상태, 비교 모델 및 실행 근거. 본 검토 파일은 대상 diff hash를 계산한 뒤 추가했다.

| # | 독립 실패 관점 | 검토 결과와 근거 |
|---:|---|---|
| 1 | 이 diff가 전체 CSS Grid 지원으로 잘못 넓어지는가? | 제한된 `fit-content(calc(% - px))` typed AST와 고정 장면만 허용하며, 계획·CSS 상태표는 C11.4/C11 완료를 선언하지 않는다. 통과. |
| 2 | `calc()` 안에 세 항 이상 또는 중첩 수식이 들어오는가? | 정확히 두 항인 canonical `Sum(Percentage, Negate(LengthPx))`만 수용한다. 추가·중첩 항은 AST 판정 테스트와 layout 입력 경계에서 거부한다. 통과. |
| 3 | 빼기 연산이 양의 덧셈으로 혼동되는가? | 직접 `Negate(LengthPx)` 형태를 별도 판정하고 기존 양수 `% + px` 판정은 유지한다. 두 profile을 혼동하지 않는다. 통과. |
| 4 | Stylo가 operand를 정규화한 반대 표기를 잃거나 거부하는가? | `calc(-4px + 50%)`의 canonical AST와 `calc(50% - 4px)`를 cascade/runtime test에서 대조한다. 통과. |
| 5 | 임의 operand 순서가 layout 경계까지 허용되는가? | layout 수신 경계도 비율 항 다음의 `Negate(LengthPx)`만 허용해, 정규화되지 않은 반대 순서가 직접 주입되어도 거부한다. 통과. |
| 6 | 음수 px 크기나 이중 부정이 허용되는가? | 부정 대상은 유한한 비음수 px만 받고, 이중 `Negate`는 지원 AST가 아니며 명시적 거부 사례가 있다. 통과. |
| 7 | 음수 percentage 계수가 허용되는가? | 계수 양수 조건을 유지하고 zero를 포함한 finite nonnegative만 인정한다. 경계 테스트가 있다. 통과. |
| 8 | `NaN`·무한대가 수식 경계에 유입되는가? | 각 계수를 `is_finite`와 비음수 조건으로 거른다. infinity 거부 테스트를 확인했다. 통과. |
| 9 | calc ID가 다른 노드나 축의 수식과 결합되는가? | `NodeId`와 `GridTemplateColumns/Rows` 속성 바인딩을 각각 확인하고 불일치면 실패한다. 통과. |
| 10 | 누락된 calc ID가 0 또는 빈 수식으로 오인되는가? | lookup 실패는 `MissingCssMath`로 종료한다. fallback 값으로 계속 계산하지 않는다. 통과. |
| 11 | 음수로 해석된 cap이 음수 track/frame을 만드는가? | used cap의 하한을 0으로 제한하고 zero·음수 resolved cap Chrome oracle 및 layout 결과를 보존한다. 통과. |
| 12 | resolved zero cap에서 item/content frame이 음수 또는 비정상인가? | zero cap scene은 0-width item과 양의 크기 content를 각각 검사한다. 통과. |
| 13 | cyclic column percentage가 잘못된 basis로 계산되는가? | 고정 cyclic-column 장면의 Chrome track/frame과 RuntimeSession AST·frame을 대조한다. 통과. |
| 14 | cyclic row percentage가 column과 같은 축으로 계산되는가? | 별도의 cyclic-row 장면에서 row track 18px와 item/root frame을 확인한다. 통과. |
| 15 | definite basis가 없는데 확정 수치로 처리되는가? | cyclic과 definite 장면을 분리한다. 작은 definite basis에서 1px cap scene을 별도로 검사한다. 통과. |
| 16 | 반대 축의 아무 고정 크기나 광범위하게 허용되는가? | 고정 opposite-axis track은 정확한 20px scene만 허용한다. 37px 및 다른 크기 직접 입력은 거부하는 단위 테스트가 있다. 통과. |
| 17 | minimum contribution이 fit-content cap에서 잘려야 한다고 잘못 가정하는가? | 50px minimum floor와 16px cap을 분리한 oracle/runtime 회귀에서 첫 track 50px 및 뒤 track 시작점 50px를 검사한다. 통과. |
| 18 | 여러 calc track·자동 반복·추가 track이 제한 profile을 우회하는가? | 단일 calc track shape와 repeat/areas/line-name 경계를 검사한다. 다중·미지원 topology는 admission되지 않는다. 통과. |
| 19 | 임의 DOM 깊이·형제·텍스트 입력이 제한 fixture로 처리되는가? | root/item/content의 고정 topology와 text/style 조건을 검증한다. 일반 DOM 지원을 주장하지 않는다. 통과. |
| 20 | 수식이 columns property에서 rows로 잘못 연결되는가? | Projection test는 `LayoutCssMathProperty`와 calc id를 확인하고 행·열 장면을 모두 둔다. 통과. |
| 21 | Style→layout 변환에서 canonical 수식이 손실되는가? | typed AST와 `RootHtmlFitContentV1` placement mode를 projection test에서 함께 단언한다. 통과. |
| 22 | layout 완료 frame이 실제 render snapshot과 달라지는가? | 7 scene마다 root/item/content geometry와 색상에 대응하는 render frame을 비교한다. 통과. |
| 23 | 잘못된 revision이 성공 상태를 게시하는가? | 같은 RuntimeSession에서 다중 track 입력을 거부하고 실패 revision이 완료 상태를 만들지 않는 검사를 둔다. 실행 로그에 revision 경계가 기록된다. 통과. |
| 24 | 실패 뒤 세션 재생성이 결과를 숨기는가? | 같은 RuntimeSession에서 revision `1 → invalid 2 → recovery 3`을 확인한다. 새 세션으로 바꾸지 않는다. 통과. |
| 25 | fixture 진입점이 기본 runtime/API로 노출되는가? | Rust fixture 모듈과 연결 함수가 opt-in feature 아래 있고 fixture 전용 symbol/string positive·negative scan이 evidence에 있다. 통과. |
| 26 | Android UI가 실패 로그를 성공으로 판정하는가? | adapter는 status, fixture marker, `scenes=7`, same-session marker를 함께 요구한다. API 37 ARM64 AVD log/screen을 첨부했다. 통과. |
| 27 | iOS UI가 Android와 다른 scene 수나 성공 조건을 쓰는가? | iOS 경로도 같은 7 scene·revision recovery marker를 요구하고 Simulator 실행 로그/화면을 남겼다. 통과. |
| 28 | 긴 iOS 결과 로그가 잘려 잘못 성공 처리되는가? | 로그를 600-character 단위로 나누고 각 part 번호를 남겨 전체 출력 재구성 근거를 보존한다. 통과. |
| 29 | 비교 브라우저·oracle 범위가 제품 적합성으로 과장되는가? | 고정 Chrome `158.0.8127.108`의 8 oracle case와 제품 7 scene을 구분하고 보조 HeadlessChrome ceiling 관측도 pinned oracle로 세지 않는다. 통과. |
| 30 | 문서·배포 상태가 검증 범위를 넘어서는가? | 공식 `78/214`, contract `0.1.0`, 미완료 C11.4/C11을 유지한다. WPT, 실기기, hardware GPU, surface pixel parity, Release 및 CI 미검증을 표시하며 Tailnet 해시·브라우저 경로 evidence를 연결한다. 통과. |

## 판정

현재 고정된 제한 profile에서 blocker는 찾지 못했다. 위 판정은 명시된 AST, 고정 scene, Debug/opt-in 앱 경로에 한정한다. 전체 CSS Grid·WPT·임의 DOM·실기기·hardware GPU·surface pixel parity·Release·CI 완료 판정으로 넓히지 않는다. 기능 변경 파일은 계획·구현/runtime 20관점 기록과 별도로 확인했다.
