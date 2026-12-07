# C11.4 `fit-content(calc(% - px))` 구현·runtime 적대적 검토 pass01 · 20개

**검토 대상:** `feat/c11-4-root-html-fit-content-calc-subtraction` 현재 소스, fixture, Android/iOS opt-in 앱 결과와 기본 artifact scan
**기준 소스 tree SHA-256:** `32a2bb1b7bc28355b49110052fe7cf8168c5ddc97543ba16421a7f1b5cef6605`
**기준 HEAD:** `8569ff04af3418614ce759fb98bce9519298f1b7`
**비교 근거:** [Chrome 158 사전 비교](../c11-4-root-html-fit-content-calc-subtraction-precomparison-2026-12-08/README.md), [실행 evidence](./README.md), [상한 보조 관측](./resolver-cap-boundary/chrome-large-calc-observation.json)
**범위:** 계획 20관점과 별도의 구현·runtime 검토다. 전체 C11.4/CSS·WPT 적합성이나 실기기 GPU 검토는 아니다.

| # | 공격 관점과 반례 질문 | 판정 및 근거 |
|---:|---|---|
| 1 | 이 구현이 후보 slice를 일반 author CSS나 전체 Grid 지원으로 넓히는가? | 제한 유지. Cascade admission은 `RootHtmlTextPaintV1`의 기존 exact shape와 `fit-content(calc())` track에만 적용한다. 공개 상태는 `78/214`, C11.4/C11 미완료다. |
| 2 | 지원 입력을 CSS 원문 대신 실제 cascade AST로 판정하는가? | 통과. Stylo snapshot의 typed `Sum`만 사용하고 source 문자열 재파싱은 하지 않는다. |
| 3 | 두 author operand 순서가 같은 AST인데 하나를 잘못 거부하는가? | 통과. cascade test가 `calc(50% - 4px)`와 `calc(-4px + 50%)`를 각각 계산해 같은 canonical AST를 확인한다. RuntimeSession의 alias scene도 Chrome geometry와 일치한다. |
| 4 | nested `Negate`, 추가 항, 잘못된 부호·단위 또는 비유한 계수가 새 경로를 통과하는가? | 통과. style AST, projection/layout boundary에서 각각 정확한 AST 형태와 유한한 0 이상 계수를 확인하며 malformed regression이 있다. |
| 5 | 매우 큰 유한 계수가 Chromium의 layout ceiling과 다르게 처리될 가능성이 있는가? | 범위상 제한됨. 보조 HeadlessChrome 관측은 `3e38% - 4px`의 매우 큰 콘텐츠 track을 `33,554,428px`로 제한해 기존 resolver 상수와 맞았다. 이 표본은 기본 Chrome oracle나 Spinon 성공 장면으로 세지 않았다. Spinon accepted content child는 50px 고정이라 이 ceiling 자체가 used track이 되지 않는다. |
| 6 | cyclic percentage와 definite percentage basis를 혼동하거나 축 계산을 바꾸는가? | 통과. cyclic column, cyclic row, 40px·10px definite column을 별도 Chrome 비교·RuntimeSession scene으로 둔다. |
| 7 | row와 column 중 한 방향에만 owner/property binding이 유효한가? | 통과. projection이 Grid property를 기록하고 layout boundary가 node owner와 `grid-template-columns|rows` 일치를 재검증한다. |
| 8 | 둘 이상의 계산 track, 미관측 fixed opposite-axis 값, named line·repeat·area가 허용되는가? | 통과. Grid shape는 calc track 하나, 반대 축의 auto 또는 고정 20px profile로 제한되고 24px·37px 및 이웃 shape 거부가 있다. |
| 9 | grid item 또는 content child 구조가 복잡해 track geometry 비교를 속이는가? | 통과. 단일 direct item, 고정 크기 content child, 배치·positioning·text·스타일 제약을 layout boundary에서 검사한다. |
| 10 | negative cap을 공통 CSS math resolver에서 clamp해 signed 다른 속성을 바꾸는가? | 통과. 변경은 fit-content 후보와 Grid sizing 경계에 국한된다. 공통 resolver의 signed 속성 처리 코드는 바뀌지 않았다. |
| 11 | 0 또는 음수로 resolve된 cap을 invalid CSS로 거부하거나 음수 track으로 넘기는가? | 통과. `zero-cap`과 `negative-cap` 성공 장면의 used track은 0px이고 Chrome 158 oracle와 일치한다. |
| 12 | minimum contribution이 cap보다 클 때 새 path가 정상 Grid floor를 우회하는가? | 통과. Chrome 16px cap/50px contribution control은 독립 layout regression으로 두 track과 두 번째 시작 x=50px를 검사한다. |
| 13 | 기존 `% + px` 지원을 새 subtraction 허용 과정에서 깨뜨리는가? | 통과. 기존 `% + px` accepted expression path를 보존했고 subtraction projection은 별도 helper로 추가했다. focused regression이 통과했다. |
| 14 | CSS math ID 중복·잘못된 source owner 또는 축이 누락된 채 resolve되는가? | 통과. `validate_tracks`가 ID를 통해 연결된 값의 owner와 property를 검사하고, missing·mismatch 단위 회귀가 있다. |
| 15 | cascade, layout, render가 서로 다른 문서 revision의 상태를 섞는가? | 통과. 기본 RuntimeSession 테스트는 cascade/layout key 및 render snapshot의 generation, document, tree, style, environment revision을 비교한다. |
| 16 | 거부된 DOM 변경이 성공한 이전 revision을 새 결과처럼 보이게 하거나 복구를 막는가? | 통과. 같은 세션에서 revision `1 → 2` 거부 → `3` 복구를 검사하며 실패 revision을 Ready snapshot으로 공개하지 않고 복구 후 scene 결과가 원래 값과 같은지 확인한다. |
| 17 | 테스트가 계산 함수만 호출하고 parsed Root HTML 또는 기본 RuntimeSession 경로를 건너뛰는가? | 통과. seven-scene 검증은 고정 HTML fixture를 `new_runtime_gpu_with_root_html`에 넣고 computed track, DOM frame과 render snapshot을 함께 검사한다. |
| 18 | Android/iOS 결과가 단위 테스트 또는 화면 모형을 실제 V8 앱 경로로 과장하는가? | 구분됨. Android API 37 AVD와 iPhone 17 Pro/iOS 26.2 Simulator의 opt-in 앱 route는 같은 fixture를 실행했다. AVD는 가상 그래픽이며 iOS surface pixel readback과 실기기는 없다. |
| 19 | 검증용 FFI/앱 코드가 기본 artifact에 들어가거나 negative test가 빠지는가? | bounded scan 통과. Android 기본 Debug APK DEX/native와 iOS 기본 archive/app marker는 0건이고 opt-in positive control에는 route가 포함된다. Release/Store artifact는 검사하지 않았다. |
| 20 | 실패한 이전 실행이나 불완전 로그가 성공 요약에서 숨겨지거나 제품 결함으로 오인되는가? | 보존·분리됨. Android `pass01`의 stale `% + px` oracle 실패 로그와 캡처를 남기고 입력 오류로 분류했으며 `pass02` 성공을 별도 기록했다. iOS 로그 세 부분도 재조립 report와 함께 둔다. |

## 판정

이번 코드와 기록에서 이 제한 profile의 실행을 무효화하는 반례는 발견되지 않았다. 완료 전에는 PR diff 30관점 검토와 Tailnet 문서 동기화가 남아 있다. 이 판정은 primary Chrome geometry와 고정 fixture, Android AVD·iOS Simulator opt-in route, Debug artifact marker scan 범위에만 적용한다. `resolver-cap-boundary`는 보조 Chromium 관측이며 제품 장면, WPT 또는 exact pinned Chrome 비교가 아니다. 실기기, hardware GPU, surface pixel parity, Release artifact와 CI는 미검증이다.
