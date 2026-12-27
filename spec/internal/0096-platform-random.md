# 내부 인터페이스 0096 · 운영체제 난수와 UUID

**0.1.0-draft** · J08 · [계획](../../plan/j08-random.md) · [실행 근거](evidence/j08-random-2026-12-27/README.md)

Android와 Apple의 [지속 세션 바인딩](../../native/v8/src/spinon_random.inc)이 소유 스레드에서 플랫폼 표준 라이브러리의 arc4random_buf를 호출한다. 웹에서는 브라우저 API와 보안 컨텍스트 정책을 따른다. 다른 호스트에 대체 난수원을 설치하지 않는다.

```js
const storage = new Uint8Array(24);
const view = storage.subarray(4, 20);
const same = crypto.getRandomValues(view) === view; // true
const id = crypto.randomUUID(); // 버전 4 UUID 문자열
```

- getRandomValues는 고정 길이 일반 버퍼의 정수형 뷰에만 쓴다. 빈 뷰를 허용한다. 뷰의 바이트 오프셋과 길이로 범위를 제한하며 참조를 보관하지 않는다.
- 잘못된 수신자, 뷰가 아닌 인수, 공유·가변 저장소는 TypeError다. 부동소수점 뷰와 DataView는 TypeMismatchError, 65,536바이트 초과는 QuotaExceededError다. 거부한 입력에는 쓰지 않는다.
- randomUUID는 플랫폼에서 16바이트를 받아 버전과 variant 비트를 지정한 뒤 소문자 36자 문자열을 만든다. 앱이 교체한 JS 난수 함수를 경유하지 않는다.
- SubtleCrypto, 앱 신뢰 정책과 실기기 품질 검증은 미포함이다. 시간 관련 동작은 [세션 단조 시계](0090-scheduler-clock.md)와 구분한다.
