# 0114 · 개발 중인 문서 앱의 스타일 교체

**계약 버전** `0.1.0-draft` · X07

[명령과 예제](../api/cli.md#문서-앱의-스타일-교체) · [실행 근거](evidence/x07-style-reload-2026-12-28/README.md)

- [개발 서버](../../packages/cli/src/dev.mjs)는 문서 빌드의 JS와 소스맵이 직전 성공본과 모두 같고 런타임 오류가 없을 때만 새 App.css를 기존 문서에 적용한다. 프로젝트 파일 오류는 기존 세대와 화면을 유지한다. 정상 교체는 빌드 세대를 올린다. 교체 중 이전 조사 결과를 폐기하고 다음 보고를 기다린다. JS 변경 시 [React 모듈 교체](0116-react-refresh.md) 여부를 별도로 판정한다.
- 웹에서는 마지막 적용 이후 변경된 React 모듈이 있으면 새 CSS와 함께 적용한다. 전체 리로드가 필요하거나 style 요소·응답이 없으면 페이지를 다시 읽는다. style-available은 서버에서 제공할 준비가 끝났다는 뜻이다. 브라우저는 style의 textContent를 교체하고 새 세대의 진단·[조사](0113-document-inspect.md)를 연결한다. 기존 DOM의 조사 키는 보존한다.
- Android와 iOS의 [개발 앱](0111-mobile-document-preview.md)은 활성 렌더 큐에서 250ms마다 교체 파일을 확인한다. 드래그·관성 이동 중에는 대기한다. [CLI](../../packages/cli/src/native.mjs)는 trace.txt.css 파일을 원자적으로 교체한다. SPC1 네 바이트, 프로세스 번호, 요청 번호, 바이트 길이(각각 부호 없는 32비트 큰 끝 순서), UTF-8 CSS 순이다. 빈 문자열도 유효하다. 잘못된 식별자, 1MiB 초과, NUL과 style 종료 태그는 허용하지 않는다. [판독기](../../packages/cli/native/document_preview.h)는 수신할 파일을 열고 경로에서 지워 중복 적용을 막는다.
- cli-document-preview와 SPINON_CLI_PREVIEW 빌드의 [replace_style](../../crates/spinon-ffi/src/runtime_gpu/ffi/preview.rs)은 유효한 host와 호출 동안 유효한 CSS 바이트, 길이, 양의 제한 시간과 쓰기 버퍼·용량을 받는다. 세션 소유자가 html 아래 head의 유일한 style에 텍스트를 추가하거나 교체한다. JS로 평가하지 않는다. 빈 버퍼도 null은 허용하지 않는다. CSS 계산 대기 뒤 장면을 발행하면 0, 잘못된 인자·문서·레이아웃 실패는 0 이외의 값이다. 호출자는 성공 뒤 draw한다.
- 같은 PID와 요청 번호의 submitted를 확인하면 style-update를 보낸다. failed 또는 응답 대기 만료(3.5초, 기기 명령 대기 시간 별도)는 style-fallback과 전체 재시작으로 이어진다. 전체 재시작은 다음 앱 실행을 위해 JS와 셸을 함께 쓴다. 기기 연결 자체가 끊겨 재시작도 불가능하면 명령 오류다. 모바일에서 지원하지 않는 CSS의 표시 결과는 보장하지 않는다.
