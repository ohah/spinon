# J02 거절과 콘솔 회수 실행 근거

2026-12-27 · [계획](../../../../plan/j02-runtime-diagnostics.md) · [계약](../../0088-runtime-diagnostics.md) · [공통 입력](../../../../spikes/js-compat/diagnostics.js) · [모바일 검사](../../../../spikes/js-compat/diagnostics-checks.inc)

기준 커밋 5aa77ab31의 세션에 같은 진단 검사를 추가했다. [iOS](ios-before.txt)와 [Android](android-before.txt) 모두 첫 eval에서 status=0을 반환했으나 진단이 없었다. 실패한 표준 오류의 검사 이름과 최초 세션 응답을 보존했다.

[Chrome 159](chrome.txt), [iPhone 17 Pro iOS 26.2 시뮬레이터](ios.txt), [Android API 37 ARM64 에뮬레이터](android.txt)에서 각각 세 번 실행했다. Chrome은 같은 작업과 마이크로태스크에서 처리한 거절을 제외하고 두 건을 통지했다. 양쪽 모바일에서는 동일 입력의 콘솔 종류 다섯 개와 각 인수 수 2, 거절 수 2를 확인했다. 브라우저에서는 거절 사유의 순서를 관찰했다. 모바일은 사유를 수집하지 않아 건수만 비교했다.

- Proxy의 속성을 읽거나 toString을 실행하면 실패하는 입력, Symbol과 BigInt, 메서드를 분리한 호출을 확인했다. 기본 콘솔 진단에 인수와 거절 이유의 표본 문자열이 없었다.
- 모두 처리한 65건은 rejected=0, untracked=1이었다. 처리하지 않은 67건은 rejected=64, untracked=3이었다. 로그 18건 중 16건을 순서대로 읽었고 누락 수는 2였다.
- 다음 작업에 붙인 처리기, 예외 원문 유지, 타이머와 dispatch의 진단, 한 번 회수와 세션 격리를 확인했다. 기존 타이머·React·문서 검사도 같은 실행 파일에서 통과했다.

[재현 명령](../../../../spikes/js-compat/README.md)에 따라 run-session.mjs의 web, ios, android를 각각 세 번 실행한다. 브라우저는 agent-browser, 모바일은 Rust 세션을 연결한 V8 실행 프로그램을 사용한다. 앱의 실제 중단·재개, 실기기·운영체제 로그 출력과 공개 DOM 오류 이벤트는 검증 범위 밖이다.
