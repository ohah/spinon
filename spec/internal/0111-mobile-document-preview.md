# 0111 · 모바일 문서 개발 실행

**계약 버전** `0.1.0-draft` · X07·X11

[명령과 예제](../api/cli.md#문서-앱의-모바일-개발) · [검증 기록](evidence/x11-mobile-document-2026-12-28/README.md)

- [개발 도구](../../packages/cli/src/native.mjs)는 문서 앱의 development 번들과 셸을 개발 전용 호스트에 넣고 세션별 ID로 설치한다. 첫 시작에는 내장 파일을 사용한다. [스타일 교체](0114-style-reload.md)와 [React 모듈 교체](0116-react-refresh.md)를 적용할 수 없는 경우에는 Android 앱의 files 또는 iOS Simulator 앱의 Documents에 document.bin을 쓴다. Android는 run-as 권한에서 SHA-256을 다시 확인한다. 임시 파일 이름을 바꾼 뒤 기존 프로세스를 종료하고 추적 파일을 비운 다음 새 프로세스를 시작한다.
- [파일 판독기](../../packages/cli/native/document_preview.h)는 SPINON_CLI_PREVIEW 빌드에서만 사용한다. SPN1 네 바이트, 셸과 JS 각각의 바이트 길이 두 개(부호 없는 32비트 큰 끝 순서), UTF-8 셸(1~1,048,576바이트)과 JS(1~8,388,608바이트) 순서다. 파일이 없을 때만 내장본을 선택한다. 잘림·추가 데이터·NUL·길이 오류는 실행 실패다. OTA 입력으로 사용하지 않는다.
- 앱은 렌더 큐에서 GPU 제출을 한 번 보고한다. CLI는 현재 프로세스 ID의 기록만 인정한다. 제출이 확인되지 않으면 30초 후 RUNTIME으로 중단한다. 실행 예외가 먼저 보고되면 runtime-error로 기록하고 새 빌드를 기다린다. Swift·Java·C++ 등 네이티브 코드 변경은 개발 명령을 다시 시작해야 한다.
- 콘솔 호출 수와 예외 위치를 원본 소스맵에 연결한다. submitted는 OS 합성 완료나 접근성 트리 조회 성공을 보장하지 않는다. 카운터 전용 프레임 검사를 문서 앱에 적용하지 않는다. 실제 화면은 별도로 캡처한다.
