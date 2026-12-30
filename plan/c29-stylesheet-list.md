# C29 · 문서의 스타일시트 목록과 규칙 수명

2026-12-30 · [문서의 스타일 입력](../spec/internal/0033-c04-runtime-author-stylesheets.md) · [앱](../packages/cli/scripts/dom/sheets.js) · [문서 세션](../tools/css-reference/cssom-sheets/lifecycle.js)

## 구현 전 비교

d093853db의 렌더러 소유 HTML과 DOM 소유 HTML에는 style 요소와 CSS 계산이 있지만 document.styleSheets가 없다. macOS arm64의 표준 모드 Chrome 159.0.8154.113에서 [문서 수명 입력](../tools/css-reference/cssom-sheets/capture.mjs) 26행을 같은 문서에서 두 번 실행했다. 선택자 목록과 규칙 표기, 타입 변경과 재연결을 확인했다. Vite 앱의 기준은 배율 1, 2.625와 3에서 각각 13행이다. 수정 전 Android 17 ARM64 AVD와 iOS 26.2 Simulator는 앱에서 두 번씩 styleSheets 누락, 별도 V8 문서 전체에서는 첫 행에 false로 실패했다.

- 목록 객체와 규칙 객체의 참조, 번호와 열거 순서를 대조한다. 삽입 전에 만든 목록과 요소를 계속 사용한다. 문서에서 사라진 시트는 소유 요소가 null이지만 기존 규칙과 규칙의 시트 참조를 유지한다. 같은 텍스트나 같은 type을 다시 대입해도 시트가 바뀌며 title, media와 연관 없는 요소 변경에는 유지된다.
- 연결한 조상을 통째로 옮기거나, 분리와 재연결 사이에 조회하지 않아도 이전 시트가 살아나지 않아야 한다. 문서 변경 실패로 기존 연결이 끊기면 안 된다. 대량 조회, 번호 오버플로, 인수 변환 오류, CSS 문자열 안의 구분자와 중첩 규칙을 검토한다. 파서의 실제 규칙을 사용하고 원문에 단순한 구분자 분할을 적용하지 않는다.
- React 19.2.8 앱은 Vite 8.3.1 및 Rspack 2.2.7의 웹과 두 모바일 환경에서 버튼을 두 번씩 눌러 대조한다. DOM 소유 문서는 양 플랫폼의 제품 세션으로 비교한다. 규칙 삽입·삭제, 선언 편집, 외부 파일과 새 시트 생성자는 별도다. 기존 타입 허용 기준과 매개변수·공백의 Chrome 차이도 구분한다.
