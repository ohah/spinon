# 0115 · 모바일 문서 앱 개발 오류 화면

**계약 버전** `0.1.0-draft` · X07

[개발 실행](../api/cli.md#문서-앱의-모바일-개발) · [실행 기록](evidence/x07-mobile-errors-2026-12-28/README.md)

1. `dev`가 [문서 앱](0111-mobile-document-preview.md)을 설치한 뒤의 오류를 대상으로 한다. 설치 전 첫 빌드 실패와 기기 연결 실패는 터미널에서 확인한다.
2. [개발 도구](../../packages/cli/src/native.mjs)는 빌드 오류, 스타일 파일 오류, 실행 오류를 구분한다. 예외 본문과 상위 경로를 포함하지 않는다. 앱 모듈의 안전한 파일 이름만 사용한다. 원본 행과 열이 모두 확인되면 1부터 센 숫자로 표시한다. 스타일 파일 오류는 App.css를 표시한다. 임의 메시지, 이스케이프된 제어 문자를 복원하거나 URL을 열지 않는다.
3. 앱 전용 trace.txt.issue 파일에는 현재 PID의 십진 표기와 줄바꿈, 안내 문구를 UTF-8로 저장한다. [판독기](../../packages/cli/native/document_preview.h)는 다른 PID, NUL이 있는 파일, 512바이트를 넘는 파일을 무시한다. [Android](../../packages/cli/native/SpinonActivity.java)는 TextView, [iOS](../../packages/cli/native/ios.mm)는 UILabel을 사용한다. 개발 앱이 활성일 때 렌더 큐에서 250ms마다 갱신을 확인한다. 화면이 아직 제출되지 않았어도 안내를 그린다.
4. 빌드 실패는 기존 앱을 유지한다. [스타일 교체](0114-style-reload.md)로 복구하면 안내를 지운다. 실행 실패 시에는 해당 세대의 트리 조회를 거절하고 수정한 빌드로 전체 재시작한다. 다시 시작하기 전 이전 안내 파일을 지운다. 운영체제 접근성 트리에는 네이티브 안내가 포함되며 앱 문서의 inspect 결과에는 포함되지 않는다.
