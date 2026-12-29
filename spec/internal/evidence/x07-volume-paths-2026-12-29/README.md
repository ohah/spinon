# X07 · macOS의 한글 프로젝트 경로

2026-12-29 · 0.1.0-draft · [판정 기준](../../../../plan/x07-volume-paths.md) · [파일 감지 계약](../../0141-macos-watch.md)

## 재현

macOS ARM64, Node 24.20.0에서 코드와 도구를 고정하고 임시 프로젝트만 HFS+ RAM 디스크와 APFS에 만들었다. 기준 f8e2ed018에서 JS 363건 중 HFS+는 [9건 실패](failures.txt), APFS는 363건 통과였다. 입력 장면이나 기기 성능을 측정한 검사가 아니다.

- [변경 전](before.jsonl)에는 사용자가 지정한 한글 폴더와 운영체제에서 열어 돌려준 한글 폴더가 HFS+에서 다르게 표기됐다. 같은 디렉터리에서 Vite가 `한글 앱/App.jsx`와 `App.jsx`를 각각 기록했다. 그 결과 원본 찾기 3건과 파일·소스맵 재현 4건이 실패했다. 같은 입력의 Rspack과 APFS에서는 폴더가 붙지 않았다.
- [변경 후](after.jsonl)에는 운영체제가 준 프로젝트 루트를 기준으로 개발 서버, React 교체, 일반 빌드와 Vue·Svelte 컴파일러의 경계를 맞췄다. 두 번들러 모두 입력 위치와 관계없이 `App.jsx`를 기록했고 소스맵 해시는 번들러별로 일치했다. [테스트](../../../../packages/cli/test/volume-paths.test.mjs)는 조합형과 분리형 경로가 서로 다른 폴더라면 다른 소스를 써서 섞이지 않는지 확인한다. 링크로 대체한 진입점도 거절해야 한다.
- OTA 수신과 충돌한 파일의 실제 이름은 해당 볼륨에서 디렉터리를 읽은 값으로 고정했다. 수신 거부 후 같은 한 항목만 있고 내용은 유지돼야 한다. 수신 코드는 그대로다.
- HFS+에서 연달아 두 바이트를 쓰면 수정 시각과 상태 변경 시각이 모두 유지되는 경우가 있었다. `sameTimes`는 연속 두 쓰기의 결과다. 감시 테스트에서만 같은 길이로 덮어썼을 때 수정 시각이 그대로면 1초 앞으로 지정한다. 기존의 메타데이터 비교 방식과 한계는 유지한다.

## 재검사

저장소 루트에서 아래 명령을 실행한다. 서로 다른 파일시스템에서 확인하려면 각 볼륨의 임시 경로로 TMPDIR을 바꿔 실행한다. [실제 경로 비교](../../../../packages/cli/test/volume-paths.test.mjs), [Vite 변경 감지](../../../../packages/cli/test/watch-project.test.mjs)와 [OTA 수신 충돌](../../../../packages/cli/test/publisher.test.mjs)은 독립 검사다.

```sh
node --test packages/cli/test/volume-paths.test.mjs packages/cli/test/refresh-map.test.mjs \
  packages/cli/test/watch-project.test.mjs packages/cli/test/analysis.test.mjs \
  packages/cli/test/cli.test.mjs packages/cli/test/publisher.test.mjs
```
