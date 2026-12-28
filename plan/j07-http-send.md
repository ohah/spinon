# J06·J07 · HTTP 요청을 나누어 보내기

2026-12-28 · 0.1.0-draft

[Fetch의 duplex](https://fetch.spec.whatwg.org/#dom-request-duplex)와 [reqwest의 본문 연결](https://docs.rs/reqwest/0.12.28/reqwest/struct.Body.html#method.wrap)을 참고한다. 기존 0123 단일 출처·동시 8건·15초·1 MiB 제한은 그대로 적용한다. POST에 duplex가 half인 ReadableStream을 허용한다. 로컬 객체와 전송을 분리해 비교한다.

- Chrome 159, Android 37.1 ARM64 AVD, iOS 26.2 시뮬레이터의 Vue 3.5.48 앱에서 생성·거절·복제·이동·잠금과 바이트 결과를 Vite 8.3.1과 Rspack 2.2.7로 비교한다. 원본을 이동한 경우 즉시 잠기고 사용한 상태가 되어야 한다. 다른 본문으로 대체한 경우 원본을 사용하지 않는다.
- 모바일은 로컬 HTTP/1 서버가 AB를 관찰한 뒤에만 별도 GET을 완료하고, 앱은 그 결과를 읽은 다음 CDEF를 공급한다. 서버의 순서와 합계, 앱이 받은 응답을 확인한다. Chrome의 로컬 HTTP/1 전송 가능 여부는 별도 기록한다.
- 읽기 요청은 전송 작업자가 요구할 때 한 번만 허용한다. 빈 조각도 4,096개 한도에 센다. Rust와 JS에서 잘못된 타입·초과·중복·취소·종료 후 전달을 검사한다. 명시적 종료 전 응답과 생산자 중단은 성공할 수 없다. 이미 보낸 데이터를 서버에서 되돌리는 보장은 없다.
- 기존 수신 대기·폼·취소·기본 비활성 설정을 재검사한다. 외부 HTTPS, 실기기, HTTP/2, 공개 릴리스의 지원 범위를 판정하지 않는다.
