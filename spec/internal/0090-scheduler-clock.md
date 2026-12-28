# 내부 인터페이스 0090 · 세션 경과 시간과 스케줄러 양보

**0.1.0-draft** · J03·J08 · [구현](../../native/v8/src/spinon_tasks.inc) · [비교 계획](../../plan/j03-scheduler-clock.md) · [결과](evidence/j03-scheduler-clock-2026-12-27/README.md)

```js
const start = performance.now();
setTimeout(() => {
  if (performance.now() < start) throw Error("세션 시계가 뒤로 이동했습니다");
}, 1);
```

- [0084의 장기 실행 세션](0084-runtime-tasks.md)에서 작업 API를 설치할 때 원점을 정한다. Android와 iOS는 타이머 기한과 같은 C++ steady_clock의 차이를 0.1ms 단위로 내림해 유한한 밀리초 Number로 반환한다. 연속 호출이 같은 값일 수 있다. 새 세션에서 원점을 다시 만들며 서로 다른 세션의 수치는 직접 비교하지 않는다.
- 수신 객체는 메서드를 설치한 performance여야 한다. 다른 수신자와 생성자 호출은 TypeError다. 운영체제의 벽시계 조정과 JS의 Date.now 교체는 경과 시간에 적용하지 않는다. 타이머 보류가 시계를 정지시키지 않는다. 실제 시스템 절전 시간이 포함되는지는 보장하지 않는다.
- Vite 프로덕션 빌드의 scheduler 0.27.0은 performance.now를 사용한다. Chrome은 MessageChannel을 쓰며 이 모바일 세션에는 setImmediate와 MessageChannel이 없어 타이머로 다음 작업을 예약한다. 작업 중 반환한 continuation을 새 호출에서 실행하므로 이미 등록한 마이크로태스크는 그보다 먼저 처리된다. 양보 시점은 해당 모듈의 정책이다. [보류·재개](0089-timer-lifecycle.md)는 모바일의 다음 타이머 선택에 적용한다.
- 이 경로는 [High Resolution Time](https://www.w3.org/TR/hr-time-3/) 중 단조 경과 시간만 참고했다. Window의 시간 원점, timeOrigin, PerformanceEntry, 정밀도 완화 정책 전반, MessagePort, Worker와 공개 API 적합성을 정하지 않는다.

## 문서 앱의 전환

[React 19.2.8 앱](../../packages/cli/scripts/scheduler-input.jsx)에서 호출하는 scheduler 0.27.0은 별도 호스트 스레드를 만들지 않는다. Vite 8.3.1과 Rspack 2.2.7의 프로덕션 조합에서만 [두 번의 전환과 대기 중 입력](evidence/j03-react-2026-12-28/README.md)을 비교했다. 이 조합으로 Worker나 모바일 MessagePort를 제공하지 않는다. 작업 실행 중 예외는 [비동기 오류 규칙](../api/task-errors.md)을 따르며 종료하면 남은 타이머는 폐기된다. 다른 스레드의 작업, 우선순위 간 지연 상한과 브라우저 작업 출처의 전순서는 보장하지 않는다.
