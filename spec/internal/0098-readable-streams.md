# 내부 인터페이스 0098 · 기본 읽기 스트림과 본문 수명

**0.1.0-draft** · J07 · [비교 계획](../../plan/j07-streams.md) · [실행 근거](evidence/j07-streams-2026-12-27/README.md)

[모바일 지속 세션](../../native/v8/src/spinon_streams.inc)은 JS 소유 스레드에서 기본 독자와 메모리 본문을 연결한다. 웹에서는 브라우저 구현을 쓴다.

```js
const response = new Response("abc");
const reader = response.body.getReader();
reader.read().then(({value}) => {
  console.log(new TextDecoder().decode(value)); // abc
  reader.releaseLock();
});
```

- ReadableStream은 start·pull·cancel을 받고 청크 수 기준 highWaterMark 기본값은 1이다. 0이면 읽기 대기가 생길 때 공급한다. 비동기 pull은 직전 실행이 끝난 후에 호출한다. 공급자는 enqueue, close, error와 desiredSize를 사용한다.
- getReader는 스트림을 잠근다. read가 처음 실행되거나 취소되면 본문을 사용 처리한다. 잠금 중에는 두 번째 독자, 본문 복제와 일반 읽기를 거부한다. releaseLock은 대기 중인 읽기를 TypeError로 거절한다. 취소 이유는 한 번만 생산자에 전달한다. close 뒤에는 대기열을 비운 다음 완료하고 오류는 대기 독자에 전달한다.
- values와 비동기 반복은 종료 시 잠금을 해제한다. 조기 종료는 기본적으로 취소하며 preventCancel을 사용하면 다음 독자가 이어서 읽는다.
- Blob.stream은 매번 새 독립 스트림을 돌려준다. Request와 Response의 body는 본문이 없으면 null이다. 메모리 바이트는 요구될 때 최대 65,536바이트 단위로 복사한다. 청크 크기를 웹과 동일하게 보장하지 않는다.
- 기본 독자 외에 [저장된 바이트의 BYOB 독자](0126-byob.md)를 선택할 수 있다. 사용자 정의 크기 함수, 바이트 전용 제어기와 생산자 스트림을 본문으로 입력하는 호출은 TypeError로 거부한다. [선택한 HTTP 전송](../api/network.md)은 전체 본문을 확보한 다음 노출한다. 파이프·점진적인 송수신과 전체 메모리 한도는 남아 있다.
