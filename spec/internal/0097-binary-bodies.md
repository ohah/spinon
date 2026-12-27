# 내부 인터페이스 0097 · 메모리 바이너리와 폼

**0.1.0-draft** · J07 · [사전 계획](../../plan/j07-binary.md) · [실행 근거](evidence/j07-binary-2026-12-27/README.md)

[바이너리와 폼](../../native/v8/src/spinon_binary.inc)을 Android·iOS 지속 세션의 [요청 및 응답](0095-fetch-objects.md)에 연결한다. 웹은 브라우저 구현을 사용한다.

```js
const data = new FormData();
data.append("q", "한 글");
data.append("upload", new File([new Uint8Array([65, 0, 66])], "a.bin"));
const response = new Response(data);
response.formData().then(async form => {
  console.log(form.get("q"), await form.get("upload").bytes()); // 한 글, [65, 0, 66]
});
```

- Blob은 문자열·고정 버퍼·뷰와 다른 Blob의 조각을 생성할 때 복사한다. 부적합한 type은 빈 문자열로 만들고 ASCII 대문자는 소문자로 바꾼다. slice는 바이트 범위로 새 Blob을 만든다. text, bytes, arrayBuffer는 Promise를 돌려주며 여러 번 사용할 수 있다.
- File은 이름과 lastModified를 보관한다. 호스트 경로나 권한을 열지 않는다. FormData에서 파일명 없는 Blob은 이름이 blob인 File이 된다. append는 순서와 중복을 유지하며 set은 첫 위치에 값을 교체하고 나머지 같은 이름을 지운다. 문자열과 함께 파일명을 지정하면 TypeError다.
- 본문에는 생성 시점의 바이트를 보관한다. 폼 직렬화 시 [플랫폼 UUID](0096-platform-random.md)를 사용해 경계를 정한다. 문자열의 줄 끝을 CRLF로 통일하고 이름의 인용부호와 줄바꿈을 이스케이프한다. 파일 바이트는 변환하지 않는다.
- 본문 읽기는 한 번만 가능하다. blob은 새 Blob을, formData는 URL 인코딩 또는 [제한된 multipart](../../native/v8/src/spinon_multipart.inc)의 새 FormData를 Promise로 반환한다. 경계 누락은 소비 전에, 잘못된 본문 구조는 소비 뒤 TypeError로 거절한다.
- multipart 해석은 최대 70자의 ASCII 경계, CRLF, form-data의 인용부호로 둘러싼 이름과 파일명을 대상으로 한다. 중첩 MIME·일반 multipart 전체, DOM 폼 생성자, 디스크 파일, 업로드·다운로드·네트워크 스트림과 제품 메모리 상한은 이 범위에 포함하지 않는다.

Blob.stream과 body의 [기본 독자](0098-readable-streams.md)는 메모리 본문을 청크로 나누어 읽는다.
