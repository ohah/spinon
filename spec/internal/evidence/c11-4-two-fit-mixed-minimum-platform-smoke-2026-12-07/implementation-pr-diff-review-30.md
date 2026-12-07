# C11.4 두 fit 혼합 최소 높이 PR diff 적대적 검토

- 검토 기준 HEAD: `cdc724d21e7a4d7524c553dc0867b2ad8f77c258`
- 검토 대상 diff SHA-256: `fa6d18f7bfae323f6a34318ec987d28be7f79b895124b13c22a9a4881d20a0a7` (staged binary diff에서 이 검토 파일과 source manifest를 제외한 값)
- 검토 범위: 제한된 two-fit 혼합 최소 높이 코드, fixture·RuntimeSession 테스트, 상태·내부 명세·계획·roadmap 변경, 실행 로그·화면·source manifest
- 검토 방법: staging index의 제품 코드·테스트·문서·증거 변경을 각기 다른 실패 경로와 계약 경계에서 대조했다. 계획 검토 20개와 구현/runtime 검토 20개는 이 PR diff 검토에 재사용하지 않았다.
- 범위 판정: 아래 항목은 사전 비교된 제한 후보만 다룬다. 전체 C11.4/CSS Grid, WPT 적합성 또는 GPU pixel parity의 완료를 뜻하지 않는다.

