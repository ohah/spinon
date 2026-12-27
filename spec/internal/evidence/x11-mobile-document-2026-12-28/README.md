# 문서 개발 앱의 첫 화면과 재시작

2026-12-28 한국 시각 04시 17분~18분. [판정 기준](../../../../plan/x11-mobile-document.md) · [사용법](../../../api/cli.md#문서-앱의-모바일-개발) · [웹 비교](../x07-document-dev-2026-12-28/README.md)

[편집 예제](../../../../packages/cli/examples/form/App.jsx)를 별도 폴더에 복사하고 맨 앞에 console.info 호출 한 줄을 넣었다. Node 24.20.0과 Rust 1.100.0에서 같은 폴더를 두 개발 명령으로 열었다. 이벤트의 시각은 UTC다. 각 기기에서 앱 ID 하나를 유지했다.

| 순서 | Android API 37.1 arm64 AVD · Vite | iOS 26.2 iPhone 17 Pro Simulator · Rspack |
| --- | --- | --- |
| 첫 실행 | [Studio](a-dev-first.png) | [Studio](i-dev-first.png) |
| 제목을 작업 노트, body 배경을 #fbe9c4로 교체 | [2세대](a-dev-changed.png) | [2세대](i-dev-changed.png) |
| 맨 아래에 `export const syntax = ;` 추가 | [2세대 유지](a-dev-kept.png) | [2세대 유지](i-dev-kept.png) |
| 16행을 예외 발생으로 바꿔 재시작 후 해당 행 삭제, 제목을 다시 시작으로 교체 | [4세대](a-dev-recovered.png) | [4세대](i-dev-recovered.png) |
| Clear 후 숫자 입력 | [편집기와 본문 1234](a-dev-digit.png) | [편집기와 본문 1234](i-dev-digit.png) |

[Android 이벤트](adev.jsonl)와 [iOS 이벤트](idev.jsonl)에서 세대 1·2·4는 submitted, 구문 오류는 16행 23열, 세대 3의 실행 예외는 16행 7열이다. 콘솔과 예외 본문은 없다. [Android inspect](adev-inspect.json)와 [iOS inspect](idev-inspect.json)는 STALE을 반환한다. 종료 후 양쪽 패키지 목록에서 임시 앱 제거를 확인했다.

[CLI 전체 검사](cli.log)는 packages/cli에서 `node --test`로 실행했다. [전송 경계 검사](../../../../packages/cli/test/mobile-document.test.mjs)는 macOS에서 실제 C++ 헤더를 컴파일하고 한글·이모지, 잘림, 길이 초과, 추가 데이터와 NUL 거절을 확인했다. 같은 예제의 일반 build에서 APK의 libcounter.so와 iOS Spinon 실행 파일을 검사해 document.bin과 spinon-cli-preview 표식이 없음을 확인했다. 실기기와 상태 유지 갱신은 검증 범위 밖이다.
