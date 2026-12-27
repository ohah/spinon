# 0117 · 개발 노드의 소스 연결

**계약 버전** `0.1.0-draft` · X19·X13 · 첫 공식 지원 버전 미정

[사용법](../api/cli.md#문서-트리-조회) · [MCP](../api/mcp.md) · [관찰과 비교](evidence/x19-source-2026-12-28/README.md)

- 개발용 React 문서 앱의 [기존 노드](0113-document-inspect.md)에 선택적으로 location을 붙인다. file은 프로젝트 기준 상대 경로, line과 column은 JSX 시작 태그의 <를 기준으로 1부터 센 행과 UTF-16 열이다. 같은 태그를 반복 생성하면 여러 노드가 같은 위치를 가질 수 있다.
- [소스 변환](../../packages/cli/src/source-locations.mjs)은 앱 프로젝트의 jsx·tsx 확장자와 지원하는 9개 기본 태그를 대상으로 한다. 파일 이름에는 문자, 결합 부호, 숫자, 공백, 점, 밑줄, 하이픈과 경로 구분자 /를 허용한다. 240자를 넘는 경로, 프로젝트 밖과 node_modules는 제외한다. 셸의 main, 텍스트, createElement 호출, 미지원 경로에는 location이 없다.
- [번들러의 공통 검사](../../packages/cli/src/boundary.mjs)가 원본 태그를 찾고 magic-string으로 data-spinon-source에 숫자를 삽입한다. 생성한 소스맵은 Vite와 [Rspack](../../packages/cli/src/rspack-source.cjs)의 다음 변환에 전달한다. 같은 파일·태그·행·열에서는 처리기만 수정해도 표식이 유지된다. 일반 build·analyze와 그래프 빌드는 표식을 생성하지 않는다.
- [모바일](../../crates/spinon-ffi/src/runtime_gpu/ffi/inspect.rs)과 [웹](../../packages/cli/src/web-tree.mjs)은 태그에 붙은 1 이상 2의 48제곱 미만의 정수만 노드 배열 여섯 번째 값으로 보낸다. [수신기](../../packages/cli/src/tree.mjs)가 형식을 검사한다. [세션](../../packages/cli/src/session.mjs)은 빌드가 바뀔 때 표를 바꾸고 같은 태그에 해당하는 위치만 붙인다. 표식 자체나 앱에서 보낸 파일 경로를 반환하지 않는다. 빌드 실패로 이전 화면을 유지하면 그 화면의 표도 유지한다.
- 표식은 디버깅 단서다. 앱이 속성을 조작하면 잘못 연결될 수 있다. 예약 속성을 직접 지정하거나 속성 선택자로 참조하지 않는다. 모바일에서는 태그마다 추가 속성의 커밋 비용이 있으며 기존 문서 커밋과 [트리 한도](0113-document-inspect.md)가 적용된다. 편집기 실행, 전체 CSS 규칙 추적과 임의 소스 파일 읽기는 제공하지 않는다.
