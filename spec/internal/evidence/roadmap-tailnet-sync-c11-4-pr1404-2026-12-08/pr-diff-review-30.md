# PR #1404 병합 후 로드맵 변경 검토

검토 대상은 `spec/public/roadmap.html`의 C11.4 제한 slice 상태 갱신과 이 문서다. 코드·공식 CSS 지원 범위·계약 버전은 변경하지 않는다. 판정은 PR #1404의 GitHub 상태와 실행 근거, PR 변경 검토, 생성된 Tailnet 선택 빌드 경로를 대조한다.

| # | 실패 관점 | 확인 및 판정 |
| --- | --- | --- |
| 1 | 로드맵이 PR을 잘못 지목하는가? | GitHub에서 #1404 제목이 Root HTML `minmax(calc())` 최소 함수 지원으로 확인된다. **통과** |
| 2 | PR 상태가 아직 열림 또는 초안인가? | GitHub API 응답은 `MERGED`다. **통과** |
| 3 | 병합 시각이 틀렸는가? | GitHub가 반환한 시각 `2026-12-08T10:50:29Z`와 로드맵이 일치한다. **통과** |
| 4 | 병합 SHA가 다른 작업을 가리키는가? | #1404의 merge SHA는 `082ab42247ef364d1da6e0a31ed478d6523c2dd2`; 로드맵은 앞 8자를 사용한다. **통과** |
| 5 | 제한 slice를 전체 기능으로 표현하는가? | 네 고정 scene 범위와 “제한 slice”를 명시하고 C11.4/C11 미완료를 유지한다. **통과** |
| 6 | 임의 CSS Grid 장면까지 지원한다고 오해하게 하는가? | 문구는 기본 parsed Root HTML의 지정된 `minmax(calc(), max-content)` 최소 경로에 한정한다. **통과** |
| 7 | Chrome oracle 버전이 실행 근거와 다른가? | 실행 문서 및 고정 비교 자료가 Chrome 158을 기록한다. **통과** |
| 8 | fixture identity가 실행 결과와 맞지 않는가? | 실행 문서의 fixture SHA-256은 `b6f5d6e18d5f051acd44fd46dc991292f4348fe69ab7b1d489aadef4e868a34b`다. **통과** |
| 9 | used track 검증을 구현 밖 계산으로 과장하는가? | 실행 문서가 typed/final used track과 RuntimeSession 결과를 구별해 적는다. **통과** |
| 10 | invalid revision 복구를 다른 세션 결과와 혼동하는가? | 근거는 같은 RuntimeSession의 실패 거부와 다음 revision 복구를 설명한다. **통과** |
| 11 | Android 환경을 실기기로 잘못 표시하는가? | 환경을 Android API 37 ARM64 AVD로 명시한다. **통과** |
| 12 | AVD를 하드웨어 GPU 증거라고 읽을 수 있는가? | Android 실행 근거의 `ro.kernel.qemu=1` 및 ANGLE/Vulkan/SwiftShader 기록에 맞춰 하드웨어 결과를 미검증으로 둔다. **통과** |
| 13 | 화면의 box 수를 모든 scene의 픽셀 증거로 확대하는가? | 14 boxes와 `draw presented`는 route 관측으로만 서술하며 pixel readback과 분리한다. **통과** |
| 14 | iOS 실행을 실제 iPhone 검증이라고 표현하는가? | 환경을 iOS 26.2 Simulator로 정확히 한정한다. **통과** |
| 15 | iOS Simulator를 raw Metal drawable readback으로 확대하는가? | raw surface pixel readback은 미검증으로 표시한다. **통과** |
| 16 | `draw presented`가 화면 최종 표시나 compositor scanout을 증명하는가? | 로드맵은 해당 이벤트를 pixel 또는 scanout 판정으로 쓰지 않는다. **통과** |
| 17 | Release artifact를 검증한 것처럼 보이는가? | 산출물 범위를 Debug로 한정하고 Release는 미검증으로 남긴다. **통과** |
| 18 | WPT 적합성을 주장하는가? | WPT는 실행하지 않은 범위로 표시한다. **통과** |
| 19 | 전체 CSS 지원 상태를 바꾸는가? | 공식 체크리스트와 C11.4/C11 완료 표시는 건드리지 않는다. **통과** |
| 20 | 공식 구현 항목 수가 부정확한가? | 공식 집계 `78/214`를 유지하며 상태 대장과 일치한다. **통과** |
| 21 | 내부 계약 버전을 불필요하게 올리는가? | 계약 `0.1.0`을 유지한다. **통과** |
| 22 | GitHub check 부재를 CI 성공으로 오해시키는가? | checks 0개라고 쓰고 CI 통과로 기록하지 않는다고 명시한다. **통과** |
| 23 | PR 검토에서 발견한 결함을 숨기는가? | Android report 분할의 UTF-16 surrogate 경계 누락을 고친 사실과 변경 검토 링크를 남긴다. **통과** |
| 24 | 검토 산출물의 결과가 로드맵과 충돌하는가? | PR 변경 검토는 28 통과·2 부분 통과·차단 없음으로 판정하며, 부분 항목을 pixel/device 경계로 제한한다. **통과** |
| 25 | Taffy 내부 phase 관측을 완료한 것처럼 쓰는가? | 내부 phase 순서는 미검증으로 남긴다. **통과** |
| 26 | 별도 fit-content 기준 실패를 이번 수정으로 해결한 것처럼 보이는가? | broad fit-content baseline regression 두 건을 별도 미해결로 유지한다. **통과** |
| 27 | 계획·실행·검토 문서 링크가 잘못된 파일명을 가리키는가? | 계획 및 현재 pass 문서의 실제 소스명을 기준으로 HTML route를 대조한다. **통과** |
| 28 | 스크린샷 링크가 실험 결과의 다른 버전을 가리키는가? | Android/iOS 캡처는 병합된 PR의 실행 근거 디렉터리 내 current 캡처를 가리킨다. **통과** |
| 29 | 공식 상태 링크의 앵커가 사라졌는가? | 생성된 문서에서 `STATUS.html#css-구현-체크리스트` 경로를 확인한다. **통과** |
| 30 | PR이 GitHub Pages 배포까지 몰래 수행하거나 미리보기 상태를 병합 상태로 오인하게 하는가? | 이 PR은 소스 문서만 갱신한다. Tailnet 선택본 동기화는 병합 후 main 기준으로 별도 실행하고 응답 hash를 기록한다. GitHub Pages workflow는 실행하지 않는다. **통과** |

## 판정

30개 별도 관점에서 문구·근거 범위·생성 링크·병합 정보를 대조했다. 공식 지원 범위와 남은 검증 한계는 유지한다. Tailnet 실제 응답은 병합 후 별도 동기화에서 확인한다.
