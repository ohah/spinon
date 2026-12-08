# C11.4 Root HTML `minmax(calc())` 계획 적대 검토 pass03

**검토 대상:** [구현 계획](./c11-4-root-html-minmax-calc-minimum-runtime.md)
**검토 시점 계획 SHA-256:** `015947662f734a86ce7d7677ef17a5d1d4660fc55a6438dd1d14818f8504a640`
**검토 범위:** 모바일 실행 로그와 scene별 recovery 출력의 증거 범위를 구분한 수정 계획. 구현 검토나 PR diff 승인 판정은 아니다.

| # | 공격 관점과 실패 반례 | 계획의 방어와 판정 |
| --- | --- | --- |
| 1 | opt-in 화면 route를 제품 기본 화면이라고 오해해 fixture 지원이 기본 APK에 포함됐다고 주장할 수 있다. | route와 positive control을 `fixture-test` opt-in으로 명시하고 기본 artifact의 route/asset 제외를 별도 관문으로 둔다. **PASS** |
| 2 | 화면 route가 실제 Root HTML/CSS 런타임 대신 정적 도형 fixture를 띄워도 통과할 수 있다. | 동일 HTML asset을 C0410 Root HTML→Style/Layout→Taffy→WGPU 경로에 넣고 asset SHA, layout, draw/present를 함께 검사한다. **PASS** |
| 3 | `void 0` JavaScript만 실행하면서 일반 앱 JS/DOM 반영까지 동작한다고 주장할 수 있다. | 검증 범위를 네 Root HTML scene 렌더에 한정하고 새 공개 JavaScript API나 사용자 앱 JS 지원을 추가하지 않는다. **PASS** |
| 4 | 기존 Style/Layout helper 결과만으로 기본 parsed Root HTML 지원이라고 넓힐 수 있다. | 기본 `RuntimeSession` Root HTML 테스트를 기능 판정 기준으로 고정하고 helper 출력은 대체하지 않는다. **PASS** |
| 5 | calc 항의 순서 변화가 무심코 허용되어 다른 AST까지 들어올 수 있다. | `Sum` 두 항의 정확한 타입·값·개수와 허용하는 두 배열 순서를 고정한다. **PASS** |
| 6 | 근삿값, NaN, infinity, 음수, 중첩식, 추가 항이 같은 수치 결과만으로 허용될 수 있다. | 입력 profile에서 해당 변형을 거부하고 관련 typed AST negative cases를 검증한다. **PASS** |
| 7 | 다른 Grid node 또는 반대 축의 `LayoutCalcId`가 값만 같아도 재사용될 수 있다. | CSS math owner, property, axis를 node와 함께 검사하고 mismatch는 fail-closed한다. **PASS** |
| 8 | calc가 minimum 대신 maximum에 오거나 `max-content` 외의 최대 함수와 결합될 수 있다. | minimum 위치와 `max-content` maximum을 exact profile로 제한하며 calc maximum을 거부한다. **PASS** |
| 9 | 단일 track 규칙을 여러 explicit/implicit track이나 auto-repeat으로 확장할 수 있다. | 각 축의 track count와 topology를 제한하고 auto-repeat, named line, template area 등을 거부한다. **PASS** |
| 10 | `max-content` 기여가 10px보다 크거나 텍스트/font/image contribution이 결과를 바꿀 수 있다. | fixed 10×10 payload만 쓰고 text, font, image contribution을 제외한다. 기대값은 이 payload에서 독립 산출한다. **PASS** |
| 11 | max-content가 minimum보다 작은 경우 maximum을 그대로 써서 10px로 잘못 낮출 수 있다. | §7.2.1 floor 기대와 final used track을 분리해 열 24px·행 22px를 직접 비교한다. **PASS** |
| 12 | definite control scene을 cyclic sizing 증거로 착각할 수 있다. | cyclic 열/행과 definite 열/행을 별도 scene으로 검사하고 control을 알고리즘 내부 단계의 증거로 보지 않는다. **PASS** |
| 13 | item frame만 24px/22px여도 used track 자체는 10px인 구현을 통과시킬 수 있다. | root, item, payload frame과 각 축 final used track list를 각각 검증한다. **PASS** |
| 14 | geometry 허용오차가 scene 간 누적되어 잘못된 결과를 숨길 수 있다. | CSS frame 값에 ±0.02px 기준을 적용하고 used track string/count에는 exact 조건을 별도로 둔다. **PASS** |
| 15 | `fixture_phase=None`을 일반 cyclic minmax sizing 실패로 해석하거나 내부 pass 순서를 입증했다고 주장할 수 있다. | 일반 Grid trace가 전체 phase sequence를 노출하지 않는다고 명시하고 final used track 결과만 주장한다. **PASS** |
| 16 | 화면 로그의 `boxes=14`를 typed track·각 node 좌표까지 관측했다고 과장할 수 있다. | 화면 route는 asset/layout/root frame/draw marker로 한정한다. 개별 track/frame은 RuntimeSession 테스트와 별도 recovery report에서 확인한다. **PASS** |
| 17 | 별도 recovery route의 출력이 화면 route와 같은 실행이었다고 혼합될 수 있다. | 계획은 recovery route가 FFI RuntimeSession 검사임을 분리하고 화면 route의 track 출력으로 간주하지 않는다. **PASS** |
| 18 | Android emulator의 ANGLE/SwiftShader 또는 iOS Simulator Metal 캡처를 hardware GPU, raw surface 또는 pixel parity 증거라고 부를 수 있다. | AVD/software renderer와 Simulator를 명시하며 실기기, drawable readback, compositor 이후 parity를 제외한다. **PASS** |
| 19 | Debug fixture 제외 결과를 Release APK/IPA에도 일반화할 수 있다. | Debug artifact 경계 검사로만 말하고 Release 산출물 검사는 미실행으로 남긴다. **PASS** |
| 20 | 네 장면과 focused tests만으로 WPT, 일반 CSS Grid 또는 C11.4/C11 완료를 선언할 수 있다. | 공식 `78/214`, contract `0.1.0`, C11.4/C11 미완료를 유지하고 전체 WPT/문법 적합성 주장을 금지한다. **PASS** |

## 판정

계획을 서로 다른 20개 실패 관점으로 대조했다. route의 실행 범위, recovery 출력의 소유 경계, 개별 scene 수치의 출처, simulator 한계가 각각 구분된다. 이 판정은 계획의 범위와 검증 계약이 서로 모순되지 않는다는 뜻이며, 구현·PR 준비·상위 CSS 완료 승인은 아니다.
