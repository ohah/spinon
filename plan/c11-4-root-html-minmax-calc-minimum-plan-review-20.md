# C11.4 기본 Root HTML `minmax(calc())` 최소값 계획 적대적 검토

**검토 대상:** [구현 계획](./c11-4-root-html-minmax-calc-minimum-runtime.md)

**검토 시점 계획 SHA-256:** `38810c4d2e2272b202dda0dd1f594c82c8a891565bfbeb79ae40646d72c583a3`
**검토 성격:** 계획의 범위·독립 기대값·실행 경계에 대한 정적 검토. 구현 코드와 플랫폼 동작을 검증한 기록이 아니다.

| # | 공격 관점과 실패 반례 | 계획 판정 및 방어 |
| --- | --- | --- |
| 1 | 직전 C11.4 항목과 순서를 바꾸어 이미 끝난 `fit-content(calc())`를 다시 계획할 수 있다. | 상태 대장의 최신 병합 기록은 `fit-content(calc(px - %))` PR #1401이다. 이 계획은 그 다음의 별도 `minmax()` minimum 동작만 다룬다. |
| 2 | 10월 opt-in cyclic minmax 테스트를 새 기본 지원 증거로 잘못 재사용할 수 있다. | 기존 opt-in Style/Layout 경로는 비교 배경일 뿐이다. 새 입력은 기본 Root HTML `RuntimeSession`을 통과해야 하며 이전 결과는 완료 근거에서 제외한다. |
| 3 | 전용 fixture adapter만 실행하고 일반 Root HTML 경로가 계속 거부하는 상태를 통과로 볼 수 있다. | Rust RuntimeSession과 모바일 기본 route를 필수로 적었다. opt-in harness는 입력 제공 보조물로만 허용하고 대체 경로로는 불허했다. |
| 4 | `minmax()`의 최대가 최소보다 작을 때 10px `max-content`가 최종 크기를 제한한다고 오판할 수 있다. | §7.2.1의 floor 규칙과 독립 계산을 명시해 used track 24px/22px로 고정했다. |
| 5 | cyclic percentage를 root 크기 산정 전에 최종 200%로 적용해 root 자체가 커지는 순환 해석이 생길 수 있다. | cyclic intrinsic 장면과 definite control을 각 축에 함께 두고 §11.1 순서를 별도 검증한다. |
| 6 | percentage basis를 viewport, border-box 또는 반대 축으로 계산할 수 있다. | padding·border 0인 10px content 축을 입력으로 고정하고 열/행 각자 basis를 독립 검사한다. 다른 basis는 명시적 비지원이다. |
| 7 | max-content contribution이 폰트나 텍스트 shaping 차이로 달라져 `10px` 계산을 오염시킬 수 있다. | 각 item 안의 고정 `10×10px` block만 기여하고 text·font·image를 사용하지 않도록 정했다. |
| 8 | minmax minimum이 맞아도 item의 기본 automatic minimum 또는 stretch가 frame을 바꾸어 track 검증을 속일 수 있다. | direct item에 `min-width:0; min-height:0`을 주고 root/item/payload 및 track을 각각 검사한다. |
| 9 | 열/행 Calc handle이 뒤바뀌어도 같은 값처럼 보여 통과할 수 있다. | 두 축의 서로 다른 상수와 node/property-bound CSS math handle을 검사하고 축 불일치 negative case를 포함한다. |
| 10 | `calc(200% + 5px)` 같은 인접 값 또는 임의 두 항 합까지 조용히 넓힐 수 있다. | 이번 profile은 열 4px, 행 2px와 200%에 고정하고 항 순서 교환만 허용한다. 상수 교환·추가 항·중첩식은 거부한다. |
| 11 | 음수·NaN·무한 값이나 유한 항의 합산 overflow가 layout에 도달할 수 있다. | 입력 계약과 layout negative tests에 비유한 값 및 overflow를 넣고, 계산 결과 검증 전에는 scene을 게시하지 않도록 했다. |
| 12 | calc maximum이 이미 통과하거나 다른 minimum 함수와 조합되어 기존 미지원 경계가 넓어질 수 있다. | `max-content` maximum만 허용하고 calc maximum, 임의 `MinMax` 조합 및 다른 profile은 거부하도록 했다. |
| 13 | 한 트랙 테스트가 여러 explicit/implicit track의 span 분배까지 보장한다고 해석될 수 있다. | track 하나, item 하나로 제한하고 다중 track·implicit track·auto-repeat·line names·template areas를 명시적으로 제외했다. |
| 14 | 숨김 item, text node, nested Grid 또는 replaced element가 intrinsic contribution을 추가해 기대값과 달라질 수 있다. | 직접 item 하나와 payload block 하나 외의 topology는 거부하는 negative cases를 계획했다. |
| 15 | item이 track보다 커도 paint clipping 또는 별도 overlay가 overflow를 가려 계산 오류를 놓칠 수 있다. | DOMRect/scroll observation과 실제 앱 장면 캡처를 분리해 기록한다. GPU overlay로 item overflow를 흉내 내는 경로는 금지했다. |
| 16 | grid root의 margin 때문에 y 좌표가 달라진 것을 row sizing 오류로 오판할 수 있다. | 네 root의 y 좌표를 `0,18,36,54`로 고정해 margin-bottom 8px의 배치 효과와 track 크기를 구분한다. |
| 17 | 실패한 revision 뒤 이전 frame을 새 결과로 내보내거나 캐시된 typed style이 재사용될 수 있다. | 동일 세션 성공→거부→복구를 요구하고 최종 geometry·typed track이 새 revision과 일치해야 한다. |
| 18 | Chrome의 화면만 보고 수치 기준 또는 Spinon 동작을 입증했다고 확대 해석할 수 있다. | HeadlessChrome 158의 CSSOM/DOMRect를 독립 산술 및 W3C 규범 기대와 병렬로 두고 0.02px 허용치를 고정했다. Chrome 결과는 Spinon 결과로 대체하지 않는다. |
| 19 | 한 플랫폼의 Debug 실행을 Android/iOS 또는 기본 artifact 지원으로 일반화할 수 있다. | Android와 iOS 실행을 각각 요구하고 현재 환경을 기록한다. 기본 artifact exclusion과 opt-in positive control을 별도로 검사하며 미실행 플랫폼은 미검증으로 남긴다. |
| 20 | 네 고정 장면을 전체 CSS Grid나 C11.4 완료로 표시하고 계약 버전을 올릴 수 있다. | 전체 Grid/WPT/실기기/hardware GPU 등 주장을 제외하고 C11.4·C11 미완료, 공식 `78/214`, 숫자 버전 `0.1.0`을 유지하도록 명시했다. |

## 판정

20개 관점에서 계획 범위와 반례 경계를 대조했다. 구현 전에 정해야 할 입력·규범 계산·기본 경로·거부 경계는 계획에 고정되어 있으며 남은 제품 결정을 발견하지 못했다. 이 판정은 계획의 사전 검토에 한정한다. 기능 구현과 플랫폼 검증은 아직 수행하지 않았다.
