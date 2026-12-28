# D08 · 로컬에 보관한 문서

2026-12-29 · 0.1.0-draft · [계획과 판정 기준](../../../../plan/d08-version-site.md) · [지원표·예제·이전 안내](../../../versions.md)

macOS에서 Bun 1.4.2로 의존성을 고정 설치하고 Node 24.20.0, Rspress 2.0.22로 빌드했다. [버전 생성기](../../../../packages/docs/version-site.mjs)가 새 폴더에서 [검사기](../../../../packages/docs/check-site.mjs)를 실행한 뒤 버전 목록과 시작 페이지를 만든다.

- 예제의 create와 build를 각각 빈 경로에서 실행했다. 카운터를 Vite로 빌드한 결과 app.js, app.js.map, index.html과 진단 0건을 얻었다.
- 버전 폴더를 정적 서버로 열고 Chrome 159.0.8154.113의 별도 프로필에서 버전 선택 → CLI → 검색 → 마이그레이션 → 첫 제안 → 새로 고침을 실행했다. 버전 경로의 versions.html과 같은 절이 열렸다. 연결 요청을 같은 출처로 제한한 상태에서 로드맵은 status.json을 1회 읽었다. 원본 Markdown에서 집계한 314개 중 226개 완료와 체크박스 집계가 같았다. API 목록에 지원 완료 항목을 추가하지 않았다.
- 첫 버전 빌드에서는 C12.4의 두 캡처가 생성물에 없어 검사에 실패했다. 공용 폴더에 원본과 같은 바이트를 넣은 뒤 Android 840×630, iOS 1206×2622 등 이미지 6장의 실제 로드를 확인했다.
- 첫 검색에서 결과가 없을 때 Enter로 예외가 발생했고 색인 준비 중 입력한 첫 결과에는 .html이 빠졌다. 검색창의 결과 선택 키를 준비 상태에 한정하고 [색인에만 정적 파일 경로를 사용](../../../../packages/docs/search-hooks.mjs)했다. 초기화 중 방향키와 Enter, 검색 결과 선택과 페이지 재접속을 확인했다.
- 과거 기록에서 이미 없어진 경로를 안내하는 문구 200개는 그대로다. GitHub 원문 링크의 외부 응답, 실기기 브라우저, 배포 라이선스 선정과 공식 사이트 발행은 검증하지 않았다.

```sh
node --test packages/docs/*.test.mjs
bun run docs:build
node packages/docs/check-site.mjs
bun run docs:version --out ./spinon-docs-draft
```
