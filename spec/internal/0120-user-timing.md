# 내부 인터페이스 0120 · 사용자 구간 기록

**0.1.0-draft** · J08 · [사전 판정](../../plan/j08-user-timing.md) · [세션 바인딩](../../native/v8/src/spinon_tasks.inc) · [구현](../../native/v8/src/spinon_user_timing.inc) · [실행](evidence/j08-user-timing-2026-12-28/README.md)

[세션 시계](0090-scheduler-clock.md)를 설치한 V8 컨텍스트가 목록 한 개를 소유한다. 별도 실행 스레드는 만들지 않는다. 웹은 [User Timing](https://www.w3.org/TR/user-timing/)과 [Performance Timeline](https://www.w3.org/TR/performance-timeline/)의 브라우저 구현을 쓴다.

```js
performance.mark("입력", { startTime: 12, detail: { count: 2 } })
performance.mark("저장", { startTime: 21 })
const elapsed = performance.measure("확인", "입력", "저장")
console.log(elapsed.duration) // 9
performance.clearMarks()
performance.clearMeasures("확인")
```

- performance.mark(name, options)는 시점과 0인 길이를 가진 PerformanceMark를 등록하고 반환한다. startTime 생략 시 내부 now를 읽는다. new PerformanceMark로 직접 만들면 등록되지 않는다.
- performance.measure(name, startName, endName)은 시점 이름으로 PerformanceMeasure를 만든다. 생략한 양끝은 세션 원점과 현재다. 두 번째 인수에 객체를 주면 start와 end는 시점 이름 또는 밀리초다. duration과 한쪽 경계로 다른 경계를 계산할 수 있다. 명시한 시각은 음이 아닌 유한한 수다. 음수 차이와 역산한 음수 시작값은 Chrome 관찰과 같이 보존한다. 생성자 직접 호출은 지원하지 않는다.
- getEntries(), getEntriesByType(type), getEntriesByName(name, type?)은 시작 시각 오름차순, 동률은 등록 순서로 정렬한 새 배열을 반환한다. 이름 해석은 이 순서의 마지막 mark다. clearMarks(name?)와 clearMeasures(name?)는 해당 종류의 동명 기록, 이름이 없으면 그 종류 전체를 지운다. 반환 객체의 공통 속성은 name, entryType, startTime, duration이다.
- detail은 생략 시 null이다. 문자열, 수, 불리언, 일반 객체와 배열을 입력 시점에 복사한다. 순환과 중복 참조는 복사본 안에서 유지한다. 함수와 특수 내장 객체 등은 DataCloneError다. 구조화 복제 전체를 구현하지 않는다. 입력 객체의 접근자는 실행될 수 있다.
- 수신자·필수 인수·수치·옵션 조합 오류는 TypeError, 없는 시점은 SyntaxError인 DOMException이다. 한도 초과는 QuotaExceededError다. 세션당 두 종류 합계 1,024개, 이름 1,024 코드 단위, detail당 문자열과 키 합계 4,096 코드 단위, 필드 128개, 배열 길이 128, 깊이 32다. 실패한 호출 자체는 항목을 추가하지 않는다. 접근자 안의 별도 호출은 독립적으로 반영된다.
- 타이머 보류 중에도 기존 시점과 단조 시계는 유효하다. 종료 후 새 세션의 원점과 목록은 독립적이다. 앱 전환과 실제 기기 절전을 구분한다. 장치 절전 포함 여부는 보장하지 않는다. 탐색·자원 항목, navigationId, PerformanceObserver와 브라우저 프로토타입 전체의 호환은 범위 밖이다.
