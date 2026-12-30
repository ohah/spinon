# 0131 · 문서 그래프의 전역 스타일

**0.1.0-draft** · X01 · [계획](../../plan/x01-graph-css.md) · [내장 그래프](0124-embedded-graph.md) · [실행 결과](evidence/x01-css-2026-12-28/README.md)

[모바일 내장 빌드](../../packages/cli/src/graph.mjs)는 프로젝트의 App.css를 UTF-8로 해석한다. BOM은 제외하고 줄바꿈은 보존한 바이트에 길이와 SHA-256을 부여한다. 비어 있거나 파일이 없으면 스타일 객체를 만들지 않는다. 웹은 기본적으로 HTML의 style에 같은 CSS를 쓴다. [여러 CSS 파일](0134-style-import.md)을 사용하면 별도 파일로 저장한다. [글꼴](0132-graph-fonts.md)을 지정하면 웹은 별도 CSS를 저장하고 모바일은 글꼴 선언을 별도 참조로 옮긴다.

- 형식 1을 사용한다. 자원 ID는 app.css, 종류는 stylesheet, MIME은 text/css다. main의 진입 청크 resourceIds에 정확히 한 번 넣는다. JS의 문자열이나 앱 파일 경로에서 스타일 주소를 유추하지 않는다. 분석 결과의 totals.stylesheet에는 스타일의 개수와 UTF-8 바이트가 들어간다.
- 내장한 HTML에는 빈 style 하나만 둔다. [호스트](../../crates/spinon-ffi/src/runtime_gpu/ffi/embedded.rs)는 모든 객체 확인 후 스타일의 연결, MIME, 텍스트와 1 MiB 한도를 검사한다. 연결이 없는 두 번째 스타일, 다른 청크에서의 직접 참조, 허용된 스타일 가져오기·배경 PNG·단일 글꼴 이외의 참조, 빈 객체, NUL과 대소문자를 구별하지 않는 종료 태그 시작 문자열을 거절한다. 내장 컨테이너 전체의 8 MiB 한도도 적용한다.
- 렌더 큐의 같은 작업 안에서 [문서 스타일](../../crates/spinon-runtime/src/host/document/root_html.rs)을 먼저 바꾼다. 이때 CRLF와 CR을 LF로 바꾼다. 실패하면 JS를 실행하지 않는다. 첫 앱 실행에만 사용한다. 표면 복귀는 같은 문서와 모듈 인스턴스를 유지한다. 이 기능으로 개발 서버의 스타일 교체용 C 인터페이스를 켜지 않는다.

로컬 스타일 가져오기와 [배경 PNG](0134-style-import.md#로컬-png-배경)는 0134를 따른다. 웹은 CSS와 그림을 별도 파일로 저장하고 모바일은 그림 주소를 그래프 자원 ID로 바꾼다. 이 처리는 CSS 전체의 문법 검사까지 포함하지 않는다. 전체 의존성 추출은 C02, 서명된 설치본 선택과 복구는 D02·D06에서 별도로 판정한다.
