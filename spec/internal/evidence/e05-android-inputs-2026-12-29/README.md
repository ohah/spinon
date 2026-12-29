# E05 · Android 입력 명령과 클릭 결과, JS 큐의 접수 횟수

2026-12-29 · 0.1.0-draft · [계획과 조건](../../../../plan/e05-android-input-counts.md) · [내부 계약](../../0006-js-task-scheduler.md#버튼-대기열에서-유효-기간이-지난-입력) · [앱](../../../../packages/cli/scripts/burst/App.jsx)

## 실행

macOS ARM64 · Node 24.20.0 · Rust 1.100.0 · JDK 17 · Android 17 API 37.1 ARM64 AVD · Vite 8.3.1과 Rspack 2.2.7 개발 앱. 한 번에 한 앱만 실행하는 전용 AVD를 사용한다. 기기 번호와 비어 있는 출력 경로를 넣는다. 각 폴더에는 세 입력 파일의 지문, 주입 시각, 접근성 트리에서 읽은 버튼과 결과, 같은 앱의 GPU 제출 정보, 화면 네 장이 있다. 공유할 때는 run.json과 숫자로 시작하는 네 PNG만 복사한다.

```sh
set -eu
mkdir "$out"
for policy in strict weighted; do
  for bundler in vite rspack; do
    node packages/cli/scripts/burst/pressure.mjs "$out/$policy-$bundler" "$avd" "$bundler" "$policy"
  done
done
node packages/cli/scripts/burst/verify-pressure.mjs "$out"
node packages/cli/scripts/burst/verify-pressure.mjs spec/internal/evidence/e05-android-inputs-2026-12-29
```

## 관찰

| 정책·번들러 | ABCDE 종료(ms) | LBCDE 종료(ms) | 이후 A 직전 대기(ms) | A 종료(ms) | 마지막 화면 |
| --- | ---: | ---: | ---: | ---: | --- |
| [기본 Vite](strict-vite/run.json) | 30 | 20 | 550 | 580 | [ABCDLAB](strict-vite/3.png) |
| [기본 Rspack](strict-rspack/run.json) | 30 | 30 | 540 | 580 | [ABCDLAB](strict-rspack/3.png) |
| [가중 Vite](weighted-vite/run.json) | 30 | 20 | 550 | 570 | [ABCDLAB](weighted-vite/3.png) |
| [가중 Rspack](weighted-rspack/run.json) | 30 | 30 | 540 | 580 | [ABCDLAB](weighted-rspack/3.png) |

시각은 각 묶음의 첫 명령 직전부터 측정한 값이다. 기기의 /proc/uptime 해상도는 10ms다. [수집기](../../../../packages/cli/scripts/burst/pressure.mjs)는 입력 묶음마다 1.5초 뒤 한 번씩 관찰했다. 클릭 결과는 시작 → ABCD → ABCDLA → ABCDLAB 순서다. 네 앱 모두 제출 프레임은 1·5·7·8이고 presented 접수와 회수는 각각 0·4·6·7이었다. script 한 건 외에 다른 출처의 명령은 없었다. 큐의 최고 깊이는 1이고 관찰 시점의 잔여, 실패, 용량 초과는 모두 0이다.

[재검사](../../../../packages/cli/scripts/burst/verify-pressure.mjs)는 기록마다 입력·시간 경계·장면·위치·레이블·정책·계수가 달라진 사례 12건을 거절했다. PNG는 파일 서명만 확인한다. 앱의 결과를 판정할 때는 트리의 텍스트와 제출 통계를 대조한다. 원본을 수집한 뒤 같은 검사를 수집기 종료 시에도 실행하도록 연결했다.

입력 명령 12건과 앱의 클릭 결과 7건 사이의 차이는 UI 보류 한도와 만료 조건에서 예상한 결과와 일치한다. OS가 실제 전달한 이벤트 수, 각 누락 원인, 순간 대기 시간, 두 정책의 응답성 우열이나 실기기 동작은 측정하지 않았다.
