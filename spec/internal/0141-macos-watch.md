# 0141 · macOS 개발 입력 감지

2026-12-28 · 0.1.0-draft · X02·X03·X07·X11·X18 · [계획](../../plan/x07-macos-watch.md) · [실행 기록](evidence/x07-macos-watch-2026-12-28/README.md)

```sh
node packages/cli/src/main.mjs dev --project ./people --platform web --bundler rspack
```

- [개발 서버](../../packages/cli/src/dev.mjs)와 [미리보기](../../packages/cli/src/preview-app.mjs)는 [같은 Vite 감시 설정](../../packages/cli/src/watch-project.mjs)을 쓴다. 번들러가 Rspack이어도 감시는 Vite가 맡는다. 프로젝트 파일을 제공하는 별도 HTTP 서버는 만들지 않는다.
- macOS의 기본값은 파일과 디렉터리 상태 확인이다. 일반 입력과 바이너리 입력의 기본 간격은 250ms다. CHOKIDAR_USEPOLLING을 지정했거나 macOS 이외의 플랫폼이면 감시 옵션을 따로 설정하지 않는다. 감시자의 환경 설정이 주기를 바꿀 수 있다.
- dev는 JS·TS와 해당 프레임워크 컴포넌트를 본다. 문서 모드는 루트 App.css와 PNG, 청크 모드는 추가로 CSS와 TTF를 본다. preview-serve는 JS·TS와 PNG, App.css와 spinon.json을 본다. 각 모드에서 감시할 입력을 정한 함수로 일반 파일을 거르며 생성·삭제를 알 수 있도록 디렉터리는 제외하지 않는다. Vite 자체의 node_modules와 Git 경로 제외를 유지한다.
- 변경 알림은 기존 대기와 병합을 거친다. 연속 변경의 중간 상태, 메타데이터가 같은 덮어쓰기 감지와 갱신 시간 상한은 보장하지 않는다. 빌드·오류·세대 처리와 종료 시 감시자를 닫는 동작은 기존 [CLI 계약](../api/cli.md)과 [미리보기 계약](../api/preview.md)을 따른다. 큰 프로젝트의 주기적 파일 접근과 전력 비용은 미측정이다.
