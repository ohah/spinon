# C11.4 `minmax(calc(), max-content)` 구현 검토 pass02

**검토 대상 계획 SHA-256:** `015947662f734a86ce7d7677ef17a5d1d4660fc55a6438dd1d14818f8504a640`<br>
**검토 대상 Android fixture adapter SHA-256:** `1c8287004fe42b3f10ad08c37e35f662de73c408674b610db1cf3797710179f6`<br>
**기준 commit:** `e371e083de8a12d6e2cabf89b660a11ea48c858b`

| # | 실패 관점 | 확인 결과 |
| --- | --- | --- |
| 1 | Calc 식이 수치만 같으면 다른 AST도 허용할 수 있다. | `Sum` 두 항과 정확한 percentage·px 값만 허용하며 projection 테스트에서 추가 항·중첩식을 거부한다. **PASS** |
| 2 | 행/열 축이 뒤바뀐 CSS math owner가 다른 축의 값을 재사용할 수 있다. | node·property·axis owner를 확인하고 열·행 mismatch 회귀가 있다. **PASS** |
| 3 | `max-content` 이외의 maximum 또는 Calc maximum도 진입할 수 있다. | scene shape와 track validator가 Calc minimum + `max-content` 조합만 허용한다. **PASS** |
| 4 | auto-repeat·implicit track·line name·template area가 제한 검사를 우회할 수 있다. | container topology 검사와 profile negative tests가 해당 입력을 거부한다. **PASS** |
| 5 | 등록되지 않은 calc id 또는 다른 Grid node의 id를 받아들일 수 있다. | CSS math index 누락과 owner mismatch를 구분해 오류 처리하고 회귀 입력을 확인했다. **PASS** |
| 6 | NaN·무한대·음수·상수 변형이 layout 산술까지 전파될 수 있다. | projection 및 layout 검사가 finite 값과 exact 상수를 요구한다. **PASS** |
| 7 | Root HTML 이외의 내부 adapter만 성공해 기본 runtime 경로를 가장할 수 있다. | RuntimeSession 테스트가 실제 고정 HTML을 파싱하는 생성 경로를 사용한다. **PASS** |
| 8 | `minmax()` 입력에 대한 임시 frame 대입 또는 GPU overlay가 정상 layout처럼 보일 수 있다. | 결과는 Taffy Grid layout의 used track과 DOM frame에서 검사하며 별도 overlay 계산은 없다. **PASS** |
| 9 | `min-width/height:auto` 또는 item intrinsic contribution이 overflow geometry를 바꿀 수 있다. | item minimum을 0으로 고정하고 min/max-content contribution을 10px로 검사한다. **PASS** |
| 10 | root·item·payload 중 한 단계의 frame만 맞아도 테스트가 통과할 수 있다. | 네 장면에서 세 frame과 양 축 used track·explicit/implicit count를 별도로 검사한다. **PASS** |
| 11 | definite control만 맞고 cyclic 장면이 틀려도 결과가 섞일 수 있다. | cyclic 열·행과 definite 열·행 네 장면의 결과를 각각 비교한다. **PASS** |
| 12 | 실패 revision이 직전 성공 snapshot을 새 결과처럼 재게시할 수 있다. | 같은 RuntimeSession의 성공→invalid 거부→새 revision 복구에서 revision 및 결과를 대조한다. **PASS** |
| 13 | recovery report 문자열이 Logcat chunk 경계에서 누락되거나 중복될 수 있다. | PR diff 검토에서 surrogate pair 경계 누락을 찾아 chunk 시작을 실제 직전 끝에 연결했다. 599/600 UTF-16 경계의 보충 문자 포함 보고서가 4개 chunk에서 원문과 동일하게 재구성되는 host harness를 실행했다. **PASS** |
| 14 | Android 로그 chunk의 최대 길이 또는 `part/count` 순서가 깨질 수 있다. | 모든 chunk가 최대 600 UTF-16 code unit이고 순서대로 번호를 매기도록 계산한다. **PASS** |
| 15 | Android fixture asset이 기준 HTML과 달라도 route marker만으로 성공할 수 있다. | 앱 로그의 byte 수·SHA-256이 고정 fixture와 일치해야 한다. **PASS** |
| 16 | 화면 route와 별도 FFI recovery route가 한 번에 실행된 것처럼 설명될 수 있다. | cold launch 인자와 화면·recovery 로그를 별도 보관하고 서로의 관측값으로 대체하지 않는다. **PASS** |
| 17 | 앱 화면의 `boxes=14`를 개별 typed track 검증으로 과장할 수 있다. | 화면 로그는 layout-ready/draw-present만 증명하고 typed track은 RuntimeSession report/test에 한정한다. **PASS** |
| 18 | 기본 artifact가 opt-in fixture asset·route·DEX marker를 포함할 수 있다. | Android/iOS 기본 및 positive-control Debug 산출물을 별도로 확인했다. Release 산출물은 주장하지 않는다. **PASS** |
| 19 | Simulator 렌더 로그가 hardware GPU 또는 실제 surface pixel parity 근거로 읽힐 수 있다. | Android는 SwiftShader AVD, iOS는 Simulator Metal이며 raw surface readback·실기기는 미검증으로 표시한다. **PARTIAL** |
| 20 | final used track 일치가 Taffy의 내부 cyclic intrinsic→final phase 순서 증명으로 확대될 수 있다. | 현재 trace는 final 결과를 보여주지만 전체 내부 호출 이력은 노출하지 않아 미확정으로 남긴다. **PARTIAL** |

## 판정

20개 관점에서 **18 PASS, 2 PARTIAL, 0 BLOCKER**다. pass01 뒤 PR diff 검토에서 발견한 Android 로그의 surrogate pair 문자 누락을 수정했고, 고정 경계 host harness로 원문 복구와 chunk 길이를 확인했다. PARTIAL 두 항목은 Taffy 내부 phase 관측과 Simulator/hardware·pixel 검증 범위다. 이 후보는 고정 네 scene만 다루며 C11.4/C11 또는 일반 CSS Grid의 완료를 뜻하지 않는다.
