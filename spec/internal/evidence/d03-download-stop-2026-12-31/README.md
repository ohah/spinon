# D03 · OTA 수신을 중단한 뒤의 결과

2026-12-31 KST · 0.1.0-draft · [계획](../../../../plan/d03-download-stop.md) · [계약](../../0118-ota-stream.md#수신을-중단할-때) · [CLI](../../../api/cli.md#ota-변경-파일-전송) · [검사 코드](../../../../packages/cli/test/ota-download-stop.test.mjs)

macOS 26.5.1 arm64, Node 24.20.0에서 같은 시험을 기준 커밋과 수정한 CLI에 각각 실행했다. 로컬 HTTP 서버가 먼저 한 바이트를 보냈다. CLI는 --max-wire-bytes 1과 --timeout-ms 1800으로 실행했다. 전용 검증기는 SIGTERM을 받아도 기다리며 4초가 되면 스스로 종료한다. 기록에서 term은 이 신호의 수신, fallback은 이 안전장치의 실행을 뜻한다.

| 첫 요청의 조건 | [3e3c70469](before.log) | [수정 후](after.log) |
| --- | --- | --- |
| during · 본문이 이어지지 않음 | Timeout, fallback | Timeout |
| after · 검증기가 성공을 출력하고 종료하지 않음 | Timeout, fallback | Timeout |
| size · 한 바이트를 읽은 뒤 한 바이트 추가 | Timeout, fallback | Size, 한도 1, 관찰 2 |
| disconnect · 서버가 본문 도중 연결을 종료 | Timeout, fallback | Interrupted |
| reject · 검증기가 입력을 먼저 거절 | Signature | Signature |
| early · 본문이 끝나기 전 검증기가 성공하고 종료 | Interrupted | Interrupted |
| parse · CLI가 성공 결과를 해석할 때만 2,100밀리초 지연 | 종료 0, 결과 공개 | Timeout, 미공개 |
| unavailable · 검증기에 실행 권한이 없음 | 종료 3, Interrupted | 종료 4, Unavailable |

기준에서 2개가 통과하고 6개가 실패했다. 수정 후에는 8개 모두 첫 요청이 실패한 시점에 출력과 임시 폴더가 남지 않았다. 서버 응답의 닫힘과 시작된 자식 프로세스의 종료를 확인했다. 검증기의 안전장치가 실행된 경우는 없었다. 같은 경로에 정상 자료를 명시적으로 다시 요청했을 때만 성공했다. 로그에는 시험의 진단 행과 집계를 발췌했다. 기준에서 첫 판정에 실패한 경우에는 재시도까지 진행하지 않았다.

[별도 회귀 검사](regression.log)에서는 Rust 1.100.0의 실제 발행기와 [서명 묶음](../../../../packages/cli/test/publisher.test.mjs)을 사용했다. Vite와 Rspack의 Android·iOS 그래프 네 조합을 포함해 Node 120개와 Rust 59개가 통과했다. 표의 정지·거절 상황은 시험용 검증기로 만들었다. 운영 서버 장애, 모바일 기기의 설치나 백그라운드 복구를 측정하지 않았다.

```sh
node --test packages/cli/test/ota-download-stop.test.mjs
cargo test --locked -p spinon-ota --features local-publisher
node --test --test-concurrency=2 packages/cli/test/ota-*.test.mjs packages/cli/test/publisher.test.mjs
```
