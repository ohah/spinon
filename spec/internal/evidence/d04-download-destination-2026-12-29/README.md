# D04 · 출력 경로를 사용할 수 없을 때 요청 생략

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/d04-download-destination.md) · [수신 규칙](../../0118-ota-stream.md#수신-경로-확인) · [회귀 검사](../../../../packages/cli/test/publisher.test.mjs)

macOS ARM64, Node 24.20.0, Rust 1.100.0에서 127.0.0.1의 HTTP 서버를 열고 404 응답 횟수를 기록했다. 동일한 명령에서 출력 이름만 바꾼 [수정 전](before.jsonl)과 [수정 후](after.jsonl)의 요청 횟수다.

| 마지막 경로 | 수정 전 | 수정 후 | 수정 후 사유 |
| --- | ---: | ---: | --- |
| 빈 디렉터리 | 1 | 0 | TransportOrStorage |
| 일반 파일 | 1 | 0 | TransportOrStorage |
| 끊어진 링크 | 1 | 0 | TransportOrStorage |
| 미사용 이름 | 1 | 1 | HttpStatus |

[자동 검사 기록](publisher.log)에서는 연결된 링크와 파일 밑의 잘못된 경로까지 포함한 다섯 경우에 요청이 없었다. Vite·Rspack의 Android·iOS용 서명 그래프 네 조합에서 정상 다운로드 직후 같은 경로에 재시도해도 서버가 받은 /file 요청은 한 번이었다. Vite Android 조합에서 서버가 첫 응답을 쓰기 전에 출력 경로에 다른 작업의 파일을 생성하자 다운로드는 이미 시작됐으므로 첫 요청은 발생했다. 기존 파일의 내용과 수신기의 임시 경로 정리를 확인했다. 기기, 외부 서버 및 실제 이용 요금은 측정하지 않았다.

```sh
node --test --test-reporter=spec packages/cli/test/publisher.test.mjs
```
