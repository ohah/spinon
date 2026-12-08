# C11.4 기본 Root HTML `minmax(calc())` 계획 변경 적대적 검토

**검토 대상:** [구현 계획](./c11-4-root-html-minmax-calc-minimum-runtime.md)

**검토 시점 계획 SHA-256:** `3fa2cf9de66e3f43896e0dc5398afb8b305ddd5c1d5ee881bc751ba7aa269dc3`
**검토 성격:** 구현 관측을 반영한 계획 범위와 검증 경계 검토. 이 문서는 구현 검토나 기능 완료 판정이 아니다.

| # | 공격 관점과 실패 반례 | 계획 판정 및 방어 |
| --- | --- | --- |
| 1 | auto-repeat 전용 `fixture_phase`를 일반 cyclic `minmax(calc())`의 intrinsic/final 증거라고 잘못 주장할 수 있다. | 계획이 해당 trace의 적용 범위를 명시하고, phase attribution을 검증되지 않은 한계로 남긴다. |
| 2 | `fixture_phase == None`만으로 Taffy가 cyclic sizing을 잘못 구현했다고 결론낼 수 있다. | 계획은 `None`을 알고리즘 실패로 해석하지 않으며, 실제 최종 used track과 외부 oracle 결과를 비교한다. |
| 3 | phase trace가 없다는 이유로 final used track 검증까지 포기해 frame만 보는 상태가 될 수 있다. | 네 장면 각각에서 두 축의 resolved track list와 explicit/implicit count를 검사하도록 고정한다. |
| 4 | parent item frame이 24/22px라도 track list 자체는 10px일 수 있다. | frame과 독립적으로 최종 `used_track_list`를 24px/22px/10px로 확인한다. |
| 5 | cyclic column의 basis를 row 10px 또는 viewport 값으로 잘못 바꾸어도 현재 네 scene의 우연한 frame이 통과할 수 있다. | row/column 상수와 CSS math property를 분리하고 candidate 입력에 10px 축 basis를 고정한다. |
| 6 | definite control과 cyclic scene을 같은 계산 경로로 취급해 cyclic 조건의 결과 차이를 놓칠 수 있다. | 두 cyclic scene과 두 definite control을 모두 실행하고 각 축의 expected frame 및 track을 각각 비교한다. 내부 phase가 입증됐다고는 주장하지 않는다. |
| 7 | calc expression의 항 순서 변화가 parser/cascade에서 정규화되거나 원래 소유 property가 바뀔 수 있다. | 직접 항 두 개의 순서만 교환 가능하며 typed AST, Grid owner, property 검증을 별도로 둔다. |
| 8 | calc node가 다른 요소나 반대 축의 `LayoutCalcId`를 사용해도 같은 수치면 통과할 수 있다. | layout 경계가 owner node 및 `grid-template-columns`/`grid-template-rows` property를 검사하고 negative case를 둔다. |
| 9 | `calc(200% + 5px)` 또는 추가·중첩 항이 허용되어 exact fixture profile이 일반 CSS 지원처럼 넓어질 수 있다. | exact constant, term count, AST type만 허용하고 변형은 fail-closed한다. |
| 10 | `max-content`가 min보다 작을 때 max가 used track을 다시 10px로 낮출 수 있다. | W3C §7.2.1 floor 규칙과 final used track 24/22px 비교를 분리한다. |
| 11 | max-content contribution이 10px가 아니라 text/font/image intrinsic size로 오염될 수 있다. | 고정 10×10 payload만 사용하고 텍스트·이미지·replaced contribution을 거부한다. |
| 12 | root 크기나 payload geometry가 달라져도 track 결과만 맞으면 scene이 통과할 수 있다. | root, item, payload frame을 각각 비교하고 fixture에 네 독립 root의 위치와 크기를 고정한다. |
| 13 | frame 허용오차가 누적되어 track sizing 오차가 숨겨질 수 있다. | geometry 오차는 0.02 CSS px로 고정하고 used track list는 별도로 exact 값 비교를 요구한다. |
| 14 | profile admission이 default Root HTML과 opt-in Style/Layout helper에서 다르게 넓어질 수 있다. | 기본 `RuntimeSession` parsed HTML이 필수다. helper 결과는 기본 지원 근거에서 제외한다. |
| 15 | invalid media revision 뒤 이전 성공 layout이 재게시되어 failure/recovery가 거짓 통과할 수 있다. | 성공→잘못된 calc 거부→같은 session 복구 순서와 revision key 및 새 geometry를 비교한다. |
| 16 | opt-in trace flag가 제품 기본 artifact에 남아 사용자가 fixture API에 의존할 수 있다. | trace 활성화와 앱 harness를 `c11-4-grid-track-sizing-fixture-test`에만 두고 기본/positive-control artifact를 따로 검사한다. |
| 17 | 모바일 앱이 보고 문자열만 만들고 실제 기본 V8→layout→WGPU scene을 그리지 않을 수 있다. | 앱 route에서 fixture hash, runtime report, layout-ready/draw-presented와 화면 캡처를 별도 근거로 남긴다. |
| 18 | Android emulator screenshot을 하드웨어 GPU 또는 pixel parity 증거로 일반화할 수 있다. | AVD software renderer와 iOS Simulator를 각 플랫폼 증거로 한정하고 hardware GPU 및 surface pixel readback은 제외한다. |
| 19 | iOS 화면 캡처만으로 raw Metal surface readback이나 compositor 뒤 pixel을 입증했다고 쓸 수 있다. | 계획은 screenshot을 visual smoke로 제한하고 raw surface/pixel parity를 완료 주장 밖에 둔다. |
| 20 | 네 장면의 성공으로 전체 `minmax(calc())`, WPT, C11.4 또는 C11을 완료 처리할 수 있다. | official `78/214`, C11.4/C11 미완료, contract `0.1.0`을 유지하며 일반 CSS 지원 주장을 금지한다. |

## 판정

계획 변경을 20개의 별도 실패 관점에서 대조했다. 가장 큰 범위 혼동은 auto-repeat 전용 phase tag를 일반 Grid sizing 증거로 확대하는 것이었고, 계획에서 이를 제외하고 최종 used-track 검증과 미확정 phase 한계를 분리했다. 실행 관문은 여전히 미완료이며, 다음 구현 단계의 통과 여부는 현재 소스에서 새로 수집할 테스트·앱·artifact evidence로 판단한다.
