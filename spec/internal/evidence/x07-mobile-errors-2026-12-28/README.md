# 모바일 개발 오류 화면의 원본 위치와 복구

2026-12-28 KST · [판정](../../../../plan/x07-mobile-errors.md) · [계약](../../0115-mobile-errors.md) · [폼](../../../../packages/cli/examples/form/App.jsx)

Android API 37.1 ARM64 AVD에서 Vite, iPhone 17 Pro iOS 26.2 Simulator에서 Rspack을 사용했다. 두 임시 프로젝트에서 같은 명령으로 dev를 실행하고 4217을 입력했다. 아래 순서로 저장했다. [검증기](verify.py)는 [Android](ma.jsonl)·[iOS](mi.jsonl)의 CLI 로그와 OS에서 수집한 접근성 항목을 비교한다. `python3 verify.py`로 실행한다.

| 입력과 결과 | Android | iOS |
| --- | --- | --- |
| App.jsx 끝에 빈 줄과 `export const invalid = ;` 추가. 빌드 오류 16행 24열 | [화면](a-build.png) · [트리](a-build.xml) | [화면](i-build.png) · [트리](i-build.json) |
| App.jsx 복구와 App.css 종료 태그 삽입. 입력 유지 | [화면](a-style.png) · [트리](a-style.xml) | [화면](i-style.png) · [트리](i-style.json) |
| CSS 복구와 배경색 변경. 안내 해제와 입력 유지 | [화면](a-clear.png) · [트리](a-clear.xml) | [화면](i-clear.png) · [트리](i-clear.json) |
| App.jsx의 4행에서 예외 발생. 실행 오류 4행 9열 | [화면](a-exception.png) · [트리](a-exception.xml) | [화면](i-exception.png) · [트리](i-exception.json) |
| 예외 제거와 제목 변경. 4세대에서 앱 재시작 | [화면](a-recovered.png) · [트리](a-recovered.xml) | [화면](i-recovered.png) · [트리](i-recovered.json) |

실행 예외에 넣은 PRIVATE_SENTINEL은 세션 로그와 접근성 트리에 없었다. [네이티브 빌드 해시와 .issue 표식 수](notice-builds)에서 개발 앱에는 판독 파일명 표식이 있고 일반 앱에는 없다. 일반 앱의 [Android](android8.png)와 [iOS](ios8.png) 실행도 확인했다. CLI 42개 검사를 통과했다. 실기기, 화면 읽기 프로그램의 실제 발화, 키보드와 겹칠 때의 안내 위치는 미검증이다.
