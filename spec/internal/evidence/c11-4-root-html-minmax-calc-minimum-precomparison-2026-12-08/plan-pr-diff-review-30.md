# 기본 Root HTML `minmax(calc())` 계획 PR diff 적대적 검토

**검토 대상:** 계획 PR diff의 8개 변경 파일. 이 검토 파일 자신은 검토 입력에서 제외했다.

**검토 입력 staged diff SHA-256:** `898c7986ace5852cc61837fefde79e98f30851d60b7c56320c594278ab11eec5`
**검토 범위:** 계획·상태 대장·고정 fixture·Chrome 사전 비교 자료. 제품 코드와 실행 검증은 변경 범위에 없다.

| # | 독립 diff 검사 | 판정 |
| --- | --- | --- |
| 1 | staged 파일이 계획 산출물 8개로 제한되고 제품 소스 변경이 들어오지 않았는가 | 통과. 계획, 리뷰, STATUS 한 줄, fixture, 사전 비교 자료만 포함한다. |
| 2 | 다른 미커밋 작업물과 이전 PR837 evidence 삭제가 이 PR에 섞였는가 | 통과. 이전 변경은 staged 목록에 없고 보존했다. |
| 3 | STATUS 위치가 최신 C11.4 기록 뒤인가 | 통과. PR #1401의 `fit-content(calc(px - %))` 기록 다음 줄에 후보로 추가했다. |
| 4 | STATUS 문장이 계획 상태와 구현 상태를 혼동하는가 | 통과. 계획 후보이며 제품 구현·RuntimeSession·모바일 실행은 미시작이라고 명시했다. |
| 5 | 계획의 상위 계획 링크가 존재하고 목적과 맞는가 | 통과. C11.4 Grid track sizing을 참조한다. |
| 6 | 기존 opt-in 계획 링크가 default-route 계획과 중복 표현되는가 | 통과. opt-in 실험을 참고로만 연결하고 기본 경로 증거로 재사용하지 않는다고 적었다. |
| 7 | 내부 계약 링크가 올바른 C11 Grid 계약을 가리키는가 | 통과. 문서 ID 0059 경로를 연결했다. |
| 8 | 고정 fixture의 상대 링크가 존재하는가 | 통과. 링크 해석 검사에서 파일이 확인됐다. |
| 9 | 비교 README와 JSON 상대 링크가 존재하는가 | 통과. 세 Markdown 문서의 모든 상대 링크가 해석됐다. |
| 10 | W3C 링크가 올바른 고정 2025 CRD를 가리키는가 | 통과. 버전 고정 URL과 Track Sizes/Grid Sizing Algorithm anchor를 사용한다. |
| 11 | HeadlessChrome 버전·viewport·DPR가 관측 자료와 일치하는가 | 통과. README와 observation JSON은 158.0.0.0, 1280×633, DPR 1로 맞는다. |
| 12 | Chrome 사용자 에이전트와 실행 도구가 재현 정보로 남았는가 | 통과. UA와 agent-browser 버전이 JSON에 기록됐다. |
| 13 | screenshot SHA가 observation JSON과 일치하는가 | 통과. PNG SHA-256 `4b58d3a1…cd13ab3`를 재계산해 확인했다. |
| 14 | fixture SHA가 Chrome 관측과 규범 기대 JSON에서 동일한가 | 통과. 두 JSON 값과 현재 fixture SHA가 모두 `bb8e1f3a…e51c4c3`이다. |
| 15 | 실제 fixture 장면 수와 관측/기대 JSON 장면 수가 다른가 | 통과. 세 곳 모두 네 장면이며 ID 순서가 일치한다. |
| 16 | 열 scene의 source formula와 24px 계산이 서로 맞는가 | 통과. 200% × 10px + 4px = 24px이다. |
| 17 | 행 scene의 source formula와 22px 계산이 서로 맞는가 | 통과. 200% × 10px + 2px = 22px이다. |
| 18 | cyclic/definite 열·행 scene이 정확히 교차되는가 | 통과. cyclic 두 축과 각 축의 definite control이 한 쌍씩 있다. |
| 19 | root 위치의 y 오프셋이 track height로 잘못 기록됐는가 | 통과. 18px 간격은 10px root와 8px margin-bottom에서 온다. |
| 20 | item과 payload geometry가 root/track 기대와 일치하는가 | 통과. item overflow dimension은 24px/22px, payload는 10×10px로 JSON과 맞는다. |
| 21 | Chrome overflow metrics가 fixture와 기대 JSON 사이에서 일치하는가 | 통과. 열은 scrollWidth 24px, 행은 scrollHeight 22px이고 반대 축은 10px이다. |
| 22 | fixture에 외부 자원·폰트 로딩 의존이 생겼는가 | 통과. inline CSS와 fixed-size block만 있으며 이미지/웹폰트/외부 자원은 없다. |
| 23 | fixture의 padding·border·gap가 percentage basis를 바꾸는가 | 통과. 해당 값은 모두 0이며 root는 content box 10×10px로 고정된다. |
| 24 | item 기본 automatic minimum 때문에 payload가 기대와 다르게 커질 수 있는가 | 통과. item에 min-width/min-height 0을 두고 CSS/계획에서 이를 유지한다. |
| 25 | 지원 범위가 임의 Calc나 전체 Grid로 넓게 선언됐는가 | 통과. exact term/value/topology와 미지원 조합을 분리했다. |
| 26 | invalid AST와 handle owner/axis 오류가 거부 계약에서 빠졌는가 | 통과. 음수·비유한·extra term, owner/property/axis 불일치를 명시했다. |
| 27 | RuntimeSession 거부 후 이전 revision을 새 결과로 재사용하는 위험이 있는가 | 통과. 성공→거부→복구 sequence와 새 revision 대응을 acceptance gate로 두었다. |
| 28 | 모바일 Debug 실행만으로 artifact 제외를 주장하는가 | 통과. APK/iOS binary 기본 및 opt-in positive control 검사를 별도로 요구한다. |
| 29 | STATUS/계획이 공식 진행률 또는 계약 버전을 올렸는가 | 통과. C11.4/C11 미완료, `78/214`, `0.1.0`을 유지한다. |
| 30 | 계획 PR의 검토 자료가 구현 검토와 PR diff 검토를 혼합하는가 | 통과. 계획 20개와 계획 PR diff 30개를 구별하고, 구현 후 새 검토를 요구한다. |

## 판정

위 staged diff에서 범위·경로·hash·수치·지원 선언의 차단 결함을 찾지 못했다. 이 자료는 계획 PR diff에 대한 검토이며 코드 구현·Rust 실행·Android/iOS 동작의 통과를 뜻하지 않는다.