| # | 공격 관점 | 확인한 실패 경로·불변식 | 판정 |
| --- | --- | --- | --- |
| 1 | 기능 범위 우회 | 새 admission이 기존 parsed Root HTML repeated-text two-fit row-span profile 안에서만 활성화되고 일반 Grid로 번지지 않는지 확인했다. | 통과 |
| 2 | 적용 지점 일치 | style projection과 layout validator 양쪽이 zero-containing 후보를 같은 조건으로 감지하는지 확인했다. | 통과 |
| 3 | cap 값 확대 | 새 후보에서 사전 비교한 네 쌍 `(0px,0%)`, `(10px,20px)`, `(10px,20%)`, `(20%,120%)`만 받는지 확인했다. | 통과 |
| 4 | cap 순서 비대칭 | 각 cap 쌍의 양방향 track 배치가 helper 테스트와 480-list matrix에서 확인되는지 검토했다. | 통과 |
| 5 | FitContent 개수 우회 | 두 개보다 적거나 많은 fit-content track이 pair 검사만으로 승인되지 않는지 확인했다. | 통과 |
| 6 | 계산식 cap 우회 | `calc()` cap이 computed style 검사에 도달한 실제 거부 fixture와 typed-value gate에 의해 차단되는지 확인했다. | 통과 |
| 7 | 후보 활성 조건 | 모든 span item이 auto인 기존 경로는 새 mixed-minimum gate를 우회하고, 하나라도 0px이면 새 후보에 들어가는지 확인했다. | 통과 |
| 8 | control item 혼입 | span item의 0px와 첫 explicit-row control의 0px 요구가 서로 혼동되지 않는지 검사했다. | 통과 |
| 9 | 비지원 최소 크기 | mixed 후보에서 0px/auto 이외 값이 기존 계약 검사로 거부되는지 관련 rejection 사례와 대조했다. | 통과 |
| 10 | 가시성 필터 | hidden variant가 visible span mask나 track topology를 바꾸지 않는 기존 회귀 검사와 새 후보의 입력 경계를 확인했다. | 통과 |
| 11 | 의미 ID 보존 | reverse DOM 순서에서 minimum mask가 자식 위치가 아닌 semantic item ID에 계속 붙는지 확인했다. | 통과 |
| 12 | topology 경계 | `span2Six`와 `span2Span3Six` 각각의 item 수·row placement·span이 고정되는지 확인했다. | 통과 |
| 13 | source-order 대칭 | 46,080 forward/reverse 쌍에서 행, item, payload 및 text-line 기하가 owner별로 같은지 matrix 단언을 검토했다. | 통과 |
| 14 | alignment 범위 | `start`와 `stretch`만 비교하고 다른 `align-content` 값을 지원으로 추론하지 않는지 확인했다. | 통과 |
| 15 | track list 순열 | 480개 목록의 fit 위치와 tail 구성이 전부 고정·검증되고 다른 list 순열이 포함되지 않는지 확인했다. | 통과 |
| 16 | scene 분모 축소 | 각 목록에서 192 scene을 실행해 총 92,160개 전부를 처리하며 일부 샘플만으로 완료하지 않는지 로그와 테스트를 대조했다. | 통과 |
| 17 | raw row trace 오차 | 각 used row를 Chrome 기준과 비교하고 최대 delta `0.020835876 CSS px`가 명시 tolerance `0.03225 CSS px` 안인지 확인했다. | 통과 |
| 18 | item frame와 row 합 | 각 spanning item이 차지한 used-row 합과 해당 item frame 높이를 1/64 CSS px 경계로 비교하는지 확인했다. | 통과 |
| 19 | 텍스트 geometry 누락 | payload frame만 비교하고 line rect를 놓치는 경로가 없는지 semantic text owner·각 line의 네 좌표 단언을 확인했다. | 통과 |
| 20 | auto track 오계산 | `align-content:stretch` 비교에서 auto row만 늘고 non-auto row가 움직이지 않는지 목록별 단언을 확인했다. | 통과 |
| 21 | zero cap 음수·비유한 행 | 실제 row trace가 7개인지, 각 값이 finite/non-negative인지 matrix helper에서 확인했다. | 통과 |
| 22 | visible overflow 혼동 | 320개 zero-cap control의 payload/text overflow를 item frame 및 220px grid content edge와 구분해 기록하는지 확인했다. | 통과 |
| 23 | all-auto 회귀 | 기존 all-auto min-content-floor 경로에서 새 allowlist 밖의 직접 cap `7px/31%`가 계속 허용되는 양성 control을 확인했다. | 통과 |
| 24 | 실패 revision 혼합 | cascade 입력 revision, Grid diagnostics, layout/render owner가 일치하지 않을 때 완료 결과로 읽지 않는 단언과 observer 변경을 검토했다. | 통과 |
| 25 | 실패 결과 publication | 거부된 새 revision에서 완료 layout/render snapshot을 만들지 않는 테스트를 확인했다. | 통과 |
| 26 | 이전 snapshot 의미 확대 | 기존 caller가 가진 `Arc`의 불변성만 확인하고 화면에 이전 frame이 유지된다는 주장으로 넓히지 않는지 확인했다. | 통과 |
| 27 | same-session 회복 | 잘못된 revision 뒤 같은 RuntimeSession이 유효 입력으로 layout/frame을 다시 만들 수 있는지 recovery test를 확인했다. | 통과 |
| 28 | fixture 경계 | 고정 observations와 앱 fixture가 opt-in fixture-test 경계에 있고 일반 제품 API나 전체 문법 지원으로 게시되지 않는지 확인했다. | 통과 |
| 29 | 플랫폼 근거 과장 | Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator의 네 marker·캡처를 확인했다. 화면 smoke를 full matrix, Metal/PixelCopy readback, 실기기 또는 hardware GPU 증거로 부르지 않는다. | 통과 |
| 30 | SSOT·버전 과승격 | 상태 대장, 내부 명세, 계획, public roadmap이 같은 제한 사항을 표시하고 공식 `78/214`, C11.4/C11 미완료 및 내부 `0.1.0`을 유지하는지 대조했다. | 통과 |

## 결과와 남은 범위

이 diff 검토에서는 제한된 범위 안의 미해결 blocker를 찾지 못했다. 실행 근거의 한계는 full mobile matrix, Android PixelCopy/iOS Metal drawable pixel readback, compositor parity, 실기기와 hardware GPU 검증이 빠져 있다는 점이다. 기본 전체 CSS Grid 및 WPT 적합성도 판정하지 않았다.

파일별 source SHA-256과 실행 분모는 [source manifest](./source-manifest-final.json), 테스트·플랫폼 세부는 [검증 근거](./README.md)와 [도구 검사](./quality-checks.md)에 기록했다. PR check 상태와 병합 여부는 이 코드 검토 결과와 별도로 확인한다.
