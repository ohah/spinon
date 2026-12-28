# JS 세션 API 제안

**0.1.0-draft** · J02, J04, J06, J07, J08 · 미출시 · 첫 지원 버전 미정

모바일 지속 세션의 전역 객체에서 호출한다. Android와 iOS의 V8 소유 스레드가 JS와 Promise 작업을 실행한다. 웹에서는 브라우저 API를 사용한다. 모바일의 기본 평가 경로, 실제 기기, 프레임워크와 번들러별 공개 지원 버전은 미정이다. 이번 변경에는 이전 공개 API에서 옮길 항목이 없다.

[JS 기본형](js-primitives.md)과 함께 쓰는 내부 구현의 호출 예제다. 화면 노드나 접근성 트리를 만들지 않는다. 아래 표의 모바일 결과는 Android API 37 에뮬레이터와 iOS 26.2 시뮬레이터에서 얻었다.

## 프레임워크 통합

2026-12-28 · 0.1.0-draft · [공통 작업](../../packages/cli/scripts/integrated-input.js) · [세 프레임워크의 화면](../../packages/cli/scripts/integrated-project.mjs) · [실행과 원본 대조](../internal/evidence/x10-integrated-2026-12-28/README.md)

React, Vue와 Svelte 문서 앱은 Vite와 Rspack에서 같은 호스트 전역을 사용한다. 모바일은 기본 설정에서 전송·영구 저장·화면 상태 구독을 제공하지 않는다. 아래 예처럼 프로젝트에 필요한 항목을 선언하고 다시 빌드한다. 실제 전송 검사에서는 전용 로컬 서버와 실행마다 다른 포트를 사용했다.

```json
{
  "schemaVersion": 1,
  "renderer": "document",
  "entry": "App.jsx",
  "networkOrigin": "https://example.org",
  "storageId": "notes",
  "platformEvents": true
}
```

