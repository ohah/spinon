# C02 · 앱 원본의 요청과 실제 출력

2026-12-30 · macOS arm64 · Node 24.20.0 · Vite 8.3.1 · Rspack 2.2.7 · [계획](../../../../plan/c02-project-graph.md) · [계약](../../0105-bundler-graph.md#원본과-출력의-대조)

[비교 앱](../../../../packages/cli/scripts/project-graph/fixture.mjs)의 JS·TS 모듈 다섯 개, JS의 요청 열두 곳과 CSS의 요청 네 곳을 실제 빌드 결과와 대조했다. before.json은 197da5d34에 비교용 스크립트를 넣고 수집했고, after.json은 구현 후 같은 입력을 사용했다. 기존에는 projectGraph가 없어 수집기가 null을 기록했다.

| 도구 | 웹의 패널 청크 | Android와 iOS의 패널 청크 | routes.js 누락 위치의 변화 |
| --- | --- | --- | --- |
| Vite | chunk-Dj19inKL.js | chunk-B3QNYDwM.js | 2행 30열 유지 |
| Rspack | chunk-2.js | chunk-2.js | 행·열 없음에서 2행 30열로 변경 |

- App.jsx에서 요청한 ./title 세 곳은 title.ts 하나로 해석된다. unused.js는 두 도구 모두 읽었지만 최종 소속은 비어 있다. 두 경로에서 같은 패널을 열고 그 안에서 같은 전역 CSS를 두 번 요청한다. CSS 안의 가져오기·글꼴·클래스 조합·PNG 위치도 원본과 일치했다.
- 바뀐 보고서와 웹 실행 파일을 구분했다. 웹의 HTML·JS·맵·스타일·이미지·글꼴은 파일별 SHA-256이 모두 같았다. 모바일은 모든 객체의 길이와 해시를 확인하고, 임의 snapshotId를 빼고 비교한 매니페스트가 같았다. 프로젝트의 진단 정보는 서명 대상에 넣지 않았다.
- [실제 빌드 검사](../../../../packages/cli/test/graph-project-imports.test.mjs)는 위 여섯 조합의 독립 플러그인과 함께 별도의 순환 예제를 실행한다. Rspack에서 소스맵 없이 생성된 18바이트 app.js는 실제로 가져오는 0.js를 가리킨다. 원본이 있는 파일의 지도 누락은 계속 거부한다.
- 같은 도구로 입력 누락, 대상 중복과 누락, 오류 위치 두 곳, 중복 요청 제거, 출력 소속과 해석 대상, 스타일 열, JS 지정자, 전후가 함께 바뀐 HTML 해시, 객체 크기와 인라인 PNG의 출력 ID를 바꾼 임시 사본 13개를 모두 거부했다.

## 재현

저장된 두 기록은 첫 명령으로 대조한다. 두 번째 명령은 현재 소스에서 같은 입력을 다시 빌드한다. 마지막 명령의 경로는 아직 없는 파일로 지정한다. 고정한 출력 이름과 바이트를 비교할 때는 위의 환경을 사용한다.

```sh
node packages/cli/scripts/project-graph/verify.mjs spec/internal/evidence/c02-project-graph-2026-12-30
node --test packages/cli/test/graph-project-imports.test.mjs
node packages/cli/scripts/project-graph/capture.mjs /tmp/spinon-project-graph.json
```

모바일 결과는 빌드와 로컬 객체 대조다. 실기기 실행, Chrome 픽셀, 임의 패키지·플러그인 내부의 모든 요청과 실제 OTA 적용 범위는 여기서 판정하지 않았다.
