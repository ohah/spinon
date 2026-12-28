# S08 · SC-DIAG-001 위치 지정 진단

2026-12-28 · 0.1.0-draft · [시나리오](../spec/0009-conformance-scenarios.md) · [지원하지 않는 값의 처리](../spec/0008-css-compatibility.md)

- 대상은 Rust의 RuntimeBlockPositioningV1과 RuntimeRootHtmlTextPaintV1, 브라우저다. [배치 변환](../crates/spinon-style-to-layout/src/projection/style_values/positioning_values.rs)과 [프로필 선택](../crates/spinon-style-to-layout/src/projection/style_values.rs)을 기준으로 한다. 첫 프로필은 sticky를 거부한다. 두 번째 프로필과 Chrome 159는 기본 sticky를 허용한다. 개별 조상의 제약이나 스크롤 결과는 이 검사에서 판단하지 않는다.
- Node 24.20.0의 개발 명령 check-css에서 PostCSS 8.5.35로 원본의 선언 목록 또는 스타일 규칙을 읽는다. unsupported-sticky.css는 첫 줄 첫 열부터 position: sticky; top: 0;을 넣고 둘째 줄에 display: block;을 둔다. Android와 iOS의 첫 프로필에서 종료 6, BUILD, error, CSS_POSITION_UNSUPPORTED, 원본 파일명과 행·열 1·1, position과 sticky 및 사유가 단 한 번 나타나야 한다. web과 두 모바일의 루트 HTML 프로필은 이 입력에서 종료 0이다. display: block과 position: relative 양성 입력은 모든 대상에서 성공해야 한다.
- 선언 순서를 바꾸면 실제 위치가 이동해야 한다. 같은 선언을 두 위치에 두면 위치마다 한 번씩만 지적한다. 잘못된 선택자와 깨진 블록은 원본 위치에서 별개 오류로 거부한다. 주석, 문자열과 사용자 지정 속성 내부의 철자는 세지 않는다. 지원 밖 규칙은 검사한 것으로 처리하지 않는다. 도구 입력은 일반 UTF-8 파일로 제한하고 진단에 상위 절대 경로·파일 전체를 출력하지 않는다.
- 입력을 먼저 해시로 고정하고 두 번 실행해 원본 JSON과 종료값, 음성 대조와 변조 거부를 검증한다. CLI의 개발 시점 진단으로 한정한다. 네이티브 기기 실행이나 전체 CSS 지원, 공개 진단 체계로 확장하지 않는다.
