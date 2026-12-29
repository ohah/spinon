# 수신 한도를 넘긴 시점 확인

2026-12-29 · D03 · 0.1.0-draft · [사전 판정](../../../../plan/d03-download-size.md) · [전송 계약](../../0118-ota-stream.md#수신-중단-시점의-크기) · [명령 실행 기록](publisher.log)

기존 명령은 두 경로 모두 `{"reason":"Size"}`를 반환했다. [루프백 시험](../../../../packages/cli/test/publisher.test.mjs)에서 Vite Android 서명 묶음에 한도 7바이트를 적용했다. 서버가 아래 지점에서 전송을 멈춘 상태로 응답을 끝내지 않아도 제한 시간보다 먼저 실패했고 출력과 임시 폴더가 남지 않았다.

| 서버 응답 | source | 크기 필드 |
| --- | --- | --- |
| Content-Length 99285, 본문 없음 | content-length | declaredBytes 99285 |
| Content-Length 9007199254740993, 본문 없음 | content-length | 안전한 정수 범위를 넘어 생략 |
| 분할 전송으로 첫 8바이트만 전송 | body | observedBytes 8 |

한도와 중단 시점만 기록했다. 주소, 쿼리와 실제 본문은 오류에 넣지 않았다. macOS ARM64의 Node 24.20.0과 Rust 1.100에서 Vite·Rspack의 Android·iOS 대상 그래프 네 개를 생성했다. 각 묶음마다 크기를 선언한 응답과 분할 전송 모두 실제 길이에서 1바이트 모자라면 원인을 구분하고 정확히 같은 한도로 다시 시도하면 수신 파일과 원본이 일치했다. 기존 HTTP 상태, 손상, 서명, 제한 시간, 저장 경로 경합도 확인했다. 통신사 전송량, 운영 서버와 실기기 다운로드는 확인 범위 밖이다.

```sh
node --test packages/cli/test/publisher.test.mjs
```
