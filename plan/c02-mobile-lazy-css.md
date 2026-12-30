# C02 · 모바일에서 지연 청크의 스타일 적용

2026-12-30 · [웹 기준](../spec/internal/evidence/c02-web-lazy-css-2026-12-30/README.md) · [호환성](../spec/internal/0013-r15-ota-chunk-compatibility.md#runtimeid-호환-규칙)

## 구현 전 비교

macOS arm64와 Node 24.20.0에서 base.css를 가져오는 React 버튼이 panel.js를 열고 이 모듈이 panel.css를 가져온다. 324f46866에서 두 번들러의 웹 빌드는 성공하고 Android·iOS용은 모두 panel.js 1행 8열에서 BUILD로 실패했다. Chrome 159에서 먼저 관찰한 [기준 버튼](../tools/css-reference/deferred-styles.mjs)은 첫 클릭 전 빨강, 116 × 40이고 지연 CSS 두 개와 자식 한 개가 적용되면 녹색, 84 × 48이다. 모듈 평가 도중에도 녹색이고 이후 반복해도 모듈은 한 번만 실행된다.

- Vite와 Rspack의 실제 동적 대상이 소유하는 스타일을 기존 그래프 1의 순서 있는 resourceIds로 연결한다. 첫 화면에는 app.css만 둔다. 첫 화면 스타일이 없으면 이 파일도 필요 없다. 이미 적용한 스타일은 다시 추가하지 않는다. 한 스타일을 여러 동적 대상이 공유할 수 있다. JS의 정적 의존성에서 직접 실행하는 청크, 다른 기능의 진입점이나 여러 번 나열된 자원은 지연 전용 소유자로 쓰지 않는다.
- 검증된 한 스냅샷의 CSS·PNG·글꼴만 사용한다. 파일 개수와 바이트 합계는 모든 묶음에 함께 적용한다. 자식 가져오기 순환·중복, 다른 묶음의 자식을 직접 참조하는 경우, 이름·형식·원문과 참조의 불일치는 모듈 실행 전에 거부한다. 지연 요청 시 디스크나 서버에서 추가 파일을 읽지 않는다.
- V8의 정적 연결을 마친 뒤 동적 대상의 평가 직전에 정적 자식까지 필요한 스타일을 한 번에 반영한다. 문서 변경에 실패하면 기존 상태와 미적용 표시를 유지하고 JS를 실행하지 않는다. 같은 스타일을 두 모듈이 공유해도 첫 적용 순서를 유지한다. 호환 동작이 달라지므로 새 바이너리와 그 OTA 묶음에는 함께 발급한 새 runtimeId를 사용한다.
- Rust에서 잘못된 연결과 상태 보존, JS에서 실제 번들·해시·개발 출력, Android 에뮬레이터와 iOS 시뮬레이터에서 버튼 전환과 반복을 구분해서 검증한다. 실기기와 운영 배포는 따로 판정한다.

## 제출 전후와 서명 앱 검증 계획

첫 Android Vite 실행에서 스타일 문자열은 바뀌고 버튼은 84 × 48이 됐지만, 정적 자식 JS가 색을 읽었을 때 InvalidStateError가 발생했다. [제출한 장면의 조회 계약](../spec/internal/0142-layout-read.md)에 따라 강제 배치나 이전 색을 반환하지 않는다. 최초 사용한 지연 스타일에 대해 V8의 평가를 프레임까지 미루고 같은 문서와 배치가 제출됐을 때만 모듈을 실행한다. 연속 import 두 건과 두 번째 클릭을 함께 확인한다.

서명한 앱은 [기존 시나리오](../packages/cli/scripts/check-ota-app.mjs)와 같은 A부터 F까지의 그래프에 지연 전용 CSS를 둔다. 클릭 전에는 모두 16px, 이후에는 내장 A에서 28px, B에서 44px, F에서 36px 안쪽 여백을 예상한다. 실패와 재시작 뒤 B를 복구했을 때 지연 모듈의 소유권을 다시 검사한다. B와 F의 차이는 자식 spacing.css 하나여야 한다.

## 구현 뒤 확인

- Android 17 에뮬레이터와 iOS 26.2 시뮬레이터에서 Vite·Rspack 모두 두 import의 동일성, 첫 정적 자식의 녹색 조회, 클릭 전후 버튼 크기와 재클릭 시 실행 횟수 1을 확인했다. [첫 실패와 재검사, 로컬 서명 앱 42단계](../spec/internal/evidence/c02-mobile-lazy-css-2026-12-30/README.md)를 보관했다.
- [CLI 검사](../packages/cli/test/deferred-styles.test.mjs)는 첫 화면에 스타일이 없는 경우, 두 청크의 공유, 자식 파일만 바뀌는 경우와 잘못된 소유자를 비교한다. [내장 경로 검사](../crates/spinon-ffi/src/runtime_gpu/ffi/embedded/tests/deferred.rs)는 다른 기능 진입점, 정적 연결, 중복, 잘못된 본문과 한도 경계를 검사한다. [문서 변경 검사](../crates/spinon-runtime/src/session/modules/styles.rs)는 실패한 묶음의 재시도와 순서 보존을 확인한다.
- FFI의 ota-preview 단위 검사 95개와 런타임의 cli-document-style 검사 중 301개가 통과했다. 릴리스 전용 벤치마크 2개는 실행하지 않았다. 저장 공간과 시스템 메모리 압박으로 전체 실행을 중단해 최종 런타임 집계에서 root_html_grid, matrix, session::ua_cascade::runtime_layout::에 해당하는 519개를 뺐다. Rust 서식, 워크스페이스와 두 기능별 Clippy를 확인했다. 일반 URL, 기능별 진입 스타일과 실기기는 이 결과에 포함하지 않는다.
