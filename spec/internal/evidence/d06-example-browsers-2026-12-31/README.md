# 웹 예제 검사 뒤의 전용 브라우저 종료

2026-12-31 KST · 0.1.0-draft · [사전 비교 계획](../../../../plan/d06-example-browsers.md) · [공통 수집기](../../../../packages/cli/scripts/record-host.mjs) · [기존 종료 계약](../d06-record-close-2026-12-31/README.md)

## 결과

- [명령 기록기](../../../../packages/cli/test/example-close.test.mjs)로 카운터, 제목, 폭 변경과 버튼 이름 검사를 각각 별도 프로세스로 실행했다. [변경 전](before.log)에는 열기 반환 직전 SIGTERM과 첫 동작 반환 직전 SIGINT를 받은 여덟 경우 모두 close 명령이 빠졌다. 일반 예외와 종료 명령 실패 여덟 경우에는 종료 요청이 있었지만 이름 충돌과 종료 후 목록을 검사하지 않았다. 예외가 발생하면 항상 창이 남았다는 뜻은 아니다.
- [변경 후](after.log)에는 열기 전에 임의로 고른 이름을 확인했다. 진행 중인 명령이 반환하면 이 실행의 세션만 닫고 목록에서 사라졌는지 확인했다. 신호를 받은 경우에는 원래 신호로 종료했고 예외와 종료 명령 실패는 오류로 남았다. 기록기의 다른 세션에는 명령을 보내지 않았다.
- macOS arm64, Node 24.20.0, Headless Chrome 159에서 두 번들러의 웹 프로덕션 빌드 8개를 비교했다. [실행 요약](chrome.json)에 빌드 파일, 명령 순서, 관찰값과 세션 확인 결과를 담았다. 숫자 0~3과 접근성 이름, 제목과 주소의 추가·교체·복귀, 599·600·599 너비의 입력 유지와 CSS, 버튼 이름 일곱 단계가 통과했다. 실행을 마칠 때마다 세션 목록은 비어 있었다.
- 카운터의 기준은 CLI가 생성한 기본 예제다. 처음에는 packages/cli/examples/counter를 넣어 숫자 0 대신 추가가 표시되어 실패했다. 이때도 close 뒤 목록은 비어 있었다. [실제 중단 검사](../../../../packages/cli/scripts/check-counter-close.mjs)는 Vite 기본 카운터에서 열기와 첫 snapshot이 실행된 뒤 명령 반환을 잠시 보류했다. 각각 SIGTERM과 SIGINT를 보내 전용 세션 삭제, 루프백 서버 종료, 신호 전달을 확인했다.
- [버튼 이름 기록](../s08-button-name-2026-12-28/README.md)의 검사는 웹 수집기의 해시가 달라지자 처음에 실패했다. [검사기](../../../../packages/cli/scripts/button-name/check.mjs)는 12월 28일의 두 원본과 [다음 날의 두 원본](../j12-activation-names-2026-12-29/README.md)을 구분한다. 네 메타데이터 중 하나와 파일 전체가 일치할 때만 당시 웹 수집기의 해시를 인정한다. 이전 활성화 검사기의 지문은 28일 기록에만 적용한다. 새 기록은 공통 수집기도 포함한다. 네 원본, 공백 추가, 부분 교체와 새 형식의 대조군, 틀린 해시를 비교했다. 기존 관찰값과 원본은 바꾸지 않았다.
- [최종 검사 발췌](regression.log)는 CI에 넣은 세 파일과 기존 수집 기록 두 파일의 로컬 결과다. 강제 종료 SIGKILL, 전체 시스템 중단과 OS의 다른 브라우저 창은 검사 범위 밖이다. 모바일 앱 실행은 이번 변경에 포함하지 않았다.

## 재현

저장소 루트에서 새 폴더를 사용한다. 아래 웹 검사는 기기에 앱을 설치하지 않는다. 각 실행 뒤 agent-browser의 목록에 전용 이름이 남지 않았는지 확인한다.

```sh
node --test packages/cli/test/record-close.test.mjs packages/cli/test/input-close.test.mjs packages/cli/test/example-close.test.mjs
node --test packages/cli/test/recorded-host.test.mjs packages/cli/test/record.test.mjs
node tools/conformance/check.mjs
out=$(mktemp -d)
cli=packages/cli/src/main.mjs
scripts=packages/cli/scripts
node "$cli" create "$out/default" --json
for bundler in vite rspack
do
  prefix="$out/$bundler"
  node "$cli" build --platform web --project "$out/default" --bundler "$bundler" --out "$prefix-counter" --json
  node "$scripts/check-counter.mjs" "$prefix-counter"
  node "$cli" build --platform web --project "$scripts/button-name" --bundler "$bundler" --out "$prefix-button" --json
  node "$scripts/button-name/web.mjs" "$prefix-button" "$prefix-results"
  node "$scripts/check-title.mjs" "$prefix-title" "$bundler"
  node "$scripts/rotation/web.mjs" "$prefix-rotation" "$bundler"
done
node "$scripts/check-counter-close.mjs" "$out/vite-counter"
agent-browser session list --json
```
