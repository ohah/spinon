# E05 · 두 Isolate가 실행 스레드를 공유할 때의 대기

2026-12-29 · [비교 계획](../../../../plan/e05-isolates.md) · [실험 코드](../../../../spikes/js-compat/isolates/main.cc) · [소유권 계약](../../0006-js-task-scheduler.md#두-isolate의-실행-스레드) · [집계](results.json)

macOS ARM64에서 V8 7b50b62cb18f28617959e8452e2cd18195b38bcf를 사용했다. Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator다. [Android](android.gn)와 [iOS](ios.gn) 양쪽 모두 JITless를 끈 실험 빌드다. [실행 파일 지문](programs.sha256)과 [시작 순서](starts.txt)를 보관했다. 모드별로 새 프로세스 5개를 실행했고 먼저 실행할 모드를 매회 바꿨다.

| 환경·실행 방식 | B 작업을 보내기 직전부터 완료까지(µs) | A 취소 요청부터 평가 반환까지(µs) | 원본 |
| --- | ---: | ---: | --- |
| Android 전용 | 70–235 | 19–128 | [1](android-dedicated-1.json) [2](android-dedicated-2.json) [3](android-dedicated-3.json) [4](android-dedicated-4.json) [5](android-dedicated-5.json) |
| Android 공유 | 121,647–123,440 | 20–23 | [1](android-shared-1.json) [2](android-shared-2.json) [3](android-shared-3.json) [4](android-shared-4.json) [5](android-shared-5.json) |
| iOS 전용 | 6–31 | 85–275 | [1](ios-dedicated-1.json) [2](ios-dedicated-2.json) [3](ios-dedicated-3.json) [4](ios-dedicated-4.json) [5](ios-dedicated-5.json) |
| iOS 공유 | 121,123–129,818 | 46–276 | [1](ios-shared-1.json) [2](ios-shared-2.json) [3](ios-shared-3.json) [4](ios-shared-4.json) [5](ios-shared-5.json) |

## 판정과 한계

- A와 B의 전역 이름은 같고 값은 다르다. 초기 작업은 각각 16개다. 공유하면 A1부터 B16까지 한 건씩 번갈아 실행됐다. 전용에서는 두 작업자 사이의 순서를 강제하지 않았다. JS 콜백은 [이름, 값, 스레드, 시작 기준 µs] 순서다. 20회 모두 콜백 38건씩을 확인했다. 다른 스레드의 동시 콜백은 기록할 자리를 먼저 확보한 순서로 남는다.
- A17의 진입을 확인한 뒤 B17을 넣고 120ms 후 A만 취소했다. 실제 대기는 [집계](results.json)의 waitUs다. 전용 실행에서는 B17이 모두 취소 전에 끝났다. 공유한 경우에는 A가 중단돼 반환한 뒤에만 B17이 실행됐다. 각 회차에서 종료 요청을 보낸 스레드는 소유자와 달랐다. A18 실행과 해제, B18, 새 Isolate C1과 해제, B19와 해제가 모두 성공했다.
- RSS는 스레드 생성 전, 두 Isolate의 초기 작업 뒤, 소유 스레드를 정리한 뒤의 프로세스 관측값이다. Android는 statm의 두 번째 열과 실제 페이지 크기, iOS는 mach_task_basic_info의 resident_size를 썼다. 종료 시 플랫폼이나 할당자가 계속 보관하는 메모리까지 포함한다. 메모리 절감이나 누수에 대한 결론을 내리지 않는다.
- [검사기](../../../../spikes/js-compat/isolates/check.mjs)는 실행 방식, 제어·평가·해제 소유권, 큐 순서, 취소와 재개, 복구 뒤 다른 전역 재사용 등 [잘못된 기록 15종](../../../../spikes/js-compat/isolates/check.test.mjs)을 거부한다. 실험 큐 두 개와 실제 V8 경계만 사용했다. Rust 세션과 화면 합성, 실기기, 앱 간 성능은 검증하지 않았다.

## 재현

저장소 루트에서 V8 경로와 Android SDK, 전용 가상 기기를 지정한다. 기록 경로는 새로 만들어야 한다.

```sh
bash spikes/js-compat/build-engine.sh "$bin" --isolates
bash spikes/js-compat/isolates/run.sh "$bin" "$out" "$avd" "$udid"
node spikes/js-compat/isolates/check.mjs "$out"
node --test spikes/js-compat/isolates/check.test.mjs
```
