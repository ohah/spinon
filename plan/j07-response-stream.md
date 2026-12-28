# J07 · 앱에서 생산하는 응답 본문

2026-12-28 · 0.1.0-draft

[Fetch 본문 추출](https://fetch.spec.whatwg.org/#concept-bodyinit-extract), [소비](https://fetch.spec.whatwg.org/#concept-body-consume-body)와 [분기](https://streams.spec.whatwg.org/#readablestream-tee)를 기준으로 Chrome 159와 Vite 8.3.1·Rspack 2.2.7로 빌드한 Android 37.1 AVD, iOS 26.2 시뮬레이터의 같은 JS 입력을 비교한다.

- new Response(stream)은 원래 스트림을 반환한다. 잠금 중이거나 이미 읽은 스트림은 거절한다. 읽기 시작 직후 bodyUsed와 잠금이 true이며 읽은 뒤 잠금이 남는다. 같은 원본을 공유한 다른 Response도 원본 사용을 관찰한다.
- 생산 시점을 나눠 UTF-8, JSON과 폼을 전달한다. 마지막 바이트가 오기 전에 첫 조각을 읽을 수 있고 잘못된 청크는 TypeError, 생산자의 오류는 동일한 사유다. 취소 사유는 원본에 한 번 전달된다. 거절 후 다시 읽으면 실패한다.
- 복제한 응답이 바이트를 공유해 한쪽 변경이 다른 쪽에 보이거나 한쪽만 취소해 원본이 끊어지면 실패다. 두 갈래 모두 취소하면 사유 두 개가 순서대로 전해진다. 한 갈래가 빨라도 나머지 갈래를 무제한 보관하지 않는다.
- 앱 생산 스트림의 모아서 읽기와 복제 대기는 각각 1 MiB와 4,096개 조각 이내로 제한한다. 경계 초과, 예외와 취소 시 메모리 해제 및 생산자의 취소 처리 실패를 검사한다. HTTP 수신 시점 변경과 요청 스트림, 실기기, 일반적인 객체 직렬화는 별도 범위다.

## 기준 환경에서 확인한 차이

초기 Chrome 159 비교에서 직접 reader.read()는 생산자 오류의 원본을 전달했으나 bytes(), text(), json(), arrayBuffer(), blob()은 TypeError로 바꿨다. [Fetch 본문 소비](https://fetch.spec.whatwg.org/#concept-body-consume-body)는 실패 사유 전달을 요구하므로 모바일의 사전 조건은 유지하고 Chrome의 일괄 읽기만 별도 기대값으로 기록한다. 반대로 Node 24.20.0의 복제는 한쪽에서 바꾼 바이트가 다른 쪽에도 반영됐다. 여기서는 Chrome에서 관찰한 분리를 유지한다.
