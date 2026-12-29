# D03 · 수신 검증기 출력 한도

2026-12-30 KST · 0.1.0-draft · [계획](../../../../plan/d03-download-report.md) · [계약](../../0110-local-publisher.md#수신-도구의-출력-크기) · [검사 코드](../../../../packages/cli/test/ota-download-report.test.mjs)

macOS ARM64, Node 24.20.0에서 CLI를 별도 프로세스로 실행했다. 동기 실행으로 8 MiB와 그보다 한 바이트 큰 표준 출력을 대조했다. pull-url은 루프백 HTTP 서버와 시험용 도구를 썼다. 서버는 본문 한 바이트를 보내고 CLI는 --max-wire-bytes 1로 실행했다. 도구는 한글이 들어간 성공 JSON 뒤에 공백을 채웠다. 한도가 넘는 경우에도 UTF-16 길이는 한도보다 짧다.

| 검증기의 출력과 서버 상태 | [45f852bd8](before.log) | [변경 후](after.log) |
| --- | --- | --- |
| 8,388,608바이트, 본문 완료 | 종료 0 | 종료 0 |
| 8,388,609바이트, 본문 완료 | 종료 0 | 종료 4, OutputLimit |
| 8,388,609바이트, 서버와 검증기가 끝나지 않음 | 종료 3, Timeout | 종료 4, OutputLimit |

실패 뒤 새 출력 경로와 임시 실행·수신 폴더가 남지 않았다. 외부로 보낸 오류에 도구의 진단 원문과 비공개 경로가 없었다. 실행마다 요청과 도구 실행이 한 번씩 있었고 응답 연결은 닫혔다. 두 실패 이후 각각 같은 출력 경로로 정상 응답을 다시 요청해 성공했다. 이 비교에서 실제 OTA 서명을 검증하거나 기기에 설치하지 않았다.

```sh
node --test --test-reporter=spec packages/cli/test/ota-download-report.test.mjs
```
