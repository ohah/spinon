# D06 · Android 표면 연결 기록의 불일치 처리

2026-12-31 KST · 0.1.0-draft · [사전 판정](../../../../plan/d06-attach-exit.md) · [검사기](../../../../packages/cli/scripts/lifecycle/attach/verify.mjs) · [회귀 검사](../../../../tools/conformance/check.test.mjs)

## 관찰

- [25baedcea의 첫 CI](https://github.com/ohah/spinon/actions/runs/52957601932/attempts/1)에서 Ubuntu 24.04.5 x64의 Node 24.20.0이 [기록 변형 하나를 검사하다가 제한 시간 30초를 넘겼다](ci.log). 검사 전체의 소요 시간은 32.18초였다. 이 로그로는 해당 변형의 번호와 Linux 스레드 상태를 알 수 없다.
- 같은 커밋에서 Node 24.20.0, macOS 26.5.1 arm64로 [다섯 차례](before.log) 실행했다. 처음 네 차례는 통과했고 다섯 번째에 같은 검사와 호출 위치에서 ETIMEDOUT이 발생했다. 정지한 동안 임시 입력과 [원본](../s11-android-attach-2026-12-31/README.md)을 비교했을 때 vite/home/home.json만 달랐다. 로컬 로그에서 사용자 설치 경로는 `<node>`로 줄였다.
- [로컬 프로세스 표본](sample.log)은 같은 실행의 주 스레드와 V8 작업 스레드다. 1초 동안 3밀리초 간격으로 관찰한 270개 표본에서 주 스레드는 처리되지 않은 예외를 보고한 뒤 Node 종료 중 작업 스레드가 끝나기를 기다렸다. 작업 스레드는 기본 코드 컴파일 중 가비지 컬렉션을 기다렸다. Linux에서 같은 스레드 상태가 발생했는지는 확인하지 못했다.

## 변경과 검증

기록의 검증 값이 다르면 검사기가 AssertionError를 직접 보고하고 process.exitCode를 1로 설정한다. 오류 출력과 종료 후속 처리는 Node에 맡긴다. 다른 예외는 다시 던진다. 원본, 불일치의 판정 조건, 30초 제한과 종료 값은 그대로다.

- 복귀 동작의 첫 터치 지점을 1만큼 옮긴 뒤 uncaughtExceptionMonitor로 관찰한다. 변경 전에는 처리되지 않은 예외를 관찰했다. 변경 후에는 성공 출력 없이 AssertionError와 종료 값 1을 얻었고 감시자는 호출되지 않았다. JSON을 깨뜨리거나 파일을 지웠을 때는 각각 SyntaxError와 ENOENT를 감시자가 관찰했다.
- [변경 후 연속 10회](after.log) 모두 위 세 입력과 기존 24개 변형을 거절하고 대조군과 복원본을 확인했다. 기존 검사는 원본을 복원할 때 파일 지문과 실행 결과를 다시 확인한다. 이 실험은 기록 비교기의 종료 경로만 확인한다. Android 앱과 실제 표면 연결을 다시 실행하지 않았다.

```sh
node --test --test-name-pattern='Android (화면 연결 기록의 불일치|표면 연결 요청과 응답)' tools/conformance/check.test.mjs
node packages/cli/scripts/lifecycle/attach/verify.mjs spec/internal/evidence/s11-android-attach-2026-12-31
```
