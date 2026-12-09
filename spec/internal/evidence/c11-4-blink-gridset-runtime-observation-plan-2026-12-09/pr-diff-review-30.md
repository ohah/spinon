# C11.4 Blink GridSet 진단 계획 PR 변경분 검토 · 2026-12-09

**검토 대상:** 계획·계획 검토·상태 대장·Tailnet 제공용 정적 로드맵 변경분

| # | 실패 관점 | 공격 및 확인 | 판정 |
|---:|---|---|---|
| 1 | 계획 조사를 기능 완료로 표시 | 상태 대장과 정적 페이지 모두 분석 계획이며 C11.4 미완료라고 쓴다. | 통과 |
| 2 | 완료 집계가 우연히 변경 | 상태 대장의 `78/214`를 그대로 두었다. | 통과 |
| 3 | 출시 전 내부 버전 상승 | 내부 계약 `0.1.0`을 유지했다. | 통과 |
| 4 | 지원 API가 없는 조사에 API를 만들었다고 기재 | 호출 API를 추가하지 않았고 상태 문구도 API 지원을 주장하지 않는다. | 통과 |
| 5 | 1 LayoutUnit 관측을 전체 Grid 오차로 확대 | 계획·요약은 four-fit row sizing 차이로 한정한다. | 통과 |
| 6 | one-fit mixed 최적화와 Blink 조사 혼동 | #1412의 one-fit 120,960 matrix와 새 계획의 four-fit Blink trace를 다른 작업으로 기록한다. | 통과 |
| 7 | 192개 이전 진단을 현재 결과로 오인 | 최신 #1412 후보의 0건을 보존하고, 새 계획 목적은 별도 four-fit mismatch 관측으로 서술한다. | 통과 |
| 8 | 기준 브라우저 버전 불일치 | 새 계획의 oracle는 Chrome 157로 고정하며 브라우저 버전 일반화를 하지 않는다. | 통과 |
| 9 | Content Shell을 Chrome과 같은 것으로 표기 | 비교 target 후보와 독립 Chrome oracle를 구별한다. | 통과 |
| 10 | WPT 실행에 필요한 target 누락 | 계획은 WPT를 수행하지 않고 단순 Content Shell 진단만 검토한다. | 통과 |
| 11 | Content Shell이 Chrome parity임을 선결론 | 일곱 장면의 pre-instrumentation LayoutUnit parity를 계측 허용 조건으로 둔다. | 통과 |
| 12 | Chromium HEAD 변경으로 결과가 흔들림 | source revision 및 site inventory hash 고정 요구를 유지한다. | 통과 |
| 13 | 메모리·디스크 공간을 잘못 환산 | `df`와 APFS container 값을 서로 다른 단위·계층으로 기록한다. | 통과 |
| 14 | 현 free-space를 실행 승인으로 해석 | target peak, source/DEPS, retained outputs, reserve 미측정으로 fetch/build gate가 닫혔다고 명시한다. | 통과 |
| 15 | 공식 자료가 제공하지 않는 target 크기 추정 | macOS 안내 및 Content Shell 안내가 same-target peak를 증명하지 않는다고 기록한다. | 통과 |
| 16 | ChromiumOS 수치가 macOS 기준으로 옮겨짐 | ChromiumOS 자원 수치와 임의 300 GB gate를 배제한다. | 통과 |
| 17 | host 상태가 문서에서 오래됨 | 2026-12-09 arm64·Xcode·depot_tools·disk 표본을 실행 전제에 반영한다. | 통과 |
| 18 | 기존 checkout 또는 빌드 프로세스를 무시 | 조사 경로와 프로세스 검사 결과를 범위 한정해 적고, 실행 전 재확인을 요구한다. | 통과 |
| 19 | fixture/CDP endpoint가 노출 | localhost fixture와 loopback CDP만 허용하도록 계획한다. | 통과 |
| 20 | 계측 event 누락이 성공으로 보임 | dropped/lost·flush 점검 및 `Incomplete` 판정을 유지한다. | 통과 |
| 21 | 계측이 Blink 산술을 바꿈 | 원래 C++ 타입과 연산 순서를 보존하며 category off/on geometry를 비교한다. | 통과 |
| 22 | GridSet 동률 순서를 임의 고정 | filter/sort 전후 ordinal과 두 성장 목록의 독립 순서를 기록한다. | 통과 |
| 23 | trace 반복성이 부족 | 동일 장면의 fresh-process 재실행이 acceptance 조건에 포함된다. | 통과 |
| 24 | 실패를 원인 설명으로 둔갑 | parity·inventory·trace가 부족하면 구체적인 미확정 경계를 남긴다. | 통과 |
| 25 | 계획 검토가 다른 계획 hash를 승인 | 최종 계획 SHA와 새 20관점 검토 SHA가 일치한다. | 통과 |
| 26 | 계획의 내부 상대 링크 누락 | 포함된 계획·과거 검토 문서의 로컬 링크를 대조했고 최종 계획 링크는 모두 존재한다. | 통과 |
| 27 | 정적 HTML의 링크가 계획 이름과 다름 | Tailnet URL의 slug가 Markdown 계획 및 2026-12-09 검토 파일명과 일치한다. | 통과 |
| 28 | HTML과 공식 상태가 서로 다른 수치 사용 | 두 문서는 78/214, C11.4 미완료, 0.1.0 및 79.10 GB 표기를 맞췄다. | 통과 |
| 29 | 문서 수정이 GitHub Pages 게시를 유발 | Pages workflow를 실행하지 않는다. 미리보기는 병합 후 별도 Tailnet 경로로만 갱신한다. | 통과 |
| 30 | 사용자 WIP가 PR에 섞이거나 리뷰 본문에 과장 | 계획 관련 7개 경로만 stage 대상이며, 실행·빌드·CI·제품 지원을 통과했다고 쓰지 않는다. | 통과 |

## 판정

변경분은 진단 계획을 공식 상태와 Tailnet 제공본에 연결하지만 제품 구현 완료를 선언하지 않는다. 현재 host 자원만으로 source fetch나 build를 시작할 수 없다는 gate도 세 위치에서 같은 의미로 유지한다. CI·Chromium 실행·Blink 원인 규명은 이 PR에서 하지 않았다.
