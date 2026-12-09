# C11.4 Blink GridSet 계획 pass06: 고정 GN 프로필·resource gate 검토

**검토 대상 plan SHA-256:** `712168ccb38784f059264fbc7a08293be05612584faea3487f78ba0dd52f15de`

| # | 적대적 관점 | 결과 |
|---:|---|---|
| 1 | 검토 대상 plan bytes가 기록한 SHA-256과 일치하는가 | 검토 직전 파일에서 같은 해시를 계산했다. |
| 2 | `target_os`와 `target_cpu`가 현재 host와 다른가 | pinned GN 기본 설정과 현재 arm64 Mac에 맞춰 `mac`·`arm64`로 고정했다. |
| 3 | GN 인자 이름·형식이 pinned revision에서 유효한가 | `BUILDCONFIG.gn`과 공식 pinned macOS 문서에 있는 인자만 사용한다. |
| 4 | Debug와 component 설정이 서로 모순되는가 | pinned macOS 문서는 Debug를 기본 component 구성으로 설명하고, 둘을 명시값으로 고정한다. |
| 5 | `symbol_level = 1`이 stack 진단 목표를 훼손하는가 | pinned macOS 디버깅 안내가 최소 backtrace 심볼 수준으로 설명한다. 상세 sizing 값은 trace event에 직접 기록한다. |
| 6 | Debug 구성의 작은 코드 최적화 차이를 Chrome 결과와 혼동하는가 | Content Shell은 원인 관측 도구이고 Chrome oracle는 별도 실행물로 계속 유지한다. 성능 비교나 동등한 최적화라는 주장은 하지 않는다. |
| 7 | branded/official 설정이 내부 PGO·Google 자원 의존을 끌어오는가 | `is_official_build=false`, `is_chrome_branded=false`를 명시해 Chromium 개발 빌드로 제한한다. |
| 8 | target label이 macOS에서 실제 app bundle을 가리키는가 | pinned `content/shell/BUILD.gn`에 macOS `content_shell` app bundle 정의가 있다. |
| 9 | output path가 source나 기존 artifact와 충돌하는가 | `out/C11BlinkObserve`를 별도 출력 경로로 고정하고 pinned source checkout 바깥에는 쓰지 않는다. |
| 10 | `GN args`가 resource 예산 표본과 실행 manifest에서 달라질 수 있는가 | 고정 profile을 plan에 기록하고 후속 manifest에 실제 `args.gn` bytes와 GN resolved args를 보존하도록 한다. |
| 11 | 다른 revision·OS의 source/DEPS 크기를 Mac target 예산으로 대입하는가 | 그런 수치를 대체 근거로 금지하며 동일 target byte 근거가 없음을 명시한다. |
| 12 | GN generation 전 source/DEPS checkout 공간이 누락되는가 | 전체 source와 DEPS checkout bytes를 별도 예산 입력으로 남긴다. 미측정이라 fetch는 계속 차단된다. |
| 13 | object files·link scratch를 빼고 최종 output만 peak로 세는가 | clean build peak intermediate와 output을 요구하며 현재 값을 만들지 않았다. |
| 14 | baseline·계측 binary와 trace를 동시에 보존하는 중복 공간이 빠지는가 | retained artifacts·trace의 크기를 각각 예산화하도록 남겼고, 현재는 미측정으로 표시한다. |
| 15 | local free reserve가 이름만 있고 숫자가 없는가 | **미해결 gate 입력**이다. target 실측 없이 임의 숫자를 만들지 않았으며 fetch를 허용하지 않는다. |
| 16 | `df` free와 APFS container free를 더해 이중 계산하는가 | 각각 별도 계층 수치로 기록하고 합산하지 않는다. |
| 17 | host snapshot이 오래된 pass02를 현재 실행값처럼 재사용하는가 | pass03 측정 시각과 원시 KiB·byte 수치를 추가하고 plan 링크를 갱신했다. |
| 18 | 자원 확인 도중 실제 Chromium checkout이나 빌드가 시작됐는가 | 이번 작업은 pinned 문서와 소규모 설정 정의만 읽었다. repo-local `build/`에는 Chromium checkout이나 `content_shell`이 없고 source fetch·GN·build는 실행하지 않았다. |
| 19 | worktree 정리가 Spinon source/evidence를 지웠는가 | Spinon에는 main 외 worktree가 없다. 다른 저장소의 이미 사라진 worktree에 대해서는 stale Git metadata만 prune했고 브랜치나 파일을 삭제하지 않았다. |
| 20 | 이 변경이 Grid 지원 완료, 원인 확정, 계약 버전 상승으로 확대되는가 | 계획의 관측 범위만 갱신한다. C11.4/C11 미완료, 공식 상태와 `0.1.0`은 그대로이며 resource gate는 닫혀 있다. |

## 판정

고정 GN profile과 현재 host snapshot의 계획 정합성은 통과했다. 그러나 같은 target의 source/DEPS bytes, clean build peak, 보존 artifact 크기와 수치로 정한 local reserve가 없어 fetch·GN generation·build는 승인되지 않는다. 다음 진전은 이 동일 pinned profile의 재현 가능한 byte 예산을 확보하는 것이며, profile이 바뀌면 plan hash와 20관점 검토를 새로 만든다.