- React의 useEffect, Vue의 onMounted·onUnmounted, Svelte의 onMount에서 [화면 상태](platform.md)를 구독하고 해제한다. 웹에서는 문서 가시성, Android에서는 Activity, iOS에서는 UIApplication의 활성 상태를 사용한다. 모바일의 비활성 상태에서는 타이머·프레임 실행이 보류될 수 있다. 앱 전환 중에 진행한 요청이 취소됐다고 가정하지 않는다.
- [타이머](#타이머와-문서), [프레임](#프레임과-시계), [주소·인코딩·취소](js-primitives.md), [바이너리](#바이너리와-읽기-스트림)를 같은 버튼 콜백에서 사용한다. 요청한 [서버](network.md)가 503을 보내면 응답이 정상적으로 전달되고 ok가 false다. 취소나 전송 실패는 Promise 거절로 처리한다. 모바일은 프로젝트의 한 출처만 허용한다. 웹은 브라우저의 출처 정책을 따른다.
- [설정 저장소](settings.md)는 로그인 사용자를 자동으로 판별하지 않는다. 사용자 키를 지정하고 로그아웃 시 삭제해야 한다. 문자열이 아닌 값을 보내면 TypeError로 거절한다. IndexedDB와 모바일 앱별 저장소에 비밀을 저장하지 않는다. 이 통합 앱의 복원은 같은 프로세스 복귀이며 재시작은 설정 API의 별도 기록을 참조한다.
- 특정 입력과 런타임 조합을 확인한 비공개 계약이다. 일반 DOM 호환·임의 브라우저 라이브러리·물리 기기의 자원 제약까지 보장하지 않는다.

## 타이머와 문서

[모바일 문서 앱](../internal/0121-gpu-document-wakeup.md)에서 타이머가 렌더러 문서를 바꾸면 입력을 기다리지 않고 최신 화면과 접근성 요소를 갱신한다. 비활성 중에는 새 타이머 선택을 보류한다. 이미 실행 중인 함수는 계속된다. 웹은 브라우저의 정책을 따른다.

```js
const handle = setTimeout(() => setStatus("갱신 완료"), 2400)
// 화면을 먼저 닫으면 clearTimeout(handle)로 취소한다.
```

## 사용자 구간 기록

[내부 User Timing](../internal/0120-user-timing.md)은 performance.mark와 measure로 작업의 시점과 길이를 밀리초로 기록한다. [Chrome과 두 모바일 실행](../internal/evidence/j08-user-timing-2026-12-28/README.md)에서 동일한 입력을 비교했다.

```js
performance.mark("시작")
const task = performance.measure("작업", { start: "시작" })
console.log(task.duration, performance.getEntriesByName("작업", "measure"))
performance.clearMeasures("작업")
performance.clearMarks("시작")
```

모바일 getEntries와 getEntriesByType은 현재 세션의 사용자 표시와 구간만 반환한다. 누락된 시점은 SyntaxError, 시각이나 옵션 오류는 TypeError다. detail의 제한된 복사 범위를 벗어나면 DataCloneError, 기록 1,024개나 개별 입력 한도를 초과하면 QuotaExceededError다. 브라우저에서만 제공하는 탐색 정보나 관찰자에 의존하지 않는다.

## 프레임과 시계

| 호출 | 모바일 동작과 한계 |
| --- | --- |
| `requestAnimationFrame(callback) → number` | [프레임 공급 세션](../internal/0091-frame-requests.md)과 [CLI 문서 앱](../internal/0122-gpu-frames.md)에서 제공한다. 시각은 세션 기준 밀리초다. 호출 불가 인수는 TypeError, 대기 한도 1,024건 초과는 RangeError다. |
| `cancelAnimationFrame(handle) → undefined` | 시작 전 번호를 취소한다. 인수 누락은 TypeError다. 없는 번호는 무시한다. 콜백 안에서 새로 요청하면 다음 신호를 기다린다. |
| `performance.now() → number` | [단조 시계](../internal/0090-scheduler-clock.md)에서 세션 경과 시간을 0.1ms 단위로 내린다. 브라우저의 시간 원점과 정밀도는 다를 수 있다. |

```js
const handle = requestAnimationFrame(() => console.log("취소됨"));
cancelAnimationFrame(handle);
requestAnimationFrame(first => {
  requestAnimationFrame(next => console.log(next >= first)); // true
});
```

[프레임 실행 근거](../internal/evidence/j04-frames-2026-12-27/README.md)에서 중간 예외, 취소와 재등록을 확인했다. [문서 앱의 세 환경 실행](../internal/evidence/j04-gpu-frames-2026-12-28/README.md)에서도 새 프레임이 바꾼 화면을 확인했다. 모바일은 비활성 중 신호를 보류하고 복귀 시 새 세대로 전환한다. [중복된 OS 시각](../internal/evidence/j04-repeat-2026-12-27/README.md)이면 다음 신호를 기다린다. 문서 앱은 콜백이 문서를 바꾸면 GPU 제출을 예약한다. 콜백 시각으로 실제 표시 시각을 알 수 없다.

## 요청과 응답

| 생성 및 읽기 | 기본값과 오류 |
| --- | --- |
| `new Headers(init?)` | 레코드 또는 쌍의 반복열을 받는다. append·set·delete·get·has·getSetCookie·forEach와 반복자를 제공한다. 잘못된 이름·값과 불변 헤더 변경은 TypeError다. |
| `new Request(input, {method, headers, body, signal}?)` | 절대 URL 또는 기존 Request를 받는다. 기본은 GET이다. GET·HEAD에 본문을 지정하거나 금지 메서드를 사용하면 TypeError다. 취소 사유를 연결한다. |
| `new Response(body = null, {status, statusText, headers}?)` | 상태 기본값은 200이다. 200~599 밖은 RangeError다. 204·205·304는 본문을 거부한다. Response.json, Response.error, Response.redirect는 별도 객체를 만든다. |
| `text()`, `json()`, `bytes()`, `arrayBuffer()`, `blob()`, `formData()` | 각각 문자열·JSON 값·Uint8Array·ArrayBuffer·Blob·FormData를 Promise로 반환한다. 잠긴 본문과 사용한 본문의 재읽기는 TypeError로 거절한다. null 본문은 반복해서 읽을 수 있다. |

```js
(async () => {
  const res = Response.json({message:"찾을 수 없음"}, {status:404});
  const copy = res.clone();
  console.log(res.ok, (await res.json()).message, copy.bodyUsed);
  // false, 찾을 수 없음, false
})();
```

[구현과 변경 제한](../internal/0095-fetch-objects.md) · [Chrome과 모바일 비교](../internal/evidence/j06-fetch-2026-12-27/README.md). 기본 세션에는 전송용 fetch가 없다. [전송을 선택한 문서 앱](network.md)에서는 단일 출처의 요청과 전송 중 취소를 사용할 수 있다.

## 바이너리와 읽기 스트림

**모바일 메모리 본문 한도** · 0.1.0-draft · [검증 자료](../internal/evidence/j07-budget-2026-12-28/README.md)

- 모바일의 메모리 Blob, File과 고정된 Request·Response 본문은 한 개에 8 MiB까지 받는다. Blob과 File에 전달하는 반복열은 빈 조각까지 4,096개다. 문자열은 잘못된 서로게이트 치환과 endings 옵션 적용 후 UTF-8 바이트로 센다. 예를 들어 `new Blob([new Uint8Array(8388604), "🍀"])`은 정확히 한도에 맞는다. 여기에 한 바이트를 더 넣으면 RangeError다.
- FormData는 최대 4,096항목이다. 이름과 문자열 값은 UTF-8 크기로, 파일은 내용과 이름, MIME의 합으로 센다. 같은 파일을 두 번 넣으면 두 번 센다. 합계 한도는 8 MiB다. set은 같은 이름의 나머지 항목을 제거할 때의 크기로 판단한다. append와 set이 한도 때문에 실패하면 기존 항목은 유지한다. multipart 직렬화 결과도 헤더, 줄바꿈, 이스케이프와 경계를 포함해 8 MiB 이하여야 한다.
- 생성과 변경은 한도를 넘으면 RangeError로 중단한다. formData()에서 항목이 넘치면 읽기를 시작했으므로 본문은 사용 상태이고 Promise를 거절한다. 웹은 브라우저의 한도를 따른다. [모바일 HTTP](network.md)는 직렬화한 본문 기준 1 MiB이며 생산자 스트림 한도와 취소는 [별도 규칙](#응답에-스트림-전달)을 따른다.
- 전체 프로세스 메모리에는 원본과 복제본, 일시적인 버퍼, JS 문자열과 객체 비용이 더해진다. 이 한도만으로 세션 전체 메모리를 제한하지 않는다. 파일 이름을 넣어도 디스크 경로나 권한을 열지 않는다. [사용자가 선택한 단일 파일](platform.md#사용자가-선택한-파일)은 별도로 256 KiB까지 복사한다.


- `new Blob(parts = [], {type, endings}?)`은 문자열·고정 버퍼·뷰·Blob을 복사한다. `new File(parts, name, {type, lastModified}?)`은 메모리 데이터에 이름과 기본값이 현재 시각인 수정 시각을 붙인다. 디스크 접근 권한을 열지 않는다.
- `new FormData()`의 append와 set은 문자열 또는 Blob과 선택적 파일명을 받는다. get, getAll, has, delete, forEach와 반복자를 제공한다. [폼 비교](../internal/evidence/j07-binary-2026-12-27/README.md)에서 URL 인코딩과 [제한된 multipart 범위](../internal/0097-binary-bodies.md)를 확인했다.
- `new ReadableStream({start, pull, cancel}?, {highWaterMark}?)`은 기본 청크 수 1을 사용한다. `stream.getReader()`가 잠금을 얻고 `reader.read()`는 값과 완료 여부를 Promise로 돌려준다. releaseLock은 대기 중인 읽기를 TypeError로 거절한다. cancel은 공급자에게 취소 사유를 전달한다. [기본 독자](../internal/0098-readable-streams.md)는 사용자 크기 함수와 파이프를 지원하지 않는다.
- Blob과 File의 stream(), 메모리 바이트로 만든 Request·Response와 HTTP 응답의 null이 아닌 본문에는 `stream.getReader({mode:"byob"})`나 `new ReadableStreamBYOBReader(stream)`을 쓸 수 있다. [BYOB 읽기](../internal/0126-byob.md)는 호출자가 지정한 고정 길이 뷰로 바이트를 옮긴다. 원래 버퍼는 분리된다. read 결과의 value를 사용하고 마지막 조각은 done이 true여도 처리한다.

```js
(async () => {
  const form = new FormData();
  form.append("file", new File([new Uint8Array([0, 255])], "data.bin"));
  const req = new Request("https://example.org/items", {method:"POST", body:form});
  const file = (await req.formData()).get("file");
  let size = 0;
  for await (const chunk of file.stream()) size += chunk.byteLength;
  console.log(size, req.bodyUsed); // 2, true
})();
```

[HTTP 폼과 바이트 검사](../internal/evidence/j07-byob-2026-12-28/README.md)는 [전송을 켠 앱](network.md)의 1 MiB 이내 데이터를 사용했다. [앱 전환 검사](../internal/evidence/j07-streams-2026-12-27/README.md)에서 복귀 시 파일 바이트와 읽기 상태를 확인했다. [HTTP 응답은 나누어 읽을 수 있다](network.md#응답을-나누어-읽기). [POST 본문으로 스트림 보내기](network.md#요청을-나누어-보내기)는 duplex로 half를 지정해야 한다.

## 모바일 세션의 본문 합계

2026-12-28 · 0.1.0-draft · [두 번들러와 수거 시험](../internal/evidence/j07-session-bodies-2026-12-28/README.md) · [앱 예제](../../packages/cli/scripts/session-bodies-input.jsx)

모바일 V8 세션 하나에서 아래 항목의 합계를 64 MiB, 추적 대상을 65,536개로 제한한다. 브라우저는 자체 정책을 따른다. 개별 본문과 HTTP의 더 작은 한도도 그대로 적용된다.

- Blob·File의 고정 바이트, Request·Response의 고정 본문, HTTP 수신 조각과 복제 스트림으로 나누는 조각을 저장할 때 ArrayBuffer의 전체 길이를 센다. 같은 버퍼를 그대로 넘길 때는 다시 부과하지 않는다. 새로 복사하는 slice와 clone은 별도 부과한다.
- FormData는 [개별 한도](#바이너리와-읽기-스트림)와 같은 방법으로 크기를 더한다. 같은 파일을 두 번 append하면 파일 자체의 고정 버퍼 한 번과 폼의 두 항목을 센다. 폼에서 delete하거나 set으로 줄이면 폼에서 줄어든 용량은 즉시 다시 쓸 수 있다.
- 크기 0인 대상은 새 슬롯을 쓰지 않는다. 폼의 항목이 모두 빠지면 슬롯도 반환한다. 나머지 대상은 V8이 수거할 때 약한 참조와 사용량을 지운다. JS에서 마지막 참조를 지운 직후에도 수거 전이라면 거절될 수 있다. 세션 종료 시에는 남은 핸들을 모두 해제한다.
- 남은 용량이나 슬롯이 없으면 생성·변경·고정 본문 복제는 RangeError로 실패한다. 사용 전인 원본 요청과 폼 내용은 유지된다. 전송 중 수신 조각을 담지 못하면 전송을 중단하고 독자에게 오류를 전달한다. 스트림 분기에서 두 복사본을 담지 못하면 어느 쪽에도 해당 조각을 보내지 않고 양쪽을 실패시킨다.
- 원본 앱 데이터, 별도로 반환한 배열 복사본, 직렬화·읽기 중의 임시 버퍼, 폼 이외의 이름·헤더 같은 문자열, 애플리케이션이 만드는 일반 스트림의 대기열은 합계에서 제외한다. JS로 넘긴 버퍼가 추적 중이던 버퍼와 같으면 수거 시점까지 포함한다. 이 한도로 앱이나 V8 전체의 메모리 소진을 방지할 수는 없다.

## 응답에 스트림 전달

**0.1.0-draft** · Vue 3.5.48 내부 문서 앱 · [세션의 한도와 수명](../internal/0128-response-stream.md) · [두 번들러와 세 환경](../internal/evidence/j07-response-2026-12-28/README.md)

```js
async function readMessage() {
  const encoder = new TextEncoder()
  const source = new ReadableStream({
    start(c) {
      c.enqueue(encoder.encode("안녕"))
      queueMicrotask(() => {
        c.enqueue(encoder.encode("하세요"))
        c.close()
      })
    }
  })
  const reply = new Response(source)
  const copy = reply.clone()
  return await Promise.all([reply.text(), copy.text()])
}
// 두 결과 모두 안녕하세요
```

body.getReader()로 다음 조각을 기다리거나 text(), json(), bytes(), arrayBuffer(), blob(), formData()로 한 번에 읽는다. 일괄 읽기와 복제에는 고정 버퍼의 Uint8Array를 사용한다. 잠금 중이거나 이미 읽은 스트림은 TypeError다. 모바일 일괄 읽기와 복제 대기의 각 한도는 1 MiB와 4,096조각이다. 초과하면 RangeError다. 한쪽 복제본만 취소해도 나머지를 읽을 수 있다. 생산자의 실패를 모바일은 원본 사유로 전달한다. Chrome 159는 일괄 읽기 실패를 TypeError로 전달했다.

## 난수

`crypto.getRandomValues(view)`는 정수형 뷰의 해당 범위에만 쓰고 같은 객체를 반환한다. 부동소수점 배열과 DataView는 TypeMismatchError, 65,536바이트 초과는 QuotaExceededError다. `crypto.randomUUID()`는 버전 4 UUID 문자열을 반환한다. 웹은 브라우저의 보안 컨텍스트 정책을 따른다.

```js
const bytes = new Uint8Array(16);
console.log(crypto.getRandomValues(bytes) === bytes, crypto.randomUUID().length); // true, 36
```

[플랫폼 호출](../internal/0096-platform-random.md) · [쓰기 범위와 오류 비교](../internal/evidence/j08-random-2026-12-27/README.md). SubtleCrypto, 실기기 검증과 제품 신뢰 정책은 남아 있다.
