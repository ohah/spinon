# C11.4 `fit-content(calc())` 구현/runtime 적대적 검토

**기준 소스:** [source manifest](source-manifest.txt), base HEAD `46763dc90254c7d04aae50707822ad736bf1202a`

**검토 범위:** Cascade, projection, `spinon-layout`, RuntimeSession, Android/iOS fixture adapter, artifact boundary, 제한 범위 선언. 계획 검토 pass07과 별도이며, 계획 검토 표를 재사용하지 않았다.

| # | 독립 실패 관점 | 확인 결과와 근거 |
| ---: | --- | --- |
| 1 | Projection과 layout이 서로 다른 반대 축 track을 허용하는가 | 실제 불일치(24px·37px candidate 허용)를 발견해 projection도 정확히 20px만 받도록 수정했다. 양 축 거부 회귀는 [projection](projection-fixed-axis-admission.log), [layout](layout-fixed-axis-admission.log)에서 각각 1/1 통과했다. |
| 2 | `calc()`가 길이·백분율 외 항, 중첩 또는 부호를 통과하는가 | computed/layout AST predicate와 malformed·negative·non-finite·extra-term 테스트가 거부한다. style 1/1, layout suite 9/9 통과했다. |
| 3 | calc ID 누락·중복·다른 노드 소유·잘못된 축이 오인되는가 | layout binding 검사가 node와 columns/rows property를 확인한다. 누락·owner·axis 테스트가 포함된 layout 9/9 통과했다. |
| 4 | Cascade가 입력 식을 다른 typed AST로 바꾸거나 음수 계산을 유지하는가 | snapshot typed math helper와 Cascade 회귀가 직접 항 2개만 보존한다. cascade 1/1 통과했다. |
| 5 | 순환 column에서 `auto` row가 fixed row로 바뀌어 반례를 숨기는가 | intrinsic candidate는 정확히 calc column 1개 + `auto` row 1개만 받는다. RuntimeSession의 cyclic-column scene은 Chrome frame과 일치했다. |
| 6 | cyclic row와 definite-column mode가 서로 뒤바뀌는가 | row mode는 반대 축 20px column, column mode는 정해진 scene의 fixed rows만 전달한다. layout mode·typed track을 4-scene test에서 검사했다. |
| 7 | Root 크기나 fit-content basis가 다른 scene으로 새는가 | layout validator가 scene별 max-content/fixed dimension 조합을 확인하며 runtime은 네 저장 Chrome geometry를 모두 대조한다. |
| 8 | `align-content`/`justify-content`의 다른 typed alias가 우회 허용되는가 | projection의 제한 `start`와 layout typed `Position(Start, safety=None)` 검사를 각각 확인했고 정렬 경계 테스트가 layout 9/9에 포함된다. |
| 9 | Grid item의 크기·min size·order·self alignment가 track contribution을 바꾸는가 | auto size, zero minimum, order 0, auto self-alignment의 exact 조건과 잘못된 값 거부를 layout tests에서 확인했다. |
| 10 | content child의 추가 자식·text·min/max·aspect ratio가 contribution을 바꾸는가 | 단일 fixed-size child, empty descendants, auto min/max, no aspect ratio를 검증한다. direct LayoutInput tests가 layout 9/9 통과했다. |
| 11 | absolute/fixed positioning이나 inset이 geometry를 우회하는가 | root/item/content positioning 기본값 검사를 확인하고 positioned input negative control이 거부된다. |
| 12 | nested Grid metadata 또는 다른 부모의 child가 단일 scene처럼 받아들여지는가 | node index, direct-child 관계와 grid metadata 검사를 확인했다. 누락·unknown node 및 profile mismatch의 실패 경로가 테스트에 있다. |
| 13 | 익명 grid text/추가 item이 fixed child profile에 섞이는가 | item text와 root 직접 자식 수를 layout validator에서 제한한다. 네 fixture scene은 직접 item/content 구조만 사용한다. |
| 14 | named lines, auto-repeat, areas, dense/column flow가 calc 허용으로 함께 열리는가 | projection candidate가 repeat/line/area/flow metadata를 거부한다. negative projection test 3/3 통과했다. |
| 15 | Taffy 변환이 typed calc ID를 엉뚱한 축이나 무제한 max 값으로 바꾸는가 | calc mapping은 axis property validation 뒤 해당 FitContent maximum으로 전달되고 네 scene typed track과 frame 비교가 통과했다. |
| 16 | cyclic percentage sizing이 정해진 definite basis에서만 수행되는가 | cyclic column/row와 definite column/small-cap 네 비교 scene의 root/item/content frame이 기준과 일치했다. 다른 viewport 일반화는 주장하지 않는다. |
| 17 | invalid neighbor가 이전 Ready snapshot 또는 실패 revision을 성공으로 내보내는가 | FFI recovery fixture는 failed state/error와 실패 revision의 Ready 부재를 검사했다. Android/iOS 실행 로그에 invalid revision 2와 회복 revision 3이 기록됐다. |
| 18 | 복구 후 stale cascade/layout/render key 또는 geometry가 남는가 | 같은 RuntimeSession에서 복구 revision이 더 크고 cascade/layout/render keys가 맞으며 네 scene 결과가 초기와 같음을 런타임 fixture가 비교했다. |
| 19 | 플랫폼 worker 실패·UI thread 갱신·fixture flag가 제품 앱과 혼동되는가 | Android worker와 main-thread UI handoff, iOS background queue와 main-thread label handoff를 확인했다. 기본 artifact는 marker 부재, opt-in은 marker 존재가 양 플랫폼에서 통과했다. |
| 20 | 에뮬레이터 결과가 실기기·GPU pixel·전체 CSS 완료로 과장되는가 | README에서 AVD/Simulator, debug-only, 표면 pixel 미검증, WPT·전체 CSS 범위를 분리했다. 공식 상태 `78/214`, contract `0.1.0`, C11.4/C11 미완료 유지가 문서와 일치한다. |

## 검토에서 적용한 수정

projection의 24px·37px fixed opposite-axis admission을 차단하고 해당 회귀를 추가했다. focused test runner는 더 이상 cargo log 전체에 있는 아무 `test result` 문구만 보고 통과하지 않으며, 각 대상 테스트의 정확한 이름과 `ok`를 확인한다.

## 남은 한계

Chrome 158 비교 입력은 고정된 기존 oracle을 사용했다. 이 pass에서는 Chrome/WPT를 재실행하지 않았다. 앱 검증은 Android AVD와 iOS Simulator debug fixture app이며 physical device, Release bundle, Android hardware GPU, iOS drawable pixel readback 및 compositor 이후 영상 비교는 하지 않았다. workspace/scoped Clippy는 변경 밖 기존 lint에서 실패했다. 이 한계는 구현/runtime 검토 통과 범위를 확장하지 않는다.
