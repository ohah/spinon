# R12 · J01 내장 V8과 첫 React 번들의 의존성

2026-12-27 KST에 [사전 기준](../../../../plan/r12-js-compat.md)에 따라 측정했다. 호출 가능한 API를 추가하지 않은 조사다. [재실행 절차](../../../../spikes/js-compat/README.md)와 [고정 의존성](../../../../spikes/js-compat/bun.lock)을 함께 둔다.

**결론**　React 19.2.8의 버튼을 Vite 8.3.1로 빌드하면 모바일 번들 로드는 성공하지만 현재 V8 호스트에서 첫 작업을 예약할 때 실패한다. 입력에 필요한 가장 작은 시험 조합은 타이머 두 함수와 엔진의 Date다. 제품 타이머·스레드·React 어댑터의 구현은 J02·J03·S03·S05에서 추적한다.

## 실행 환경과 원본

| 대상 | 원본 | 범위 |
| --- | --- | --- |
| iPhone 17 Pro, iOS 26.2 시뮬레이터 ARM64 | [결과](ios.json) · [GN](ios.gn) | 실제 스피논 C++ 어댑터로 15개 사례 |
| Android API 37, spinon_api37_1_compat16k AVD ARM64 | [결과](android.json) · [GN](android.gn) | 같은 15개 사례, iOS와 모든 행 일치 |
| Chrome 159, agent-browser 0.31.1 | [결과](web.json) | React DOM 19.2.8 버튼을 실제 클릭해 0 → 1, unmount 후 자식 0개. MessagePort의 postMessage 2회 관찰 |
| Node 24.20.0, Bun 1.4.2 | [격리 Context](node.json) · [회귀 검사](tests.log) | 17개 통과. Node의 전역 환경과 분리해 실행 |

두 모바일은 [V8 리비전](../../../../tools/v8/v8-revision.txt) `7b50b62cb18f28617959e8452e2cd18195b38bcf`, 런타임 `15.6.0 (candidate)`와 [스피논 연결 코드](../../../../native/v8/src/spinon_v8.cc)를 사용했다. GN은 양쪽 모두 i18n·WebAssembly·Temporal·jitless를 껐다. 정적 라이브러리 SHA-256은 iOS `7a3e24607ea7b419d3fd858c35c094a566660f9d3112015487fa010d99e99815`, Android `e0288be05fdedd7b5bed945dc446f7ec7dc11454034d0efc3dfe297d32cd7813`이다. iOS 실기기 JIT 제한은 R02에서 별도로 검증한다.

## 언어 기능과 호스트 API

| 분류 | 관측 |
| --- | --- |
| Promise | 동기 구간 sync → end 뒤 reaction → chained가 다음 평가 전에 끝났다. 호스트가 노출하는 queueMicrotask는 양쪽 모바일에서 없었다. |
| Map, Set | 키 중복 시 Map은 첫 자리의 값만 after로 교체했고 NaN 키는 두 번째에 남았다. Set의 결과는 a, b였다. |
| ArrayBuffer, DataView, Uint8Array | 동일 버퍼에 쓴 32비트 값의 바이트는 18, 52, 171, 205였다. |
| Date, globalThis | UTC 시각은 `2025-01-02T03:04:05.006Z`였고 일반 스크립트의 최상위 this는 globalThis와 같았다. |
| Intl과 로케일 | ICU 국제화를 끈 모바일에는 Intl이 없었다. 같은 ko-KR·UTC 요청이 모바일에서 `Thu Jan 02 2025`, Chrome과 Node에서 `2025. 1. 2.`로 나왔다. 모바일 대체 문자열과 시간대는 환경에 따라 달라질 수 있다. |
| 호스트 표면 | 모바일의 document는 제한된 façade다. console.log의 함수 존재만 확인했다. 로그 전달은 미측정이다. window, 타이머, performance, MessageChannel, MessagePort, Worker, requestAnimationFrame, URL, TextEncoder, AbortController, fetch는 없었다. |

## 전이 의존성과 작업 큐

[동일한 카운터](../../../../spikes/js-compat/counter.jsx)를 ES2022 단일 IIFE 두 개로 각각 빌드했다. 각 결과의 bundles에는 최종 코드 해시와 모듈, 자유 식별자가 있다. 이름을 읽는 코드와 실행에 필수인 호출은 구분한다. 자유 식별자 분석은 동적 속성 접근을 모두 열거하지 않는다.

| 빌드 또는 조건 | 확인한 동작 |
| --- | --- |
| 웹 | react-dom/client → scheduler 0.27.0. document, navigator, queueMicrotask, FormData, matchMedia 등 웹 전용 참조가 있다. 클릭 결과는 해당 분기 전체의 실행 증거로 쓰지 않는다. |
| 모바일 | react-reconciler 0.33.0 → 같은 scheduler production 모듈. react-dom이 빠졌다. process.emit, window.ErrorEvent, reportError, 개발자 도구 훅 등은 조건부다. process 없이 실행했다. 오류 전달과 AbortController 대체 경로의 동등성은 미검증이다. |
| 작업 큐 없음 | mobile-bare와 scheduling-bare 모두 `TypeError: localSetTimeout is not a function`. 번들 로드 후 작업을 예약할 때 발생한다. |
| 시험 큐 | setImmediate가 있으면 이를 먼저 사용하고, 없으면 MessageChannel, 둘 다 없으면 setTimeout을 썼다. 각 경로에서 메모리 버튼은 0 → 1 → 제거됐다. 모바일 앱 화면·OS 터치 증거는 포함하지 않는다. |
| 지연과 취소 | 8ms 뒤의 작업보다 3ms 뒤의 작업을 나중에 등록하면 기존 예약을 취소하고 3ms 뒤 실행한 뒤 나머지 5ms를 다시 예약했다. 채널만 주면 지연 시 localSetTimeout, 해제 함수를 빼면 재예약 시 localClearTimeout 오류가 났다. |
| 우선순위·양보 | 취소한 함수는 빠지고 입력 → 일반 → 이어지는 작업 순으로 호출됐다. performance.now 또는 Date.now 대체 경로의 가상 시각을 0, 4, 5ms만큼 진행하면 양보 판단은 거짓, 거짓, 참이었다. 5ms는 scheduler의 실험 버전에서 관찰한 값이다. |

[내부 큐 설계](../../0006-js-task-scheduler.md)의 Isolate 소유자와 우선순위를 유지해야 한다. React 작업의 재예약을 같은 스택에서 즉시 재호출하면 입력·취소 기회를 잃는다. 다음 작업으로 돌려서 대기 우선순위를 다시 고르는 동작과 백그라운드·종료 처리는 실제 런타임에서 검증해야 한다. 이 조사에서는 Worker나 네트워크 API를 추가하지 않았다. 카운터와 의존 번들에서 Fetch가 필요하지 않았으며 [NetworkHost 제안](../../../0003-web-surface.md#fetch-호스트-api-제안), J06·J07은 열려 있다.
