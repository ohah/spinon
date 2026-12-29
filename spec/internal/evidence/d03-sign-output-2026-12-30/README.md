# D03 · 로컬 복구 승인 파일을 끝까지 쓰지 못한 경우

2026-12-30 · 0.1.0-draft · [계획](../../../../plan/d03-sign-output.md) · [저장 규칙](../../0107-offline-recovery.md#복구-승인의-두-파일-저장) · [이전 실행](before.log) · [중간 실행](replaced.log) · [수정 후](after.log)

macOS ARM64, Node 24.20.0, Rust 1.100.0의 로컬 폴더에서 임시 키로 실행했다. [서명 시험](../../../../packages/cli/test/ota-release.test.mjs)과 [그래프 시험](../../../../packages/cli/test/ota-metadata.test.mjs)의 출력에서 개인 경로가 들어간 실패 스택을 제외했다.

| 조건 | 이전 5d0f9e0d0 | 수정 후 |
| --- | --- | --- |
| 기존 release.json, 파일·디렉터리·링크·끊어진 링크 | 기존 항목 유지 | 기존 항목 유지 |
| 기존 release.sig, 위 네 종류 | 새 release.json도 남음 | 기존 항목만 남음 |
| 자식 프로세스의 실제 파일 크기 제한 | EFBIG 뒤 release.json이 남음 | EFBIG 뒤 출력 없음 |
| 같은 대상에 서로 다른 순번 12개 동시 서명 | 한 쌍 | 한 쌍 |
| 실제 그래프의 서명 충돌 해결 후 재시도 | 충돌 직후 본문이 남아 실패 | 순번 1과 복구 순번 2로 서명, Rust의 측정·발행·수신에서 B 확인 |

이전 구현에서 위 11개 시험 중 6개가 실패했다. 중간 구현에서는 마지막 동기화와 반환 사이에 본문을 교체해도 성공했다. 경로를 다시 조회한 뒤에는 같은 길이의 새 파일과 짧아진 원래 파일, 사라진 이름을 모두 거부했다. 다른 파일로 바뀌었다면 보존했다. 최종 두 시험 파일의 43개 검사가 통과했다.

- 각각의 파일에서 식별자 조회, 첫 7바이트 쓰기 뒤, 동기화, 닫기 단계의 오류를 주입했다. 부분 쓰기 뒤의 ENOSPC는 디스크를 실제로 채워 발생시킨 오류와 구분한다. 정리 가능한 경우에는 두 이름이 모두 없어졌고 같은 입력이 재시도에 성공했다.
- 다른 작업의 파일과 링크는 보존했다. 삭제 실패를 주입한 경우에는 첫 쓰기 오류와 정리 오류가 함께 전달됐고 실패한 서명 파일 7바이트가 남았다. 이때 본문은 정리됐다.
- [로컬 발행과 수신](../../../api/cli.md#로컬-ota-발행과-수신)은 iOS arm64를 대상으로 지정한 그래프에서 release.json, release.sig, manifest.json을 바이트 단위로 비교했다. 모바일 앱 실행이나 운영 서버 발행, 강제 종료 뒤의 정리는 이 결과에 포함되지 않는다.

```sh
node --test --test-reporter=spec --test-name-pattern='자리에|파일 크기 제한으로|동시에 서명|서명 충돌을 해소' packages/cli/test/ota-release.test.mjs packages/cli/test/ota-metadata.test.mjs
node --test --test-reporter=spec packages/cli/test/ota-release.test.mjs packages/cli/test/ota-metadata.test.mjs
```
