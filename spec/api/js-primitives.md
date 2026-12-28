# JS 기본형 제안

**0.1.0-draft** · J05 · 첫 지원 버전 미정 · 미출시

브라우저 전역과 모바일 지속 V8 세션에서 직접 호출한다. Vue 3.5.48 문서 앱을 Vite 8.3.1과 Rspack 2.2.7로 빌드해 [Chrome 159·Android 37.1 AVD·iOS 26.2 시뮬레이터](../internal/evidence/j05-document-2026-12-28/README.md)에서 검증했다. 단발 평가와 실기기, 프레임워크·번들러별 공개 지원 버전은 확정되지 않았다. 화면 요소와 접근성 트리를 직접 변경하지 않는다. 기존 공개 버전에서 이전하는 절차는 없다.

| 입력과 반환값 | 기본 동작, 오류와 실행 근거 |
| --- | --- |
| `new TextEncoder().encode(text = "") → Uint8Array`, `encodeInto(text, dest) → {read, written}` | UTF-8 문자 경계까지 기록한다. dest는 고정 길이 Uint8Array다. [문자 변환 비교](../internal/evidence/j05-encoding-2026-12-27/README.md) |
| `new TextDecoder(label = "utf-8", {fatal, ignoreBOM})`, `decode(input?, {stream}) → string` | 플래그는 기본 false다. 입력은 ArrayBuffer 또는 뷰다. 미지원 이름은 RangeError, fatal의 잘못된 바이트는 TypeError다. [분할 입력과 flush](../internal/0092-text-encoding.md) |
| `new URL(input, base?)`, `URL.parse(input, base?)`, `URL.canParse(input, base?)` | 상대 주소에는 기준이 필요하다. 파싱 실패 시 순서대로 TypeError, null, false다. [Chrome과 달랐던 5행](../internal/evidence/j05-url-2026-12-27/README.md) |
| `new URLSearchParams(init = "")`, `url.searchParams` | 문자열·쌍의 반복열·레코드를 받는다. append, set, delete, sort는 연결된 URL에 반영된다. [구성 요소와 조회](../internal/0093-url.md) |
| `new AbortController()`, `controller.abort(reason?)`, `signal.throwIfAborted()` | 한 JS 스레드에서 동기 통지한다. 최초 사유를 보존하며 생략하면 AbortError다. [리스너와 취소](../internal/0094-abort-signals.md) |
| `AbortSignal.abort(reason?)`, `AbortSignal.any(signals)`, `AbortSignal.timeout(ms)` | 모두 새 신호를 반환한다. 타임아웃은 세션 보류와 재개 규칙을 따른다. [합성 및 만료 비교](../internal/evidence/j05-abort-2026-12-27/README.md) |

```js
const address = new URL("/find", "https://example.org");
address.searchParams.append("q", "한 글");
const bytes = new TextEncoder().encode(address.searchParams.get("q"));
const controller = new AbortController();
controller.signal.onabort = () => console.log(controller.signal.reason);
controller.abort(new TextDecoder().decode(bytes)); // 한 글
```

상대 주소에는 절대 기준 주소를 명시한다. 모바일은 [주소와 쿼리](../internal/0093-url.md)에서 공백이 있는 호스트와 빈 쿼리 구분자 처리 5행이 Chrome 159와 다르다. 취소 사유는 한 번만 정해지며 이미 취소된 신호에서 throwIfAborted()를 부르면 저장한 값을 던진다. 세션을 끝내면 내부 타이머가 폐기된다.

예제는 요청을 전송하지 않는다. 객체 URL 저장소, 공유 버퍼, 노드 이벤트 전파와 실제 네트워크 취소는 이 제안의 검증 대상에서 제외했다. 구현·비교 기록과 남은 작업은 [상태 대장](../STATUS.md)에 연결한다.
