# 자원 감독기 profile·환경 보정 pass05 구현 검토

**검토 대상 `resource_guard.py` SHA-256:** `dbbf38f4a69023762af4c4117aa85b31a8bd5dc222b0e972d70c7deccb2c9758`

| # | 실패 관점 | 검토 결과 |
|---:|---|---|
| 1 | 알 수 없는 sandbox 허용 규칙이 profile에 끼어드는가 | profile의 non-comment 규칙 set을 정확한 closed allowlist와 비교한다. 다른 규칙은 시작 전에 거부한다. |
| 2 | network flag만 켜면 임의 profile이 network mode로 통과하는가 | flag만 켜고 write-only profile을 주면 exit 2이며 target sentinel과 report가 생성되지 않는다. |
| 3 | profile만 network mode인데 flag를 생략하면 허용되는가 | outbound rule만 있는 profile에 flag가 없으면 exit 2로 target 전 거부한다. |
| 4 | 기본 profile에서 outbound가 묵시 허용되는가 | write-only profile에는 outbound rule이 없고 동일 DNS request가 curl 6/`HTTP:000`으로 실패했다. |
| 5 | network mode가 outbound permission 자체를 빠뜨리는가 | exact network profile로 같은 endpoint의 HTTPS control이 `HTTP:200`을 반환했다. Chromium fetch 성공이라고 확대하지 않았다. |
| 6 | profile에 inbound allow가 실수로 추가되는가 | 두 profile 모두 inbound allow rule이 없음을 verifier가 검사한다. 실제 inbound packet은 시도하지 않았다고 남겼다. |
| 7 | 허용 write path가 image mount 밖으로 바뀌는가 | profile matcher는 현재 mount path의 literal subpath만 허용하고 바깥 marker write control은 실패했다. |
| 8 | 사용자 홈의 `/Users` alias로 host 파일을 읽는가 | 실제 workspace README 논리 경로 read가 거부됐다. |
| 9 | firmlink physical path로 user file deny를 우회하는가 | `/System/Volumes/Data/Users/...` 경로 read도 별도 control에서 거부됐다. |
| 10 | 다른 volume에 있는 사용자 데이터가 읽히는가 | `/Volumes` 경로 read가 거부됐고 image 내부 input은 읽혔다. |
| 11 | image 밖 temporary artifact에 접근하는가 | `/private/tmp`의 image 이외 경로와 `/private/var/tmp`를 deny하고 별도 temp source read가 실패했다. |
| 12 | Homebrew/local toolchain과 캐시가 보이는가 | `/opt/homebrew`, `/usr/local`, `/private/var/folders` deny 규칙을 검사하고 subprocess PATH에서도 Homebrew/local 경로를 제거했다. |
| 13 | resolver/HTTPS 성공을 위해 image 밖 write를 허용하는가 | `/dev/null` 외 write는 image subpath에만 허용하고 network·write-only mode 모두에서 외부 write 거부를 확인했다. |
| 14 | 실행 환경에서 host secret이 상속되는가 | `/usr/bin/env` probe에 고정된 10개 변수만 있었고 `HOME`, `TMPDIR`, `XDG_CACHE_HOME`은 image 안이었다. host identity·credential 변수는 나타나지 않았다. |
| 15 | Git/depot cache가 image 밖에 생성되는가 | `HOME`, `TMPDIR`, `XDG_CACHE_HOME` image-local, `DEPOT_TOOLS_UPDATE=0`, `GIT_TERMINAL_PROMPT=0`, 제한 PATH를 보고서로 검사했다. 실제 depot_tools 실행은 아직 안 했다. |
| 16 | profile 규칙 변경이 보고서에서 식별되는가 | write/network profile SHA-256과 mode flag를 결과 JSON에 기록하고 verifier가 hash를 대조한다. |
| 17 | target이 새 session으로 분리되어 process group 종료를 벗어나는가 | 두 profile mode에서 probe child가 새 SID/PGID를 얻었고 supervisor가 그 PID를 종료 요청한 뒤 survivor 0을 기록했다. |
| 18 | child 종료 뒤 좀비·잔존 process를 성공으로 보고하는가 | 종료 뒤 process table을 다시 보고 `finalSurvivors=[]`, `noTrackedOrGroupProcessesRemain=true`일 때만 success다. 이 2개 probe가 모든 process를 포괄하지는 않는다. |
| 19 | reserve preflight 또는 report 기록 실패가 success로 끝나는가 | threshold injection은 target 실행·report 생성 전에 거부됐다. report path write failure는 runner exit 1, 요약 exit 1, 잔존 process 0이다. |
| 20 | 좁은 control을 실제 Chromium/tool 보안 보장으로 포장하는가 | 이 검토는 64 MiB 통제 image의 특정 command만 다뤘다. broad `file-read*`, 모든-host egress, deprecated `sandbox-exec`, sample 사이 race, 실제 fetch/hooks/GN/build 미실행을 명시한다. |

## 판정

보정된 supervisor는 두 profile mode를 구별하고 user-data 경로·환경 변수·process 정리 실패를 숨기지 않는다. 이 로직과 control 결과는 host diagnostic 범위에 한정된다. outbound는 모든 host에 열려 있고 읽기 권한도 deny 목록 밖에서는 넓다. pinned Chromium 도구를 실행하기 전에 새 mount에서 controls를 다시 실행하고 hook command inventory를 검토해야 한다. 실제 Chromium fetch나 build를 이 pass가 승인했다고 보지 않는다.
