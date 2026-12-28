# 0123 · 단일 출처 NetworkHost

**0.1.0-draft** · J06 · [비교 계획](../../plan/j06-network-host.md) · [앱 설정과 예제](../api/network.md) · [실행 근거](evidence/j06-network-2026-12-28/README.md)

현재 헤더·바이트·종료의 전달과 취소는 [점진적 HTTP 수신](0129-http-receive.md)을 적용한다. 이 문서의 최초 앱 결과는 본문을 모두 모아 반환하던 버전이다.

## 생성과 소유권

Rust의 network-host 기능과 네이티브의 SPINON_NETWORK_HOST 빌드를 선택한다. [C 헤더](../../crates/spinon-ffi/include/spinon_ffi.h)의 spinon_runtime_gpu_host_new_network_app은 UTF-8 HTML과 출처 각각의 포인터·길이, 초기화 보고 버퍼와 용량을 받는다. 입력과 쓰기 공간은 호출 동안 유효해야 한다. 실패하면 null이다. 성공한 호스트는 렌더 큐가 소유하며 spinon_runtime_gpu_host_free로 한 번 해제한다. 일반 앱 생성자는 전송을 켜지 않는다.

[세션 호스트](../../crates/spinon-runtime/src/session/network.rs)는 전송 작업자 한 개와 DNS 등 블로킹 작업을 위한 최대 두 스레드를 둔다. [V8 경계](../../native/v8/include/spinon_v8.h)에서 소유 스레드만 spinon_v8_runtime_network_host를 요청 객체 설치 전에 한 번 부른다. user와 start·cancel은 V8 런타임 해제까지 유지한다. 호출은 성공 0, 잘못된 인수·중복 -1이다.

- [JS 진입점](../../native/v8/src/spinon_network_facade.inc)은 세션에서 재사용하지 않는 양의 32비트 번호로 Promise를 관리한다. start(user, id, metadata, length, body, length)는 UTF-8 JSON과 본문을 호출 중에만 읽고 복사한다. URL·메서드·요청 헤더를 담은 메타데이터는 최대 32 KiB, 본문은 최대 1 MiB다. 접수는 0, 형식·출처·한도·종료 거절은 -1이다.
- [전송](../../crates/spinon-runtime/src/session/network/transport.rs)은 JS의 검사와 별도로 URL을 다시 파싱해 프로토콜·호스트·포트·자격 증명과 메서드, 헤더를 제한한다. HTTPS는 rustls와 webpki 루트를 쓴다. 로컬 시험용 평문은 명시 포트의 127.0.0.1에만 허용한다. HTTP/1 통신을 사용하고 프록시·리다이렉트 추적을 끈다. identity 인코딩을 요청한다. 연결 5초, 전송 15초다.
- 응답은 상태·표준 상태 문구·조각을 제외한 URL·빈 본문 여부·헤더 쌍과 바이트로 구성한다. Set-Cookie와 Set-Cookie2를 제외한다. 헤더 128개, 이름과 값 총 32 KiB, 인코딩한 전체 응답 메타데이터 32 KiB, 본문 1 MiB까지다. Content-Length와 수신 중 누적 크기를 모두 확인한다. 메타데이터 길이가 0이면 전송 실패다.
- [작업 큐](../../crates/spinon-runtime/src/session/scheduler.rs)는 입력을 우선한다. 나머지는 응답 도착, 타이머 기한, 프레임 신호, 일반 표시 작업의 시각을 비교한다. 보류는 타이머 선택과 응답 전달에 함께 적용하며 전송 타임아웃은 계속 흐른다. 대기 결과까지 동시 8건에 포함한다.
- [응답 전달](../../native/v8/src/spinon_network.inc)은 V8 소유 스레드에서 spinon_v8_runtime_network_reply(runtime, id, metadata, length, body, length)를 호출한다. 입력은 호출 중 유효하다. 전달과 마이크로태스크 실행이 정상적으로 끝나면 0, 잘못된 인수·실행 실패는 -1이다. 전송 실패를 JS에 정상 전달한 경우도 0이다. 변경한 문서는 [비동기 표시 경로](0121-gpu-document-wakeup.md)를 따른다.
- cancel(user, id)는 해당 전송에 중단을 요청하고 전달 대기 중인 결과를 제거한다. 모르는 번호를 무시한다. JS도 처리할 번호를 먼저 삭제해 늦은 응답으로 중복 정산하지 않는다. 종료 시 큐를 비우고 작업에 취소를 요청한다. 전송 작업자는 V8 포인터를 받지 않으며 종료 후에는 결과를 게시하지 않는다. DNS 등 이미 시작한 블로킹 작업의 즉시 중단은 보장하지 않는다.

[WHATWG Fetch](https://fetch.spec.whatwg.org/#fetch-method)의 호출과 오류 구분을 비교하고 고정 의존성의 [클라이언트 옵션](https://docs.rs/reqwest/0.12.28/reqwest/struct.ClientBuilder.html), [본문 수신](https://docs.rs/reqwest/0.12.28/reqwest/struct.Response.html)과 [작업자 수명](https://docs.rs/tokio/1.53.1/tokio/runtime/struct.Runtime.html)을 참고했다. 실제 기기·운영망, 스트리밍과 웹 전체 출처 정책의 일치는 판정하지 않았다.
