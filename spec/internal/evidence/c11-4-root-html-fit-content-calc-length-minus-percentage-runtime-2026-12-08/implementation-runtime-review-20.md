# C11.4 `px - %` 구현·runtime 실패 관점 검토 · 20개

**검토 대상:** 코드 diff SHA-256 `ed22fb34585192f6e009ee88977d53ab620b83f4f36a08d5d21fedf6c75d1054`  
**실행 근거:** 이 디렉터리의 focused Rust tests, Android/iOS runtime logs, 화면과 [artifact-boundary 검사](./artifact-boundary/README.md).  
**분리:** [계획 재검토 pass04](../../../../plan/c11-4-root-html-fit-content-calc-length-minus-percentage-plan-review-pass04-20.md)는 계획 문서만 검토한다. 이 문서는 실제 코드·runtime failure mode만 검토한다.

| # | 실패 관점 | 검토 결과 |
|---:|---|---|
| 1 | 구현이 source spelling 문자열로 `calc()`를 해석하는가? | 통과. 두 author spelling은 cascade regression에서 같은 Stylo typed AST가 되고 downstream은 AST만 판정한다. |
| 2 | 신규 branch가 직전 `% - px`의 `Negate(LengthPx)` shape를 실수로 대체하는가? | 통과. canonical `Percentage(negative)+LengthPx`와 선행 `Percentage(nonnegative)+Negate(LengthPx)`를 별도 branch로 두고 7개 선행 scene을 회귀로 실행한다. |
| 3 | 잘못된 항 순서를 순서 무관 sum으로 받아들이는가? | 통과. 정확히 두 direct term과 관찰된 순서만 받으며 반대 순서는 단위 검사에서 거부한다. |
| 4 | `-0.0` 처리와 부호 조건이 모순되는가? | 통과. finite zero는 `p <= 0`에 포함되고 단위 검사에서 zero control을 통과한다. |
| 5 | NaN·±infinity 또는 음수 length가 projection 이후 들어오는가? | 통과. computed AST와 Layout AST 양쪽에 유한성·부호 negative controls가 있다. |
| 6 | calc 합산이 제한된 f32 변환으로 overflow를 숨기는가? | 통과. 새 pre-saturation 로직이 없고 기존 `LayoutCssMath::resolve` 평가 경계를 사용한다. |
| 7 | 새 support predicate가 incremental cascade invalidation 경로에서 빠졌는가? | 통과. snapshot 판정과 incremental grid allowlist 모두 신규 AST predicate를 연결한다. |
| 8 | Style→Layout projection이 accepted cascade value를 놓치거나 다른 값으로 투영하는가? | 통과. projected calc ID·owner node·property·expression을 exact equality로 검사한다. |
| 9 | LayoutInput에서 calc ID가 다른 node/property/axis에 재사용되는가? | 통과. 기존 binding 검증을 보존하고 두 축 모두 신규 shape의 owner/property 검사를 수행한다. |
| 10 | validation만 통과하고 불측정 Root HTML topology가 Taffy로 들어가는가? | 통과. single calc track, 기존 반대축 조건, root/item/content 및 positioning profile은 그대로 제한한다. |
| 11 | cyclic column에서 percentage basis가 잘못되거나 axis가 뒤바뀌는가? | 통과. 50px intrinsic inline basis에서 10px used track과 root/item/content frame을 검사한다. |
| 12 | cyclic row 또는 definite 40px/10px basis가 column 경로로만 대체되는가? | 통과. cyclic row 40→20, definite 40→40, 10→5 및 reversed spelling scene을 별도로 비교한다. |
| 13 | 0 또는 음수 resolved limit가 공통 CSS math 결과를 바꾸는가? | 통과. 해당 Grid track에서만 used track 0px를 관찰하고 별도 property 일반화는 없다. |
| 14 | fit-content cap이 automatic minimum보다 우선해 50px floor를 자르는가? | 통과. 30px−25%의 40px basis 결과 20px를 계산한 뒤, 별도 Taffy regression에서 50px minimum floor를 유지한다. 이 control은 Root HTML admission에 넣지 않는다. |
| 15 | RuntimeSession candidate scene count가 oracle alias/floor control과 중복 계산되는가? | 통과. 14개는 신규 7 + 선행 regression 7이며 candidate count는 7로 보고한다. floor control은 별도 단위 regression이다. |
| 16 | invalid revision의 부분 결과가 Ready로 노출되거나 화면 revision이 재사용되는가? | 통과. 2-track invalid mutation은 HostDocument에 적용되지만 layout은 Failed, 해당 요청의 completed Ready 부재를 검사한다. |
| 17 | recovery가 새 revision을 만들지 않거나 처음 frame 결과와 달라지는가? | 통과. 같은 session에서 유효 style 복구 뒤 revision 증가와 14 scene의 typed track/frame 결과 동일성을 검사한다. |
| 18 | 플랫폼 화면의 글이 runtime log와 다른 성공/revision 결과를 주장하는가? | 수정 후 통과. 최초 Android 캡처의 `2→3 복구` 문구가 log의 `초기 2, 거부 3, 복구 4`와 불일치했다. 숫자를 제거하고 AVD에서 route를 재실행했으며 이전 화면은 superseded 폴더에 보존했다. 현재 화면은 결과 요약 TextView이며 Grid 장면 GPU 캡처가 아님을 evidence에 명시했다. |
| 19 | fixture-test adapter·payload·FFI symbol이 비활성 산출물에 들어가는가? | 통과. Android 모든 DEX/`.so`/`.a`, iOS executable/`.a`에 on/off 대조를 수행했다. 활성 positive control은 marker를 찾고, 비활성 산출물에서는 0건이며 SHA-256을 기록했다. |
| 20 | bounded 테스트 결과를 Clippy·하드웨어·WPT·제품 지원 완료로 과장하는가? | 통과. focused 26 tests와 rustfmt만 통과로 기록한다. strict Clippy의 범위 밖 baseline lint, 허용 예외, simulator/hardware·surface·WPT 미측정을 별도로 남겼다. |

## 판정

검토 중 발견된 유일한 잘못된 증거 문구는 수정하고 실제 AVD route 및 캡처를 다시 확인했다. 새 blocker는 남지 않았다. simulator screenshot은 UI 결과 표시이고, geometry 증거는 RuntimeSession log 및 고정 Chrome oracle이다. 전체 workspace test, WPT, physical device, Android PixelCopy, iOS Metal readback, hardware GPU 및 Release size는 완료로 판정하지 않는다.
