# 문서 앱의 제한된 네트워크 전송

**0.1.0-draft** · J06 · 미출시 · [내부 계약](../internal/0123-network-host.md) · [실행 근거](../internal/evidence/j06-network-2026-12-28/README.md)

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
- 본문은 송수신 각각 최대 1 MiB이며 메모리에 모두 모은 뒤 응답한다. 동시 8건, 연결 5초, 전송 전체 15초까지 허용한다. 네트워크 스트리밍, 파일 핸들, 압축된 응답 본문은 지원하지 않는다. 헤더 및 직렬화 한도는 [전송 계층](../internal/0123-network-host.md)을 참고한다.
- 404 등 HTTP 비성공도 Response로 전달한다. 301·302·303·307·308, 다른 출처, 잘못된 입력과 제한 초과, TLS·연결·본문 전송 오류는 TypeError로 거절한다. 전송 중 본문이 끊기면 모바일은 fetch 자체를 거절한다. AbortSignal로 취소하면 해당 사유로 거절한다. 취소가 서버에서 이미 처리한 작업을 되돌리지는 않는다.
- 응답 헤더는 읽기 전용이며 Set-Cookie를 숨긴다. statusText에는 알려진 HTTP 상태의 표준 문구를 쓴다. 모바일에서 HEAD·204·205·304는 body가 null이다. Chrome 159에서 관찰한 HEAD와 204의 body는 ReadableStream이었다. 세 환경 모두 text() 결과는 빈 문자열이었다.
- 비활성 상태에서도 전송이 끝날 수 있다. 아직 선택하지 않은 응답은 앱이 다시 활성화된 뒤 JS에 전달한다. 세션을 해제하면 대기 결과를 버리고 미완료 요청의 취소를 요청한다. 새 세션으로 이전하지 않는다.

전용 로컬 서버와 Vue, Vite 및 Rspack 프로덕션 앱에서 비교했다. 운영 TLS 서버, 기기 인증서 정책, 실기기 절전과 전체 Fetch 적합성은 미검증이다.
