# D06 · 로컬 웹 검사에서 여는 Chrome

2027-01-01 KST · 0.1.0-draft · [사전 기준](../../../../plan/d06-local-web-close.md) · [세션 관리](../../../../packages/cli/scripts/browser-session.mjs) · [종료 검사](../../../../packages/cli/test/local-web-close.test.mjs)

## 세션 소유와 종료

기준 67e0c81f0에서 링크 진입·앱 복귀·기록 동기화의 열기와 조회를 중단했다. 부모만 종료되고 전용 세션에 close를 보내지 않은 [명령 기록 여섯 건](before.jsonl)을 확인했다. 변경 전 검사는 명령 대역을 사용했다.

[빈 문서의 종료 규칙](../d06-blank-browser-2026-12-31/README.md)을 로컬 앱과 API 조사에도 적용했다. 임의로 정한 이름의 충돌을 먼저 검사한다. 열기를 요청한 뒤 실패하거나 SIGINT, SIGTERM, SIGHUP을 받으면 실행 중인 명령의 반환을 기다린다. 서버의 연결을 정리하고 해당 이름만 닫는다. 세션 목록에서 사라졌는지 확인하고 남은 이름은 한 번만 다시 닫는다. 원래 종료 신호는 정리가 끝난 뒤 전달한다. 명령 하나의 제한 시간은 30초다. 부모와 자식을 동시에 강제 종료하거나 전원이 끊어진 경우에는 종료를 보장하지 않는다.

## 실행 기록

Node 24.20.0과 agent-browser 0.31.1을 사용했다. [실제 Chrome 12건](chrome.jsonl)의 각 진입점에서 열기 응답 직전 SIGTERM, 첫 조회 응답 직전 SIGINT, 정상 관찰을 대조했다. 12건 모두 별도 청소가 개입하기 전에 남은 전용 세션 수 remaining이 0이었다. 실제 브라우저의 [기존 빈 문서 검사 5건](blank.jsonl)도 모두 종료됐다.

| 대상 | 정상 관찰 |
| --- | --- |
| [링크 진입](../../../../packages/cli/scripts/check-incoming.mjs) | 직접 진입과 새로고침의 경로, 화면 이름과 방문 기록이 같았다. |
| [앱 복귀](../../../../packages/cli/scripts/check-platform.mjs) | 새 탭을 열었다가 돌아온 뒤 입력 73이 유지됐고 활성·정지·활성 순서가 맞았다. |
| [기록 동기화](../../../../packages/cli/scripts/check-integrated.mjs) | 저장 17, 복원 20, 삭제 23, 보류한 요청 취소와 재시도 및 POST 본문을 확인했다. |
| [API 이름 조사](../../../../packages/cli/scripts/browser-api-reference.mjs) | 루프백의 보안 문서에서 조회한 여덟 형식이 [기존 기록](../j16-browser-apis-2026-12-28/observations.json)과 일치했다. 기기 권한은 요청하지 않았다. |

세 앱은 React와 Vite의 웹 빌드를 사용했다. 웹 관찰이 끝나면 시험용 CLI가 다음 모바일 빌드 입구에서 멈춘다. 이때 reachedMobileBoundary가 참이고 부모 종료 코드는 1이다. 중단한 경우에는 모바일 단계에 진입하지 않았다. [명령 대역 13건](mock.jsonl)에는 열기 오류 뒤 정리도 포함한다. [CI에서 실행하는 종료 검사](../../../../tools/ci/regression.sh) 68건이 로컬에서 통과했다.

## 보관 기록의 적용 범위

[X10 자료](../x10-integrated-2026-12-28/README.md)를 수집한 f89916e3e의 패키지 소스와 당시 V8 설정 파일을 분리해서 복원하고 현재 설치된 의존성으로 다시 빌드했다. 원래 검사기로 18개 빌드, 54개 파일과 저장한 화면 72단계를 재검사했다.

현재 소스로는 React·Vite의 Android app.js가 385,832바이트에서 390,407바이트로 바뀌어 원래 검사기가 중단된다. 각 조합을 분리해 [빌드별 해시](builds.json)를 확인했다. recorded는 당시 기록, baseline은 67e0c81f0, candidate는 이번 변경이며 파일 순서는 각 build.json의 files와 같다. 웹 6개 조합은 당시와 같고 모바일 12개 조합은 달랐다. 이번 수정 전후 54개 파일의 SHA-256은 모두 같았다. 원래 비교 기준은 유지했다. 새 모바일 앱을 기기에 설치하거나 실기기를 조작한 결과는 포함하지 않는다.

## 재현

```sh
node --test packages/cli/test/record-close.test.mjs packages/cli/test/input-close.test.mjs packages/cli/test/example-close.test.mjs packages/cli/test/blank-close.test.mjs packages/cli/test/local-web-close.test.mjs
node packages/cli/test/local-web-close.test.mjs --chrome
node packages/cli/test/blank-close.test.mjs --chrome
node packages/cli/scripts/verify-integrated.mjs spec/internal/evidence/x10-integrated-2026-12-28/vite/react react vite android
```

마지막 명령은 당시와 현재의 Android 번들 차이를 재현한다. 같은 방식으로 경로와 인수의 프레임워크, 번들러, 플랫폼을 함께 바꾸면 조합별로 확인할 수 있다.
