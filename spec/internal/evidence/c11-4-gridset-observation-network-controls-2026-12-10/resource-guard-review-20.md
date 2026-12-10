# 자원 감독기 적대적 재검토 pass04

대상: `resource_guard.py` SHA-256 `1f51b75e8c48bc098ee1a2ed7f1c3d726d0b9c2eb84b1e08819a6eab78309051`.
pass03 이후 Chromium fetch가 `deny default`에서 막히는 문제를 확인했다. 최종 코드는 기본 쓰기 전용 모드와 명시적 outbound 모드를 나누고 두 모드의 profile/flag 조합을 검증한다.

| # | 실패 관점 | 최종 코드·실행 확인 | 판정 |
|---:|---|---|---|
| 1 | 기본 모드가 의도치 않게 network를 허용 | network 예외가 없는 profile로 HTTPS 요청은 DNS 단계에서 실패했고 report는 `networkOutboundAllowed=false`다. | 통과 |
| 2 | outbound 필요 플래그만 켜고 profile은 닫혀 있음 | 조합 불일치에서 exit 2, target sentinel 없음. | 통과 |
| 3 | network profile을 flag 없이 사용 | 조합 불일치에서 exit 2, target sentinel 없음. | 통과 |
| 4 | fetch 모드가 `deny default`까지 해제 | profile 검사에 `(allow network-outbound)` 한 줄만 추가한다. 다른 allow 규칙은 일치 검사에서 거부한다. | 통과 |
| 5 | outbound 허용이 inbound도 허용 | 허용 목록에는 `network-outbound`만 있고 inbound 규칙은 없다. | 통과 |
| 6 | network 추가가 파일 쓰기 경계를 넓힘 | 각 모드 모두 mount 하위 쓰기만 허용하고 profile 전체를 exact-match한다. 기존 mount outside-write 거부 근거를 유지한다. | 통과 |
| 7 | outbound 대상이 넓다는 점을 숨김 | 모든 목적지 outbound이며 호스트명 allowlist가 아님을 경계에 명시한다. fetch 증거에는 host·URL·revision을 남겨야 한다. | 제한 명시 |
| 8 | 실제 DNS/HTTPS가 허용됐다고 가정 | 최종 감독기 아래 `chromium.googlesource.com` HEAD 응답 200을 확인했다. Chromium fetch 자체 성공 증거는 아니다. | 제한 명시 |
| 9 | default deny의 실패 원인을 target 성공으로 오인 | 같은 HTTPS 요청은 쓰기 전용 모드에서 curl 6 / HTTP 000으로 실패했다. | 통과 |
| 10 | HOME/temp/cache가 host로 나감 | 새 환경에서 세 디렉터리를 image 안에 만들고 사용한다. | 통과 |
| 11 | Git/depot_tools가 공용 cache나 갱신 사용 | `GIT_CACHE_PATH` 전달 없음, `DEPOT_TOOLS_UPDATE=0`, prompt off. | 통과 |
| 12 | profile 자체가 다른 host 경로에 씀 | mount 절대 경로를 넣은 exact rule set만 허용한다. | 통과 |
| 13 | cwd/log/report 경로가 image 밖 | canonical path를 resolve해 mount 하위인지 먼저 검사한다. | 통과 |
| 14 | 시작 전 여유량이 reserve 이하 | 32 GiB를 넘긴 시험 상수로 fail-fast 주입; target 실행과 report 생성 모두 없음을 확인했다. | 통과 |
| 15 | df/APFS 계층의 크기·갱신 혼합 | df bytes와 같은 컨테이너 free의 최소값을 쓰고 1초/5초 주기를 분리한다. 조회 오류는 fail-closed다. | 통과 |
| 16 | APFS image 고갈·확장 | image total/used/free를 매 표본에 남기고 자동 증설 경로는 없다. | 통과 |
| 17 | 새 session 자식이 group 종료를 벗어남 | 실제 detached child PID `exactPidTermSent` 기록, 최종 survivors 0을 확인했다. | 통과 |
| 18 | PID 재사용 또는 종료 잔존 | 신호 직전 PID/start time/command를 확인하고 group·tracked identity를 다시 검색한다. 짧은 poll race 한계는 남는다. | 제한 명시 |
| 19 | report 쓰기 실패가 성공으로 판정 | 권한 거부 주입에서 프로세스와 요약 모두 return code 1, child 잔존 없음. | 통과 |
| 20 | sandbox를 완전한 보안 경계로 과장 | `sandbox-exec` deprecated, `file-read*` 광범위, outbound 목적지 전체 허용, 외부 writer/짧은 daemon race는 한계로 기록한다. | 제한 명시 |

## 남은 제한

이 모드는 파일 쓰기와 자원 사용을 관찰하는 제한된 호스트 진단이다. target 프로세스는 읽기 가능한 host 파일을 볼 수 있고, outbound 모드에서는 목적지 제한 없이 연결할 수 있다. credentials를 환경에 넣지 않고 Chromium 도구를 pinned revision에 고정하되, 이 profile을 제품 sandbox 또는 비신뢰 코드 격리라고 주장하지 않는다. 실제 Chromium 단계가 이 제한에서 허용되지 않는 동작을 요구하면 프로필을 임의로 넓히지 않고 멈춘 뒤 계획을 다시 검토한다.
