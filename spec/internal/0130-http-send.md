# 0130 · HTTP 요청 스트림

2026-12-28 · 0.1.0-draft · J06·J07 · [계획](../../plan/j07-http-send.md) · [API와 사용 예](../api/network.md#요청을-나누어-보내기) · [비교](evidence/j07-send-2026-12-28/README.md)

[0123](0123-network-host.md)의 전송 호스트와 [0129](0129-http-receive.md)의 수신 큐를 유지한다. 내부 프로토콜이 바뀌어 Rust와 V8을 함께 다시 빌드한다. [Fetch 요청의 duplex](https://fetch.spec.whatwg.org/#dom-request-duplex)는 half만 사용한다. 모바일 전송 대상은 설정된 단일 출처의 POST다.

1. [Request 생성](../../native/v8/src/spinon_fetch_objects.inc)은 스트림 상태와 옵션을 확인한 뒤 원본을 사용한다. 원본을 이전할 때는 잠근 독자에서 새 스트림의 읽기 요청마다 한 번 읽는다. 복제는 [0128](0128-response-stream.md)의 두 갈래 정책을 따른다.
2. [전송 시작](../../native/v8/src/spinon_network_facade.inc)은 기존 start 콜백에 stream이 true인 JSON과 빈 본문을 전달한다. [Rust](../../crates/spinon-runtime/src/session/network/transport.rs)는 같은 출처·메서드·헤더·빈 본문 조건을 다시 확인한다. 정상 요청의 결과는 [기존 수신](0129-http-receive.md)과 같다.
3. [송신자](../../crates/spinon-runtime/src/session/network/upload.rs)는 [reqwest의 Body](https://docs.rs/reqwest/0.12.28/reqwest/struct.Body.html#method.wrap)가 다음 조각을 요청할 때만 준비 신호를 보낸다. 대기 중 반복 호출은 신호를 추가하지 않는다. [소유 스레드](../../crates/spinon-runtime/src/session/network.rs)가 network_reply의 메타데이터로 물음표 한 글자를 전달한다. JS는 같은 번호로 start를 한 번 호출한다. +는 바이트 조각, .은 빈 본문을 동반하는 정상 종료다. 한 조각을 담는 대기열을 사용하며 포인터 수명은 [C 계약](../../native/v8/include/spinon_v8.h)을 따른다.
4. JS와 Rust가 각각 조각 수와 합계를 검사한다. 송신자 소멸과 명시적 종료를 구분한다. 작업자가 종료를 읽기 전에 서버가 먼저 응답하면 실패다. 타임아웃·앱 보류는 기존 전송 정책을 적용한다. 취소하면 남은 읽기와 전송을 정리하고 늦은 응답을 무시한다. 앱의 모든 스트림이 보유한 메모리 합계, 실제 파일 접근, 외부 서버의 처리 결과까지 보장하지 않는다.
