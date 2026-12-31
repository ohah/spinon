# D06 · 외부 링크 비교에서 Chrome 종료와 포트 정리

2027-01-01 KST · 0.1.0-draft · [사전 기준](../../../../plan/d06-external-close.md) · [기존 세 환경의 외부 링크 관찰](../u13-external-2026-12-28/README.md)

[변경 전 명령 기록](before.txt)에서는 웹을 시작하기 전에 Android 포트를 먼저 예약했다. 열기 응답을 기다리던 검사기에 SIGTERM을 보내자 세션 닫기와 포트 해제 요청이 없었다. 정상 진행에서는 닫기 요청 후 세션이 사라졌는지 확인하지 않았다.

[외부 링크 비교](../../../../packages/cli/scripts/check-external.mjs)는 루프백 웹 앱에 [전용 브라우저](../../../../packages/cli/scripts/browser-session.mjs)를 사용한다. 닫기와 목록 검사가 끝나야 Android에 포트를 등록한다. 기존 포트와 충돌해 등록이 실패하면 해제하지 않는다. 등록한 뒤 빌드 오류가 나면 같은 포트만 해제한다.

## 관찰

- [실제 Chrome의 외부 링크 기록](chrome.jsonl)에서 Vite와 Rspack의 웹 앱은 내부 이동을 취소해 앱의 상태를 바꿨다. 등록한 링크로 이동하면 주소 끝의 #one은 브라우저에 남았고 로컬 서버에는 /open/web?item=42에 대한 GET 한 건만 왔다. 열기 중 SIGTERM과 주소 조회 중 SIGINT에서는 진행 중인 명령 다음에 해당 세션을 닫고 모바일 단계에 진입하지 않았다.
- [검사 명령과 결과](local.txt)에서 명령 기록기를 사용한 20건 중 외부 링크는 7건이고 실제 Chrome을 사용한 16건 중 4건이 외부 링크다. 기록기에서 조회와 종료를 함께 실패시키는 시험은 두 오류를 주입하는 지점이 명령 완료 기록보다 빨라 처음에 실패했다. 기록기에서 완료 기록을 남긴 다음 오류를 전달하도록 조정했고 두 오류의 보존과 종료 후 목록 확인을 검사했다. 브라우저 종료 관련 6개 파일의 로컬 회귀 검사 94건도 통과했다.
- [회귀 검사](../../../../packages/cli/test/local-web-close.test.mjs)는 웹 이외의 빌드에 진입하면 의도적으로 종료 코드 70을 돌려준다. 따라서 정상 웹 수집 기록의 code는 상위 검사 명령에서 이 오류를 받아 종료한 1이다. 포트가 이미 사용 중인 경우에는 등록만 요청했고 대역이 73을 반환했다. adb는 두 모드 모두 명령 기록기다. 이번 확인에 Android와 iOS의 새 빌드, 외부 앱 전환, 실제 포트 연결 및 강제 종료 복구는 포함하지 않는다.

## 임시 탭을 닫아 앱으로 돌아오기

첫 실제 실행에서 화면 상태 검사는 기존 탭을 고르는 tab t1 응답을 30초 안에 받지 못했다. 명령이 SIGTERM으로 끝난 뒤 전용 세션은 닫혔다. 같은 실행의 동기화 검사는 지연 뒤 통과했다. [이전 경로 재검사](before.txt)에서는 둘 다 모바일 빌드 경계까지 도달했으나 새 탭을 직접 닫아야 한다는 검사에 실패했다. 매번 발생하는 시간 초과로 볼 수 없다.

[별도 문서 비교](../../../../packages/cli/scripts/compare-tab-return.mjs)는 루프백 서버에서 임시 탭을 열고 400ms 뒤 돌아온다. macOS 26.5.1의 같은 Chrome에서 [두 차례의 12회 기록](tabs.jsonl) 모두 visible → hidden → visible 순서였다. new, back, check는 각각 열기, 복귀, 상태 조회 명령의 경과 시간(ms)이다. 처음 여섯 번 중 원래 탭을 선택하는 명령은 599~14,235ms, 임시 탭을 닫는 명령은 70~88ms였다. 이어서 같은 순서로 여섯 번을 반복했을 때는 선택 73~106ms, 닫기 62~100ms로 범위가 겹쳤다. 다른 작업이 실행 중이었으며 시간 초과의 원인이나 일반적인 성능 차이를 확정하지 않는다.

[앱 복귀](../../../../packages/cli/scripts/check-platform.mjs)와 [기록 동기화](../../../../packages/cli/scripts/check-integrated.mjs)는 임시 탭을 열었다가 직접 닫는다. 앱을 다시 열거나 명령 시간을 늘리지 않았다. 수정한 뒤에는 활성·정지·활성의 순서와 입력 73, 저장 17·복원 20·삭제 23 및 요청 취소, 캡처 2개와 4개를 확인했다. 브라우저 종료와 모바일 빌드 경계 전의 검사도 유지했다.

Node 24.20.0과 고정 의존성을 사용했다. 두 번째와 세 번째 명령에서 agent-browser 0.31.1로 Chrome 159를 열었다.

```sh
node --test packages/cli/test/local-web-close.test.mjs
node packages/cli/test/local-web-close.test.mjs --chrome
node packages/cli/scripts/compare-tab-return.mjs
```
