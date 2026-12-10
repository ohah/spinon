# C11.4 network·candidate evidence 동기화 PR 변경 검토

**기준:** `origin/main` `bd7cc462c5dcce4d35bee8efba9fcfa643f49650`
**검토 대상:** 기준 커밋과 이 PR의 계획·상태·로드맵·격리 및 후보 재생 근거 변경
**변경 patch SHA-256:** `fede1f528f5a7ae3e12bc312bd366e14adf988eafca529466610185bb48e3927` (이 검토 기록 파일 자체 제외)

| # | 실패 관점 | 검토 결과 |
|---:|---|---|
| 1 | Chrome 기준 scene 수가 잘못 합산되는가 | Chrome baseline `138,240` scenes와 track-list 수를 계획·로드맵에서 분리했다. |
| 2 | RuntimeSession 표본 수를 전체 corpus로 과장하는가 | `3,840`은 기존 RuntimeSession 표본으로 한정하고 전체 scene 수와 구별했다. |
| 3 | 후보 20개를 전체 표본으로 표현하는가 | 20개는 ±1 LayoutUnit 후보 subset이며 전체 재실행이 아니라고 반복 명시했다. |
| 4 | 후보 재생 결과를 재현 확인 이상으로 해석하는가 | 후보별 기록 actual과 재생 actual 일치만 주장한다. |
| 5 | 부호별 차이 분포가 증거와 맞는가 | verifier가 `+1 LU` 14개, `-1 LU` 6개를 확인한다. |
| 6 | Chrome expected와 Runtime actual의 역할이 뒤바뀌는가 | 후보 JSON, 기록 actual, 재생 actual, Chrome expected를 독립 필드로 대조한다. |
| 7 | 재생 로그의 출력 형식 때문에 후보 누락이 숨는가 | verifier가 sample index별 필수 후보와 중복·누락을 검사한다. |
| 8 | 원인 분석 완료로 오인하는가 | 원인 단계는 미확정이라고 plan·status·roadmap에 유지했다. |
| 9 | 전체 138,240 RuntimeSession matrix를 실행했다고 읽히는가 | 미실행을 명시했다. |
| 10 | 임시 진단 source를 제품 구현으로 오인하는가 | 임시 collector는 보존하지 않았고 제품 source는 hash로 복구 상태만 확인한다. |
| 11 | source restoration hash가 현 파일과 다를 수 있는가 | verifier가 세 source path의 고정 SHA-256을 재확인한다. |
| 12 | 저장된 로그만 믿고 verifier 성공을 오인하는가 | 검증기 결과와 raw candidate stdout을 별도 보존하고 실행 가능한 재검증 명령을 제공한다. |
| 13 | stdout 경로의 사용자 정보를 공개하는가 | Cargo 행의 절대 workspace 경로만 `$WORKSPACE`로 치환했으며 후보 기록은 유지했다고 설명한다. |
| 14 | 64 MiB control을 Chromium 용량 근거로 오인하는가 | 작은 APFS image는 경계 제어에만 해당하며 source·DEPS·build peak 측정이 아니라고 썼다. |
| 15 | 52 GiB image가 실제 생성된 것으로 읽히는가 | 생성하지 않았다고 명시했다. |
| 16 | image 내부/외부 쓰기 control이 누락되는가 | image 안 쓰기 성공과 밖 쓰기 거부를 evidence verifier가 확인한다. |
| 17 | 알려진 경로 read denial을 전 host read 보호로 확대하는가 | `(allow file-read*)` 잔여 위험과 deny-list 밖 host 경로의 한계를 명시했다. |
| 18 | 네트워크 profile이 목적지 allowlist로 오인되는가 | outbound가 모든 host에 열리고 destination allowlist가 없다고 썼다. |
| 19 | inbound 연결 불허를 packet-tested로 과장하는가 | inbound allow 규칙 부재와 packet test 미실행을 구분했다. |
| 20 | DNS·HTTPS 결과가 서로 다른 profile인데 혼동되는가 | write-only의 DNS 실패와 명시 outbound profile의 HTTPS 200을 대조해 기록한다. |
| 21 | profile/runner flag mismatch가 target을 실행하는가 | 두 mismatch control 모두 target 시작 전에 거부된다는 보고를 verifier가 확인한다. |
| 22 | subprocess가 host secrets나 사용자 cache를 상속하는가 | 고정 10-variable env, image 내부 HOME/TMP/XDG, credential env 미전달 결과를 기록한다. |
| 23 | 제한된 env 결과가 전체 process sandbox를 증명하는가 | env control과 filesystem/network 제한을 분리하고 sandbox 보장을 과장하지 않는다. |
| 24 | detached child 결과를 모든 process 추적 보장으로 부르는가 | 정확히 관측한 새 session child control에 한정하고 짧은 process·daemon 한계를 썼다. |
| 25 | sampled monitor가 순간 peak을 놓칠 수 있는가 | process/resource sampling 간격 및 순간 peak 한계를 계획에 명시했다. |
| 26 | report output 실패 후 성공으로 종료하는가 | report write failure fail-closed 및 잔존 process 0을 verifier가 확인한다. |
| 27 | 기존 host reserve sample을 현재 자원 상태로 취급하는가 | 이전 pass04 수치는 과거 sample로 남기고 새 image 전 host 재측정을 요구한다. |
| 28 | Chromium fetch·sync·CIPD hook·GN·build가 이미 실행된 것으로 쓰는가 | 전 단계 미실행을 evidence, 상태, 공개 roadmap에 맞춰 기록했다. |
| 29 | hook 실행 전에 공급망 command inventory가 있는가 | pinned DEPS·hook·CIPD 선언 inventory 검토를 fetch 이후 별도 gate로 둔다. |
| 30 | 상태/API/계약 버전 또는 완료 수치가 잘못 올라가는가 | API 없는 조사로 분류하고 C11.4 미완료, `78/214`, 계약 `0.1.0`을 유지한다. |

## 판정

이 변경은 조사 계획과 증거 동기화이며 CSS 지원 기능 구현이나 Chromium build 완료가 아니다. 제한된 64 MiB host controls와 후보 20개 재생은 verifier로 통과했지만, broad outbound·broad file-read·deprecated `sandbox-exec` 위험은 남는다. 새 image에서 host 자원과 profile/process control을 다시 확인하기 전에는 다음 acquisition 단계로 넘어가지 않는다. 이 검토 파일 자체는 위 patch hash 산정에서 제외하고, 최종 PR 변경에는 포함한다.
