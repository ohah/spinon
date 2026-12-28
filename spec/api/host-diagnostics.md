# JS 실행 환경 진단

**제안 0.1.0-draft** · 첫 공식 지원 버전 미정 · [로컬 CLI](cli.md) 숫자 버튼과 문서 앱 대상

## 사용 예

`bun run spinon create example`로 시작해 App.jsx를 다음과 같이 바꾼다. 개발 환경 설정 후 `bun run spinon dev --project example --platform android --json`을 실행한다. web과 ios도 같은 명령의 platform만 바꾼다.

```jsx
export default function App() {
  const value = window.document ? 42 : 0;
  return <button>{value}</button>;
}
```

Chrome은 42를 표시한다. 모바일 개발 세션은 App.jsx 2행 17열에 api가 window인 host-warning을 남기고, 해당 줄에서 발생한 runtime-error에는 candidates 배열에 window를 넣는다. `bun run spinon logs --project example --platform android --json`으로 확인한다.

## 실행 위치와 지원 경계

| 항목 | 웹 | Android·iOS의 첫 모바일 호스트 |
| --- | --- | --- |
| execution | browser, 브라우저 문서에서 실행 | spinon-js-runtime, [세션의 JS 작업자](../../crates/spinon-runtime/src/session.rs)에서 실행 |
| window, open, location, history, 탭·페이지 탐색 | 브라우저 정책에 따름 | 미지원 |
| Worker, SharedWorker, 서비스 워커 | 브라우저의 기능과 보안 컨텍스트에 따름 | 미지원. JS 작업자는 앱이 만드는 Worker와 별개다. |
| canvas, OffscreenCanvas, WebGL, WebGPU | 브라우저와 장치에 따름 | 앱에서 사용할 수 없다. 내부 UI의 GPU 렌더링과 별개다. |
| XMLHttpRequest, requestIdleCallback, cancelIdleCallback | 브라우저 구현을 따름 | 직접 참조 경고, 현재 미지원 |
| navigator.geolocation, mediaDevices, clipboard, share, canShare | 브라우저의 보안 조건과 권한을 따름 | 직접 참조 경고, 현재 미지원 |
| Node 내장 모듈, process, Buffer, fs, setImmediate | 미지원 | 미지원 |
| 앱 코드의 UI 스레드 지정 | 별도 설정 없음 | 미지원 |

[브라우저 API 판정](../internal/evidence/j16-browser-apis-2026-12-28/README.md)은 현재 제외와 후속 검토 사유를 구분한다. 예를 들어 navigator.clipboard를 직접 쓰면 Android·iOS는 해당 위치의 browser-global 경고를 기록한다. 전역이 없을 때도 안전한 단순 확인인 `typeof globalThis.navigator?.clipboard`는 제외한다. `typeof navigator.clipboard`는 navigator 자체가 없을 때 실패할 수 있어 경고한다. 앱 권한은 추가하지 않는다.

## 동작과 실패

- [검사기](../../packages/cli/src/boundary.mjs)는 프로젝트 내부 JS·JSX·TS·TSX 모듈과 Vue·Svelte 컴포넌트 스크립트를 변환 전에 구문과 유효 범위로 검사한다. 지역 변수·타입·문자열·주석과 단순 typeof 존재 검사, 빌드 상수 process.env.NODE_ENV는 제외한다. 직접 전역 이름과 globalThis의 고정 속성, navigator.serviceWorker와 navigator.gpu, JSX canvas, document.createElement의 리터럴 canvas 등을 검사한다.
- build의 JSON과 report.json은 execution과 최대 64개의 diagnostics를 반환한다. 경고는 kind가 browser-global 또는 node-global이며 api, 프로젝트 상대 file, 1부터 시작하는 line·column을 포함한다. 긴 경로나 제어 문자가 있는 이름은 file이 null이다. dev는 세대별로 built·reloaded 다음에 host-warning을 보낸다. profile의 빌드 기록에도 execution을 남긴다.
- 두 대상 모두 정적 import·재수출, 고정 문자열 import()·require()에서 확인한 Node 내장 모듈은 node-module로 거부한다. BUILD 종료 6이며 실행 중에는 build-error로 남기고 기존 성공 세대를 유지한다. 전역 참조는 조건문이나 대체 구현이 있을 수 있어 빌드를 막지 않는다.
- 예외의 candidates는 같은 빌드와 같은 원본 파일·행에 있는 경고의 API 후보 목록이다. 경고와 예외의 인과관계를 보장하지 않는다. 저장으로 새 세대를 만들면 후보를 다시 계산한다. 키보드·터치·접근성 의미는 바꾸지 않는다.
- 문자열 계산, 간접 별칭, 실행 경로, 외부 의존성, 가상 모듈, 파서가 처리하지 못한 구문과 잘린 경고는 확인하지 못할 수 있다. 경고가 없다는 사실로 호환성을 판정할 수 없다. 보안 격리 기능으로 사용할 수 없다.

[실제 세 대상과 고정 입력](../internal/evidence/j17-host-boundary-2026-12-28/README.md) · 2026-12-28 첫 계약. 이전 명령의 출력에 필드를 추가하며 기본 실행 동작은 유지한다.
