# 내부 인터페이스 0095 · 요청과 응답 객체

**0.1.0-draft** · J06 · [사전 비교 계획](../../plan/j06-fetch-objects.md) · [실행 근거](evidence/j06-fetch-2026-12-27/README.md)

모바일 지속 세션의 소유 스레드에서 [Headers](../../native/v8/src/spinon_headers.inc), [Request와 Response](../../native/v8/src/spinon_fetch_objects.inc)를 만든다. [설치 경로](../../native/v8/src/spinon_fetch.inc)는 취소 신호·문자 변환·URL 초기화 뒤에만 실행된다. 웹은 브라우저 구현을 사용한다.

```js
const req = new Request("https://example.org/", {
  method:"POST", body:new URLSearchParams({q:"한 글"})
});
const res = Response.json({ok:false}, {status:404});
const copy = res.clone();
res.json().then(value => console.log(value.ok)); // false
copy.text().then(console.log); // {"ok":false}
```

- Headers는 레코드나 쌍을 받아 이름을 소문자로 바꾸고 앞뒤 공백을 정리한다. 잘못된 이름·값은 TypeError다. 정렬한 반복 결과는 같은 이름의 값을 합치되 Set-Cookie를 개별 항목으로 둔다. 요청과 응답의 변경 제한이 다르며 error와 redirect가 만든 응답 헤더는 불변이다.
- Request는 명시적 절대 주소 또는 Request를 받는다. 기본 메서드는 GET이다. URL 인증 정보와 금지 메서드, GET·HEAD의 본문은 TypeError다. 복제 시 헤더와 본문을 분리하고 취소 신호를 연결한다. 원본 Request로 새 요청을 만드는 경우에는 검증이 끝난 뒤에 기존 본문을 이동한다.
- Response는 기본 200, 200~599 밖은 RangeError다. 204·205·304에는 본문을 지정할 수 없다. 200~299이면 ok다. error는 상태 0, redirect는 기본 302이며 유효한 리다이렉트 상태만 허용한다. json은 기본 application/json을 설정한다.
- 문자열과 URLSearchParams는 UTF-8, 고정 길이 버퍼와 뷰는 해당 바이트의 복사본으로 저장한다. text·json·arrayBuffer·bytes는 Promise를 돌려준다. null 본문은 반복해서 읽을 수 있다. 실제 본문은 첫 읽기 시작 시 사용 처리하며 다시 읽으면 TypeError로 거절한다. 소비 뒤 clone은 동기 TypeError다.
- [바이너리와 폼](0097-binary-bodies.md)은 Blob·File·FormData의 본문 생성과 blob·formData 읽기 범위를 정한다.
- 이 로컬 객체 계층은 네트워크 전송이나 상대 주소의 기본 출처를 제공하지 않는다. [기본 독자의 메모리 본문](0098-readable-streams.md)은 제공한다. 문서 앱의 [선택적 전송](0123-network-host.md)은 출처·실패·취소를 별도로 처리한다. 네트워크 스트림과 캐시, 쿠키와 자격 증명은 제공하지 않는다. 위 예제는 전송을 시도하지 않는다. 전체 Web IDL 변환과 요청 옵션은 미판정이다.
