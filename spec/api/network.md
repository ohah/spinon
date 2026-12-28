# 문서 앱의 제한된 네트워크 전송

**0.1.0-draft** · J06·J07·U05 · 미출시 · [내부 계약](../internal/0123-network-host.md) · [실행 근거](../internal/evidence/j06-network-2026-12-28/README.md)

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

## 원격 PNG를 읽어 표시하기

0.1.0-draft에서 [메모리 캐시](../../packages/platform/src/png.mjs)를 추가했다. [예제](../../packages/cli/scripts/png/App.jsx)는 화면에서 그림을 바꾸고 늦게 도착한 이전 응답은 무시한다.

```js
import {createPngCache} from '@spinon/platform/png';

const covers = createPngCache('https://static.example.org');
let current = 0;

async function showCover(path, setSrc, signal) {
  const id = ++current;
  const src = await covers.load(path, {signal});
  if (current === id) setSrc(src);
}

function leave() {
  current++;
  covers.clear();
}
```

- 모듈은 출처를 추가로 허용하지 않는다. 위와 같은 형식의 출처 하나를 지정한다. 모바일 문서 앱은 networkOrigin도 일치해야 한다. 예를 들어 showCover에 /covers/first.png와 React 상태 설정 함수를 전달하고 성공한 문자열을 img의 src로 쓴다. 직접 입력한 HTTP 주소를 모바일 img가 자동으로 불러오지는 않는다.
- load(path, {signal}?)는 Promise로 data:image/png;base64 주소를 반환한다. 경로는 /로 시작하고 영문 대소문자·숫자·밑줄·마침표·하이픈·슬래시만 쓰며 2~2,048자다. 연속 슬래시와 . 또는 .. 단독 경로 조각을 거절한다. GET, 자격 증명 생략, 리다이렉트 금지, 200, Content-Type image/png, 몸체 256 KiB 이내다. 파일의 폭·높이는 각각 1~1,024이고 비인터레이스 RGB 또는 RGBA 8비트다. IHDR, 연속 IDAT, IEND만 허용한다. [문서 커밋](../internal/0102-react-document.md)의 문자열 합계와 [픽셀 한도](../internal/0061-u05-png-image-decode.md)도 지켜야 한다.
- 경로·주소·신호·응답·이미지 검증 오류는 TypeError다. createPngCache는 출처 오류를 즉시 던지며 load는 거절한다. 같은 캐시 안에서 주소 8개까지 동시에 전송하고 같은 주소는 호출 64개까지 결과를 공유한다. 이를 넘으면 RangeError다. 한 신호를 취소하면 그 호출만 해당 이유로 거절하고, 마지막 대기자가 사라지면 전송을 취소한다. clear()는 진행 중인 호출을 AbortError로 거절하고 보관 항목을 비운다. 앱이 이미 참조한 결과는 앱이 해제한다.
- 재사용은 앱이 관리하는 공개 고정 파일용이다. 응답의 Cache-Control이 `public, max-age=초, immutable` 순서이고 읽을 수 있는 Vary가 없을 때만 요청 시작 시각부터 최대 300초 동안 보관한다. 읽을 수 있는 Age가 있으면 max-age에서 뺀다. 서버는 웹에서 읽어야 하는 헤더를 CORS에 노출한다. URL 문자열 합계가 1,048,576자 또는 항목 8개를 넘으면 접근한 지 가장 오래된 항목부터 버린다. 세션 간 디스크 캐시나 일반 HTTP 재검증을 제공하지 않는다.

| 실행 환경 | 검사와 차이 |
| --- | --- |
| 웹 Chrome 159 | CORS가 적용된다. DecompressionStream, Image.decode와 원본 크기를 사용한다. |
| Android ARM64 AVD·iOS Simulator | 앱 출처를 검사하고 전송 호스트에 등록된 [Rust 검사기](../internal/0123-network-host.md#이미지-검사)를 사용한다. CPU 검사와 표시용 디코드는 별도다. |

[두 번들러의 동작 근거](../internal/evidence/u05-remote-png-2026-12-29/README.md)는 React의 로컬 서버와 가상 기기에서 확인한 범위다. 실기기와 공개 지원 버전은 미정이다.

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
