# C11.4 `fit-content(calc())` 계획 PR diff 적대적 검토 · pass01

- 비교 기준: `origin/main` `48e0c2830ad97a17568d13107ef017d1a6f5dfcb`
- 검토 변경: 계획 후보, plan review, Chrome 기준/원시 수집, 고정 fixture, 공식 상태·로드맵 동기화
- 계획 SHA-256: `48a8467a23f8e7aca736047406611df3ffac60b48d4530f32ac1a117e0fe2ad7`
- 이 검토는 문서/fixture PR diff를 대상으로 한다. 제품 runtime 통과, CI, WPT, PR 병합을 뜻하지 않는다.

| # | 실패 관점 | 공격 질문 | 판정 |
| ---: | --- | --- | --- |
| 1 | 변경 범위 혼입 | PR에 현재 미병합 Rust spike나 C11/R11 임시 파일이 들어가는가? | 통과. staged diff는 계획·기준 fixture/Chrome 관찰·상태 문서와 이 검토 파일까지 10개 경로이며 제품 코드 spike는 없다. |
| 2 | 병합 기준 | diff base가 실제 최신 main인가? | 통과. origin/main은 PR #1394 merge SHA `48e0c283`이고 branch의 이전 feature 트리는 그와 동일했다. |
| 3 | #1394 기록 | 완료 시각·SHA·matrix 숫자를 잘못 옮겼는가? | 통과. plan index·STATUS·roadmap은 동일한 merge commit·시각과 보수적 검증 설명을 사용한다. |
| 4 | 공식 집계 | 제한 slice를 전체 CSS 완료 수로 더하는가? | 통과. `78/214`와 C11.4/C11 미완료를 유지한다. |
| 5 | 계약 버전 | 내부 계약을 구현계획만으로 올리는가? | 통과. `0.1.0` 유지가 명시돼 있다. |
| 6 | 과거 계획 링크 | #1394 계획에서 저장소에 없는 pass02 문서를 계속 가리키는가? | 통과. 병합된 pass03 계획 검토 링크로 교정했다. |
| 7 | 새 계획 URL | RSPress가 계획 문서와 새 review Markdown 경로를 제공할 수 있는가? | 통과. 두 파일은 `plan/` 아래 있고 roadmap은 해당 경로를 연결한다. |
| 8 | 계획/STATUS 정합성 | 계획이 후보인데 STATUS가 구현 완료로 표시하는가? | 통과. STATUS는 다음 계획 후보로 기록하고 로컬 spike 17/17과 main 제품 근거를 구분한다. |
| 9 | 로드맵 상태 | 진행 카드가 아직 후보인 작업을 완료처럼 표시하는가? | 통과. 병합된 #1394와 다음 계획 PR을 분리하고 local RuntimeSession 실행이 미병합 source spike에 속한다고 밝힌다. |
| 10 | Chrome 실행 파일 | 서로 다른 Chrome을 oracle로 혼합하는가? | 통과. 실행 파일 경로·버전·SHA-256이 Chrome 기준 문서에 고정돼 있다. |
| 11 | 브라우저 조건 | viewport/DPR/UA가 결과에 영향을 주는데 생략했는가? | 통과. Chrome capture와 기준 문서에 viewport, DPR, UA Client Hints가 기록돼 있다. |
| 12 | fixture identity | 수집 JSON과 제출 HTML 입력이 달라질 수 있는가? | 통과. 계획·JSON·참조 문서의 fixture SHA가 저장 fixture SHA와 일치한다. |
| 13 | geometry key | scene 이름이나 frame tuple 순서를 오해할 수 있는가? | 통과. 네 장면 ID와 `[x,y,width,height]`가 raw capture 및 기준 표에 들어 있다. |
| 14 | 독립 oracle 경계 | Chrome DOM 관찰을 Spinon의 성공으로 오인하는가? | 통과. README/계획에서 DOM geometry만이며 product runtime 결과가 아니라고 분리한다. |
| 15 | 과도한 CSS 주장 | 네 scene을 전체 `fit-content(calc())` 지원으로 넓히는가? | 통과. 양수 두-term profile와 Root HTML track shape를 제한한다. |
| 16 | AST 부호 | 음수·중첩·비유한 계산식이 지원 범위에 몰래 포함되는가? | 통과. 비음수 직접 항만 허용하고 다른 AST는 거부하도록 계획에 썼다. |
| 17 | cyclic vs definite | definite control 결과가 cyclic case의 성공으로 대체되는가? | 통과. column/row cyclic과 definite/small-cap 장면을 각각 보존한다. |
| 18 | auto row 변형 | projection 편의를 위해 auto row를 고정 row로 바꿀 수 있는가? | 통과. cyclic column에서 `rows:auto`를 유지한다. |
| 19 | item contribution | 고정 item size가 automatic minimum/stretch 동작을 우회하는가? | 통과. item auto size·zero minimum과 fixed-size child contribution을 구분한다. |
| 20 | child scope | 추가 자식/box edge가 의도하지 않게 admission에 들어오는가? | 통과. 한 개 직접 child와 unsupported neighbor를 plan에 고정한다. |
| 21 | alignment scope | start 예외가 일반 Grid나 item alignment에 퍼지는가? | 통과. 제한 container shape에서 두 container alignment의 start만 허용한다. |
| 22 | crate 경계 | projection과 direct LayoutInput 중 한쪽 validation을 빼먹는가? | 통과. computed/layout AST와 public layout input의 독립 검사를 요구한다. |
| 23 | revision 일관성 | 이전 style/layout/render revision이 새 scene에 섞여도 통과하는가? | 통과. key와 frame/typed track을 한 요청에 결합해 검사한다. |
| 24 | rejection/recovery | 오류 후 다음 유효 입력이 같은 session에서 회복하지 못하는가? | 통과. 실패 revision을 Ready로 게시하지 않고 same-session 회복을 요구한다. |
| 25 | 테스트 등록 | 로컬 WIP test를 main의 테스트로 오인할 수 있는가? | 통과. local pass04의 RuntimeSession 1/1·focused 17/17 결과를 공개하되 테스트 파일이 main에 없으므로 feature PR에서 등록·재실행하도록 명시한다. |
| 26 | fixture artifact | 테스트 payload가 release artifact에 포함되는가? | 통과. 전용 opt-in fixture-test feature 및 default/positive-control artifact 비교를 요구한다. |
| 27 | Android 증거 | AVD 결과를 physical GPU/기기 성공으로 부르는가? | 통과. API 37 ARM64 AVD/backend 기록으로 한정하고 hardware claim을 금지한다. |
| 28 | iOS 증거 | Simulator smoke를 Metal pixel readback으로 확대하는가? | 통과. iOS Simulator는 layout/runtime marker 범위이며 surface pixel parity가 아님을 기록한다. |
| 29 | PR/배포 경계 | 계획 PR에서 GitHub Pages를 자동 배포하거나 계획과 코드를 한 PR에 섞는가? | 통과. 계획 PR 선행, feature-only 후속 PR, Tailnet 미리보기만 허용하고 Pages 배포를 금지한다. |
| 30 | 검토 기록 정확성 | 이 diff review가 계획/runtime 검토를 대신하거나 CI 결과를 지어내는가? | 통과. 계획 20 review는 별도 링크되고 문서는 테스트·CI·merge 미실행을 명시한다. |

## 판정

검토한 staged diff는 계획 확정과 공식 문서 동기화에 한정된다. 구현 source spike와 실행 요약은 포함하지 않는다. 문서 사이트 빌드 및 PR 후 Tailnet 확인은 별도 실행 결과로만 기록한다.
