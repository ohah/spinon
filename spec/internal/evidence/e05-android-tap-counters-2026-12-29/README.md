# E05 · 단일 탭 거절과 만료

2026-12-29 · [구현 전 기준](../../../../plan/e05-android-tap-counters.md) · [집계 위치](../../0006-js-task-scheduler.md#android의-단일-탭-통계)

[이전 입력](../e05-android-inputs-2026-12-29/README.md)에서 클릭이 남지 않은 다섯 건을 구분하려고, 같은 입력을 개발 앱 네 개에서 다시 실행했다. Android 17 ARM64 AVD에서 각 조합을 한 번씩 관찰했다. 각 단계의 값은 같은 Activity의 누계다.

| 단계 | 탭 | 직행 | 보류 | 용량 거절 | 만료 | 꺼냄 | JS 접수 | 화면 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 시작 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 시작 |
| ABCDE | 5 | 1 | 3 | 1 | 0 | 3 | 4 | ABCD |
| LBCDE 후 500ms를 넘겨 A | 11 | 2 | 7 | 2 | 3 | 4 | 6 | ABCDLA |
| B | 12 | 3 | 7 | 2 | 3 | 4 | 7 | ABCDLAB |

[기본 Vite](strict-vite/run.json), [기본 Rspack](strict-rspack/run.json), [가중 Vite](weighted-vite/run.json), [가중 Rspack](weighted-rspack/run.json) 모두 UI 최대 깊이 3, JS 최대 깊이 1이었다. 관찰할 때 잔여는 0이었다. 비활성 등으로 보내지 못한 경우, 순번 불일치와 취소는 모두 0이었다. JS는 presented 명령을 모두 회수했다. 이 입력에서 JS 정책을 바꾸어도 UI에서 거절된 탭을 복구하지 못한다. 새 관찰로 이전 실행의 개별 사건을 소급해서 판정하지 않는다.

```sh
node packages/cli/scripts/burst/verify-taps.mjs spec/internal/evidence/e05-android-tap-counters-2026-12-29
```

기존 검사에 더해 UI 계수와 PID 각 1개씩, Java 지문 두 개를 변경하거나 누락한 기록을 거절한다. [수집](../../../../packages/cli/scripts/burst/pressure.mjs)은 [기존 절차](../e05-android-inputs-2026-12-29/README.md)를 사용한다. 전용 에뮬레이터에서만 실행한다. UI 수치는 앱별 dump 한 줄에서 읽고 나머지 진단 내용은 보존하지 않는다. 두 단계의 동시 포화, 실제 OS 이벤트 수, 자연 빈도와 실기기 지연을 측정하지 않았다.
