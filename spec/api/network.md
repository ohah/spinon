# 문서 앱의 제한된 네트워크 전송

**0.1.0-draft** · J06·J07 · 미출시 · [내부 계약](../internal/0123-network-host.md) · [실행 근거](../internal/evidence/j06-network-2026-12-28/README.md)

## 설정

모바일 문서 앱은 기본적으로 전송용 fetch를 설치하지 않는다. [CLI](cli.md#모바일-문서-앱의-네트워크)가 읽는 spinon.json의 기존 문서 프로젝트 설정에 networkOrigin을 추가하고 앱을 다시 빌드하면 해당 출처에만 전송할 수 있다. 개발 앱도 설정 변경 뒤 dev를 다시 시작한다. 웹에서는 브라우저 fetch와 브라우저의 출처 정책을 그대로 사용한다.

```json
{
  "schemaVersion": 1,
  "framework": "vue",
  "renderer": "document",
  "entry": "App.vue",
  "networkOrigin": "https://api.example.org"
}
```

HTTPS의 정규화된 출처 한 개를 쓴다. 경로와 끝 슬래시, 사용자 정보, 쿼리, 조각, 기본 포트를 붙이지 않는다. 로컬 개발에는 http://127.0.0.1에 명시적인 1~65535 중 80을 제외한 포트를 붙일 수 있다. 이 예외에서는 인증된 전송을 기대할 수 없다. Android는 설정을 켠 문서 앱에만 INTERNET 권한을 넣는다. JS를 교체해도 출처는 앱에 내장된 값을 따른다.

## 호출

```js
const controller = new AbortController()
const task = fetch("https://api.example.org/records", {
  method: "POST",
  headers: { "content-type": "application/json" },
  body: JSON.stringify({ count: 1 }),
  signal: controller.signal,
  credentials: "omit",
  redirect: "error"
})
// 사용자 취소 시 controller.abort()를 호출한다.
const response = await task
if (response.ok) setStatus(await response.text())
else setStatus(String(response.status))
```

- fetch(input, init?)는 절대 URL 또는 [Request](js-session.md#요청과-응답)를 받고 Promise를 반환한다. GET, HEAD, POST를 보낸다. GET·HEAD에는 본문을 넣을 수 없다. 요청 헤더는 Accept, Accept-Language, Content-Type에 한해 각 4,096바이트 이내의 ASCII 값을 허용한다. 요청 객체가 금지 헤더를 먼저 제거할 수 있다.
- 모바일은 자격 증명을 생략하고 리다이렉트를 거절한다. fetch에 직접 전달하는 credentials는 omit, redirect는 error만 허용한다. no-cors와 keepalive 요청은 거절한다. 브라우저의 쿠키 저장소, 인증 정보, HTTP 캐시와 CORS 절차를 제공하지 않는다. 허용 출처의 모든 경로를 앱 JS가 읽을 수 있으므로 앱에 공개할 API만 해당 출처에 둔다.
- 요청은 완성된 본문 또는 POST의 읽기 스트림에서 합계 1 MiB까지 전송한다. 응답은 헤더 검증을 마치면 반환하고 본문을 합계 1 MiB까지 순서대로 받는다. 동시 8건, 연결 5초, 전송 전체 15초까지 허용한다. 파일 핸들과 압축된 응답 본문은 지원하지 않는다. 헤더 및 직렬화 한도는 [전송 계층](../internal/0123-network-host.md)을 참고한다.
- 404 등 HTTP 비성공도 Response로 전달한다. 301·302·303·307·308, 다른 출처, 잘못된 입력과 제한 초과, TLS·연결·본문 전송 오류는 TypeError로 거절한다. 헤더 검사 전에 실패하면 fetch를 거절한다. 유효한 헤더를 받은 뒤 연결이 끊기거나 크기를 초과하면 반환된 Response의 본문 읽기를 거절한다. AbortSignal로 취소하면 해당 사유로 거절한다. 취소가 서버에서 이미 처리한 작업을 되돌리지는 않는다.
- 응답 헤더는 읽기 전용이며 Set-Cookie를 숨긴다. statusText에는 알려진 HTTP 상태의 표준 문구를 쓴다. 모바일에서 HEAD·204·205·304는 body가 null이다. Chrome 159에서 관찰한 HEAD와 204의 body는 ReadableStream이었다. 세 환경 모두 text() 결과는 빈 문자열이었다.
- 비활성 상태에서도 전송이 끝날 수 있다. 아직 선택하지 않은 응답은 앱이 다시 활성화된 뒤 JS에 전달한다. 세션을 해제하면 대기 결과를 버리고 미완료 요청의 취소를 요청한다. 새 세션으로 이전하지 않는다.

전용 로컬 서버와 Vue, Vite 및 Rspack 프로덕션 앱에서 비교했다. [HTTPS 검사](../internal/evidence/j06-tls-2026-12-28/README.md)는 React 문서 앱에서 공개 npm 레지스트리의 응답과 자체 서명 서버 거절을 대조했다. 개별 기기 인증서 정책, 실기기 절전과 전체 Fetch 적합성은 미검증이다.

## 응답을 나누어 읽기

**0.1.0-draft** · [수신 큐와 읽기 규칙](../internal/0129-http-receive.md) · [같은 앱과 로컬 HTTP 서버](../internal/evidence/j07-receive-2026-12-28/README.md)

```js
async function loadSize(signal) {
  const response = await fetch("https://api.example.org/records", {
    credentials: "omit", redirect: "error", signal
  })
  if (!response.body) return 0
  let size = 0
  for await (const bytes of response.body) size += bytes.byteLength
  return size
}
```

웹에서는 브라우저 구현을 사용한다. 모바일 문서 앱은 기본 독자와 [BYOB 읽기](js-session.md#바이너리와-읽기-스트림)를 지원한다. 본문에 도착한 조각을 한 번에 한 건씩 읽는다. 경계와 크기는 네트워크나 앱 보류에 따라 달라진다. 4,096조각과 누적 바이트 상한이 적용된다. 전송 완료를 기다리지 않고 첫 조각을 사용할 수 있다. 앱이 전혀 읽지 않아도 한도 안에서 수신이 진행된다.

수신 중 신호를 취소하면 대기 중인 읽기가 취소 사유로 실패한다. 독자 자체를 취소하면 읽기를 종료한다. 복제한 응답은 한쪽을 취소해도 다른 쪽이 남아 있으면 수신한다. 수신 종료 뒤에는 이미 전달한 바이트를 회수하지 않는다. 이전 내부 앱에서 fetch만 감싸 예외를 처리했다면 응답을 읽는 코드도 함께 감싼다.

## 요청을 나누어 보내기

**0.1.0-draft** · [전송 순서와 수명](../internal/0130-http-send.md) · [실행 결과](../internal/evidence/j07-send-2026-12-28/README.md)

```js
async function upload(signal) {
  const encoder = new TextEncoder()
  const body = new ReadableStream({
    start(controller) {
      controller.enqueue(encoder.encode("첫 줄\n"))
      controller.enqueue(encoder.encode("둘째 줄\n"))
      controller.close()
    }
  })
  const request = new Request("https://api.example.org/records", {
    method: "POST", duplex: "half", body, signal
  })
  return fetch(request, { credentials: "omit", redirect: "error" })
}
```

모바일 문서 앱에서는 POST의 body로 잠기거나 사용되지 않은 ReadableStream을 지정하고 duplex에 문자열 half를 넣는다. 생략하거나 값이 잘못된 경우, keepalive와 no-cors를 함께 쓰는 경우 TypeError다. request.duplex는 half다. 스트림을 직접 읽거나 [응답처럼 한 번에 읽고 복제](js-session.md#응답에-스트림-전달)할 수 있다. 다른 요청에 본문을 넘기면 원본은 즉시 잠기고 사용 상태가 된다. 새 본문으로 대체한 경우 원본은 그대로다.

전송할 때 고정 버퍼의 Uint8Array 조각을 순서대로 복사한다. 빈 조각을 포함해 4,096개까지 허용한다. 합계 한도는 1 MiB다. 요청을 끝내기 전 응답, 한도 초과와 공급 실패는 TypeError로 거절한다. 신호로 중단하면 취소 사유를 사용한다. 전송이 중단돼도 이미 보낸 데이터는 상대 서버에 남을 수 있다. 서버 측 재시도 처리는 앱이 정한다.

Chrome 159에서 같은 로컬 HTTP/1 환경으로 스트림을 보내면 fetch가 TypeError로 거절됐다. 완성된 바이트를 보내는 기존 앱은 코드를 바꿀 필요가 없다. 모바일 전송에는 networkOrigin과 앱 재빌드가 필요하다.
