# C11.4 `minmax(calc(), max-content)` PR 변경분 적대 검토

**검토 기준 commit:** `e371e083de8a12d6e2cabf89b660a11ea48c858b`<br>
**검토 대상 변경분 SHA-256:** `b74e37bcdfbe33e4e467df5d8b2c87117e82b079a3b9c23d967921d46854643c`<br>
**해시 범위:** 이 검토 보고서를 제외한 당시 staged 변경분 131개 파일<br>
**계획 SHA-256:** `015947662f734a86ce7d7677ef17a5d1d4660fc55a6438dd1d14818f8504a640`<br>
**고정 HTML SHA-256:** `b6f5d6e18d5f051acd44fd46dc991292f4348fe69ab7b1d489aadef4e868a34b`

계획 자체의 20관점 검토와 구현의 20관점 검토는 각각 별도 문서로 유지한다. 아래 항목은 PR에 포함되는 소스·명세·실행 근거를 통합해서 살핀 별도 변경분 검토다.

| # | 공격 관점 | 확인 및 판정 |
| --- | --- | --- |
| 1 | 이 변경이 계획된 한 기능보다 넓은 CSS 구현을 몰래 포함하는가? | projection은 정확히 네 가지 고정 scene 형태만 허용하며 임의 Grid 지원으로 확장되지 않는다. **통과** |
| 2 | 공식 지원 상태가 이 후보를 C11.4 전체 완료로 과장하는가? | 상태 대장은 78/214와 contract `0.1.0`을 유지하고 전체 C11.4/C11을 미완료로 둔다. **통과** |
| 3 | 계획 검토의 승인 대상이 지금 계획과 다른가? | 연결된 계획 SHA가 현재 계획 파일 SHA와 같다. **통과** |
| 4 | fixture가 Chrome 비교 중 수정되어 기대값과 비교값이 달라질 수 있는가? | 입력 HTML SHA와 Chrome 관측·독립 기대값 문서의 fixture SHA가 같다. **통과** |
| 5 | 외부 자원·폰트·viewport 기본값이 결과에 숨은 영향을 주는가? | 고정 fixture는 외부 URL과 폰트를 쓰지 않으며 모바일/Chrome 관측은 각 viewport 조건을 기록한다. **통과** |
| 6 | CSS 파서가 다른 `calc()` AST를 같은 장면으로 오인하는가? | profile과 projection이 `200% + 2px` 또는 `200% + 4px`의 두 항 합만 받는다. 추가 항·중첩식·다른 상수는 거부한다. **통과** |
| 7 | 열 calc 값이 행 track 또는 다른 노드의 CSS math ID를 참조하는가? | owner node와 property 축을 확인하고 mismatch 회귀 입력이 있다. **통과** |
| 8 | `minmax()`의 maximum이 `max-content`가 아니어도 구현 경로에 진입하는가? | profile 및 layout 검사가 calc minimum + `max-content` 조합만 허용한다. **통과** |
| 9 | 다른 track 목록·named line·template area·auto-repeat이 제한 검사를 우회하는가? | 단일 explicit track, 빈 line metadata, auto track 기본값, template area 부재를 검사한다. **통과** |
| 10 | cyclic과 definite scene이 잘못 섞여 최소값 해석을 가리는가? | 열·행 각각 cyclic `max-content`와 definite 10px control을 별도 scene으로 둔다. **통과** |
| 11 | 사용된 `200% + px`의 기준 축이 잘못 연결되는가? | 열은 inline/width, 행은 block/height fixture로 교차하고 Chrome DOMRect와 computed track 값을 고정했다. **통과** |
| 12 | 계산 결과가 최소값보다 작은 maximum을 그대로 남기는가? | CSS Grid 규범의 max-less-than-min 바닥 규칙에 대한 독립 산술 기대값을 두고 24px/22px 결과를 비교한다. **통과** |
| 13 | 비유한 값이나 잘못된 calc ID가 Taffy 입력까지 전달되는가? | finite 검사, CSS math ID 존재 여부, node/axis 결합 및 exact expression 검증에서 실패 처리한다. **통과** |
| 14 | root 크기나 child topology를 바꿔 일반 입력이 제한 profile로 통과하는가? | root의 축별 크기와 여백, 직접 item 1개, 고정 10px payload 1개, 무텍스트·무중첩 조건을 검사한다. **통과** |
| 15 | `min-width:auto`, margin, border, alignment가 측정 geometry를 바꾸는가? | item의 최소 크기와 root·payload의 box model 및 alignment 조건을 정확한 fixture shape로 제한한다. **통과** |
| 16 | 결과 검사가 마지막 track 값만 보고 root/item/payload 오차를 놓치는가? | 네 scene의 root·item·payload frame, used tracks, explicit/implicit count를 나눠 검사한다. **통과** |
| 17 | 기본 Root HTML parse 대신 내부 전용 adapter만 통과해도 기능 성공으로 기록되는가? | RuntimeSession 회귀는 고정 HTML을 실제 생성 경로로 읽는다. **통과** |
| 18 | 성공 결과를 잘못된 입력 이후 새 revision 결과처럼 재사용하는가? | 같은 RuntimeSession에서 성공, 잘못된 environment revision 거부, 다음 revision 회복을 별도 키와 frame으로 대조한다. **통과** |
| 19 | recovery 결과가 기존 fit-content 또는 cyclic minmax 경로를 깨뜨리는가? | 관련 이전 회귀를 분리 실행하고 origin/main에서도 재현되는 실패는 후보 통과 수에서 제외한다. **통과** |
| 20 | Taffy 결과를 임시 산술·GPU overlay로 만들어 정상 layout처럼 보이는가? | 검사는 LayoutOutput의 frame과 used track을 대상으로 한다. 별도 화면 보정값을 지원 판정에 사용하지 않는다. **통과** |
| 21 | source feature flag를 끈 기본 Android build에도 test adapter가 포함되는가? | 기본 APK는 fixture asset, adapter DEX class, route/report marker가 없고 opt-in APK에는 있다. 두 APK 경계와 해시를 각각 기록했다. **통과** |
| 22 | iOS와 Android가 서로 다른 asset 또는 route로 실행되는가? | 두 플랫폼 asset SHA가 고정 HTML과 같고 route 로그에 같은 fixture SHA 및 네 scene 결과가 남는다. **통과** |
| 23 | build 스크립트가 이전 opt-in asset을 다음 기본 build에 남기는가? | Android·iOS build 단계는 flag에 따라 복사하거나 제거하며 기본/opt-in 산출물을 순차 비교했다. **통과** |
| 24 | recovery route의 FFI 로그가 화면 route의 실행으로 오인되는가? | recovery와 Root HTML 화면 route를 별도 cold launch·로그·캡처로 기록한다. **통과** |
| 25 | Android report 분할이 supplementary Unicode 문자를 잃거나 순서를 뒤섞는가? | 리뷰 중 UTF-16 surrogate 경계 누락을 찾아 수정했다. 599 ASCII + U+1F600 + 1201 ASCII harness에서 네 chunk를 원문으로 재구성했다. **통과** |
| 26 | Android runtime 로그가 오래된 APK 또는 에뮬레이터 기본 앱의 결과인가? | 현재 opt-in APK를 API 37 ARM64 emulator-5554에 설치하고 fixture recovery와 화면 route를 각각 cold launch해 확인했다. 화면 route는 `layout=ready`, `boxes=14`, `draw presented`를 남겼다. **통과** |
| 27 | Android 실행을 실제 GPU 또는 실기기 성능 증거라고 부르는가? | AVD 속성 `ro.kernel.qemu=1`과 ANGLE/Vulkan/SwiftShader software renderer를 기록하고 하드웨어·실기기 근거가 아니라고 제한한다. **통과** |
| 28 | iOS Simulator 성공을 실기기 Metal 또는 surface pixel parity로 넓혀 말하는가? | iPhone 17 Pro / iOS 26.2 Simulator build와 실행 route만 주장한다. 실기기와 raw drawable readback은 미검증이라고 명시한다. **부분 통과** |
| 29 | 로그의 `draw presented`를 GPU surface pixel 값 검증으로 오해하는가? | route 로그와 화면 캡처는 제출·육안 shape 확인으로만 쓴다. Metal drawable pixel readback과 픽셀 parity는 입증하지 않는다. **부분 통과** |
| 30 | 검토하지 않은 변경, 미병합 근거, 배포 산출물이 이 PR에 섞이는가? | staged PR은 이 기능의 131개 파일이다. PR #837 병합 근거 삭제와 다른 미추적 작업은 staged 변경에 포함하지 않는다. Tailnet 배포는 별도 동기화로 기록한다. **통과** |

## 판정

**통과 28, 부분 통과 2, 차단 0.** 부분 통과는 iOS 실기기·Metal pixel readback의 부재다. 이 후보는 고정 네 scene의 Debug 동작만 다루며, 일반 CSS 지원·WPT 적합성·전체 C11.4 완료의 근거로 사용하지 않는다. 변경분에 포함된 전체 iOS build 로그는 Xcode 출력의 공백을 원문 보존해 diff whitespace 검사 대상에서 제외하고, 소스·명세·검토 문서는 별도로 검사한다.
