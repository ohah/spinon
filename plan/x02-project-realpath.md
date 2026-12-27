# X02·X03 · 프로젝트 경로 별칭과 진단

2026-12-28. macOS에서 TMPDIR가 /var 아래에 있을 때 Vite가 중첩 모듈을 /private/var 경로로 반환했다. 직접 compile을 호출한 검사에서 src/value.ts의 window 경고가 비었고 같은 앱의 소스맵 길이가 10바이트 달랐다. CLI의 projectInfo는 이미 프로젝트 루트에 realpathSync를 사용한다.

[재현 입력](../packages/cli/test/boundary.test.mjs)은 같은 프로젝트를 가리키는 실제 경로와 한글·공백이 든 심볼릭 링크다. 두 번들러 모두 Node 24의 iOS 개발 빌드에서 src/value.ts의 window 진단을 1행 18열로 표시하고, 두 경로의 JS·소스맵 해시가 같아야 한다. 기존 경계 검사에서 프로젝트 바깥 모듈은 계속 제외하고 Node 내장 모듈은 거절해야 한다. 웹·Android·iOS와 개발·운영 조합은 기존 검사를 다시 실행한다.

## 결과

Node 24.20.0에서 별칭 검사는 수정 전 빈 진단 배열로 실패했다. 수정 후 두 번들러가 각각 실제 경로와 같은 진단 위치와 파일 해시를 냈다. 시스템 TMPDIR를 그대로 사용해 경계·CLI 검사 9건과 CLI 전체 43건을 통과했다. 이 검사는 컴파일러 직접 호출 경로를 포함한다. CLI는 이미 실제 경로로 프로젝트를 열고 있었다.

```sh
node --test packages/cli/test/boundary.test.mjs packages/cli/test/cli.test.mjs
node --test packages/cli/test/*.test.mjs
```
