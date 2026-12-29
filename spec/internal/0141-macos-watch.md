# 0141 · macOS 개발 입력 감지

2026-12-28 · 0.1.0-draft · X02·X03·X07·X11·X18 · [계획](../../plan/x07-macos-watch.md) · [실행 기록](evidence/x07-macos-watch-2026-12-28/README.md)

```sh
node packages/cli/src/main.mjs dev --project ./people --platform web --bundler rspack
```

- [개발 서버](../../packages/cli/src/dev.mjs)와 [미리보기](../../packages/cli/src/preview-app.mjs)는 [같은 Vite 감시 설정](../../packages/cli/src/watch-project.mjs)을 쓴다. 번들러가 Rspack이어도 감시는 Vite가 맡는다. 프로젝트 파일을 제공하는 별도 HTTP 서버는 만들지 않는다.
- macOS의 기본값은 파일과 디렉터리 상태 확인이다. 일반 입력과 바이너리 입력의 기본 간격은 250ms다. CHOKIDAR_USEPOLLING을 지정했거나 macOS 이외의 플랫폼이면 감시 옵션을 따로 설정하지 않는다. 감시자의 환경 설정이 주기를 바꿀 수 있다.
- dev는 JS·TS와 해당 프레임워크 컴포넌트를 본다. 문서 모드는 루트 App.css와 PNG, 청크 모드는 추가로 CSS와 TTF를 본다. preview-serve는 JS·TS와 PNG, App.css와 spinon.json을 본다. 각 모드에서 감시할 입력을 정한 함수로 일반 파일을 거르며 생성·삭제를 알 수 있도록 디렉터리는 제외하지 않는다. Vite 자체의 node_modules와 Git 경로 제외를 유지한다.
- 변경 알림은 기존 대기와 병합을 거친다. 연속 변경의 중간 상태, 메타데이터가 같은 덮어쓰기 감지와 갱신 시간 상한은 보장하지 않는다. 빌드·오류·세대 처리와 종료 시 감시자를 닫는 동작은 기존 [CLI 계약](../api/cli.md)과 [미리보기 계약](../api/preview.md)을 따른다. 큰 프로젝트의 주기적 파일 접근과 전력 비용은 미측정이다.

## 생성 직후의 덮어쓰기

[비교 계획](../../plan/x07-watch-initial-sample.md) · [실행 기록](evidence/x07-watch-initial-sample-2026-12-29/README.md)

- macOS 기본 설정에서 Vite가 일반 파일의 생성과 상태를 함께 보내면 250ms 뒤 그 파일을 한 번 더 확인한다. 처음 보고한 파일과 장치 번호, 파일 번호, 길이, 수정 시각 또는 상태 변경 시각이 다르면 change를 전달한다. 그전에 변경이나 삭제가 도착하면 별도로 확인하지 않는다.
- 후속 확인과 같은 상태의 변경 통지가 500ms 안에 뒤늦게 도착하면 첫 통지만 합친다. 다른 상태는 즉시 전달한다. 파일을 읽지 못하면 추가 통지를 만들지 않는다. 감시를 닫으면 대기 중인 확인을 취소한다. 일반 입력의 주기나 사용자 지정 감시 설정을 바꾸지 않는다.

## 프로젝트 폴더와 원본 경로

2026-12-29 · 0.1.0-draft · [한글 이름의 재현과 검사](evidence/x07-volume-paths-2026-12-29/README.md)

macOS에서 [프로젝트 위치](../../packages/cli/src/common.mjs)는 운영체제가 돌려주는 실제 경로를 쓴다. 프로젝트 설정, Vite·Rspack 번들, Vue·Svelte 입력과 React 교체용 모듈이 같은 루트를 사용한다. 한글 조합 방식이 달라도 같은 디렉터리인 경우 소스맵에는 프로젝트 루트에 상대적인 App.jsx 등이 남는다. 서로 다른 디렉터리로 보관하는 볼륨에서는 이름 표기가 비슷해도 합치지 않는다. 이 규칙은 프로젝트 루트에 적용한다. 모든 하위 경로 별칭이나 메타데이터가 같은 덮어쓰기의 감지까지 보장하지 않는다.
