# E05 · iOS의 탭과 큐 상태

2026-12-29 · [비교 기준](../../../../plan/e05-ios-tap-counters.md) · [측정 지점](../../0006-js-task-scheduler.md#ios-시뮬레이터의-단일-탭-통계)

iPhone 17 Pro iOS 26.2 Simulator의 개발 앱을 조합마다 한 번씩 시작했다. 동일한 버튼 7개의 위치와 앱 이름을 읽고 idb의 단일 HID 스트림에 16ms 누름, 이어지는 버튼 사이 15ms 대기, 마지막 조합의 E와 A 사이 540ms 대기를 요청했다.

| 조합 | ABCDE | LBCDE 후 A | B | 제출 번호 |
| --- | ---: | ---: | ---: | --- |
| [기본 Vite](strict-vite/run.json) | 192 | 797 | 20 | 1 → 5 → 7 → 8 |
| [기본 Rspack](strict-rspack/run.json) | 190 | 802 | 25 | 1 → 5 → 7 → 8 |
| [가중 Vite](weighted-vite/run.json) | 241 | 805 | 26 | 1 → 5 → 7 → 8 |
| [가중 Rspack](weighted-rspack/run.json) | 203 | 823 | 28 | 1 → 5 → 7 → 8 |

표의 시간은 각 HID 호출 전체의 경과 밀리초다. 개별 탭의 도착이나 처리 시각은 알 수 없다. 화면과 통계는 각 묶음이 끝난 뒤에 읽었다. 네 조합 모두 시작 → ABCD → ABCDLA → ABCDLAB 순서였고 탭 12건 중 3건은 직행, 4건은 보류 뒤 전달, 2건은 용량 초과, 3건은 만료였다. UI 최대 깊이는 3, JS 최대 깊이는 1이었다. JS에서 presented 명령을 7건 접수하고 7건 회수했다. 중간 제출이 모두 보였는지, 실기기에서 두 정책의 지연이 같은지는 이 결과로 판정하지 않는다.

```sh
node packages/cli/scripts/burst/verify-taps.mjs spec/internal/evidence/e05-ios-tap-counters-2026-12-29 ios
```

새 실행에는 전용 시뮬레이터와 같은 기기에 연결한 idb 소켓을 지정한다. [수집기](../../../../packages/cli/scripts/burst/pressure.mjs)의 인수는 새 출력 경로, 기기 식별자, 번들러, 정책, 소켓 순서다. IDB_PYTHON에는 idb를 설치한 Python 경로를 지정한다. 기존 [Android 검사](../e05-android-tap-counters-2026-12-29/README.md)에서는 마지막 소켓 인수를 생략한다.
