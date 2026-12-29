# S08 · 터치 종료 변경 뒤 웹 개발 앱

2026-12-30 · 0.1.0-draft · [입력 절차](../../../../plan/s08-web-terminal.md) · [터치 결과](../s08-web-terminal-2026-12-30/README.md) · [이전 세 플랫폼 자료](../j12-routed-async-2026-12-29/README.md)

처음 재현할 때 웹 버튼 처리기를 수정한 개발 번들의 해시가 이전과 달라져 검사가 실패했다. 이전 두 웹 번들은 당시 처리기로 다시 빌드했다. 이전 모바일 네 조합은 현재 빌드 결과와 일치했다. 모바일에서 앱을 다시 실행한 기록은 여기에 포함하지 않는다.

이 폴더에서는 Vite와 Rspack이 각각 제공한 개발 앱을 macOS HeadlessChrome 159에서 agent-browser로 열었다. 마우스로 버튼을 두 번 누르고 스타일을 바꾼 뒤 다시 눌렀다. 처음에는 결과가 0이고 첫 두 클릭에서 각각 1 SRXEMF와 2 SRXEMF로 바뀌었다. CSS 교체로 버튼이 오른쪽으로 20 CSS px 이동했다. 다음 입력으로 아래로 16 CSS px 이동했고 결과는 계속 2 SRXEMF였다. 모든 단계에서 취소 상태가 유지됐다.

두 번들러에서 각각 장면 5개, 보고 5개, 화면 5장, 빌드·최종 결과·종료·MCP 기록을 보관했다. 장면마다 노드 13개와 변경 번호를 대조했다. 종료 뒤 조회 결과는 STALE이다. DOM의 보고 번호로 GPU 표시 완료를 판정하지 않는다.

```sh
node packages/cli/scripts/async/verify.mjs spec/internal/evidence/j12-routed-async-2026-12-29
for b in vite rspack; do
  node packages/cli/scripts/async/verify.mjs spec/internal/evidence/s08-terminal-async-2026-12-30 "$b" web
done
```

별도 경로에서 다시 관찰하려면 다음을 실행한다.

```sh
d=$(mktemp -d)
for b in vite rspack; do
  mkdir "$d/$b"
  SPINON_ASYNC_MCP=1 node packages/cli/scripts/check-css-counter.mjs "$d/$b/web" "$b" web unused unused async
done
```
