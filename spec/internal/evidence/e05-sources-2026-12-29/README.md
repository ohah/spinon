# 출처별 명령 계수와 대기열 포화

2026-12-29 · 0.1.0-draft · [구현 전 기준](../../../../plan/e05-task-sources.md) · [내부 계약](../../0006-js-task-scheduler.md#명령-출처와-포화-조회) · [실행별 결과](summary.json)

## 두 가상 기기의 실제 V8 실행

[기존 혼합 입력](../../../../spikes/js-compat/weighted/main.cc)에 조회만 더했다. Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 고정 V8, Rust 1.100.0의 릴리스 정적 라이브러리, C++20으로 실행했다. [바이너리](v8/programs.sha256)와 [순서·시각](v8/starts.txt)을 남겼다. 아래 번호는 먼저 실행 중인 작업을 취소한 뒤 접수된 64건 중 JS가 처음 배경 등급의 명령을 실행한 순서다.

| 실행 환경 | 엄격한 우선순위 | 가중 순환 |
| --- | --- | --- |
| Android | [59](v8/android-strict-1.txt), 59, 59, 59, [58](v8/android-strict-5.txt) | [13](v8/android-weighted-1.txt), 13, 13, 13, 13 |
| iOS | [59](v8/ios-strict-1.txt), 59, 59, 59, 59 | [13](v8/ios-weighted-1.txt), 13, 13, 13, 13 |

- 매 실행의 시작·포화·재개 후 세 표본을 접수 순번, 거절된 호출자의 등급과 JS가 직접 증가시킨 번호로 대조했다. 65건은 입력 등급 42, 일반 16, 배경 7로 제출한 스크립트다. Android 엄격 우선순위 5회차는 일반 등급의 47번 호출자가 거절됐다. 제출 스레드의 실행 시각이 다를 수 있어 마지막 호출자가 거절된다고 가정하지 않는다.
- 먼저 실행하던 스크립트 한 건을 포함해 포화 시 수락 65, 꺼냄 1, 대기 64, 포화 거절 1이었다. 취소된 작업의 반환값은 -8이다. 완료된 JS 콜백 64건과 재개 뒤 추가한 1건을 확인했다. 마지막에는 수락과 꺼냄이 각각 66, 대기 0이었다. 표본마다 별도 진단 작업이 들어가지 않는다. 호출자와 소유 스레드, 콜백 소유권과 등급 내 FIFO도 검사했다.
- C에서 널 세션과 널 버퍼, 길이 0, 한 바이트 부족과 NUL까지 맞춘 버퍼를 확인한다. [거짓 자료 검사](../../../../spikes/js-compat/weighted/check.test.mjs)는 수치·순서·누락·계약 버전이 다른 자료를 거부한다. [Rust 검사](../../../../crates/spinon-runtime/src/session/scheduler/sources/tests.rs)는 입력의 실제 분류와 잠금 경합, 실패 회수와 타이머를 확인한다. 별도 버튼·프레임·설정·전송 테스트에서 해당 출처도 확인한다.
- 두 선택기의 차이는 이 유한 입력의 실행 순서다. 물리 터치 수, 대기 시간 보장, 여러 단계의 전체 대기량이나 실기기 응답 속도를 측정한 결과로 쓰지 않는다.

## 재현

저장소 루트에서 고정 V8의 SPINON_V8_DIR와 Android SDK, NDK, Xcode 도구를 설정한다. 전용 기기 집합의 SPINON_SIM_DEVICE_SET, 실행 중인 avd와 sim 식별자, 아직 없는 두 출력 폴더를 사용한다.

```sh
bash spikes/js-compat/weighted/build.sh "$bin"
bash spikes/js-compat/weighted/run.sh "$bin" "$raw" "$avd" "$sim" --sources
node spikes/js-compat/weighted/sources.mjs "$raw"
node --test spikes/js-compat/weighted/check.test.mjs
d=spec/internal/evidence/e05-sources-2026-12-29
node spikes/js-compat/weighted/sources.mjs "$d/v8" | cmp - "$d/summary.json"
```
