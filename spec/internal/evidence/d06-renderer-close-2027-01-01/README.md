# D06 · Vue와 Svelte의 웹 비교 후 Chrome 종료

2027-01-01 KST · 0.1.0-draft · [사전 기준](../../../../plan/d06-renderer-close.md) · [공통 비교](../../../../packages/renderer/fixture/verify.mjs) · [중단 검사](../../../../packages/renderer/fixture/close.test.mjs)

## 원인과 변경

기준 370f500d3에서 [명령 대역](before.jsonl)으로 두 프레임워크를 실행했다. 웹 앱 두 개를 한 세션에서 비교해 첫 번째 웹 관찰이 끝나도 기기 실행 중에 Chrome이 열려 있었다. 열기와 조회 중 부모 프로세스에 신호를 보낸 네 경우에는 닫기 요청이 없었다. 닫기 응답 중에 중단한 두 경우는 응답을 기다리지 않았다. 닫기 명령을 실패시킨 두 경우는 성공으로 끝났다.

각 빌드에서 [전용 세션](../../../../packages/cli/scripts/browser-session.mjs)을 열고 문서 트리와 분리된 버튼의 처리기 호출을 읽은 뒤 닫는다. 다음 웹 비교는 새 이름으로 실행한다. 두 비교가 끝나야 기기 폴더를 만들고 각 모드의 트리로 모바일 세션을 검사한다. 열기나 조회 중 받은 신호는 진행 중인 명령의 반환을 기다리고 닫기와 목록 확인을 마친 뒤 전달한다. 강제 종료와 전원 차단은 검증하지 않았다.

## 실행 결과

- Node 24.20.0, agent-browser 0.31.1, Headless Chrome 159를 사용했다. [첫 실행](chrome-first.jsonl)은 여덟 번 모두 종료 후 남은 세션 수가 0이었지만 여섯 번은 닫기 응답 직후 첫 목록에 이름이 남아 검사에 실패했다. 검사기가 다음 열기의 사전 조회와 구분해 종료 확인이 완료될 때까지의 목록을 읽도록 고쳤다.
- [명령 대역 12건](model.jsonl)은 닫기 후 처음 한 번 이름이 남도록 고정했다. 다른 이름에 명령을 보내지 않고 열기·종료 실패는 오류로 끝냈다. [실제 Chrome 8건](chrome.jsonl)은 각각 정상 관찰과 열기 중 SIGTERM, 조회 중 SIGINT, 닫기 중 SIGHUP을 통과했다. 모든 경우에 보조 정리 전 remaining이 0이었다. 두 검사 모두 기기 명령은 대역이다. [CI](../../../../tools/ci/regression.sh)의 종료 관련 여섯 파일에서 80건이 통과했다.
- 별도로 iOS 26.2 iPhone 16 Simulator와 Android API 37 arm64 Pixel 7 AVD에서 V8을 실행했다. 두 프레임워크의 개발용·배포용 빌드에서 각 기기의 문서 비교와 롤백, 처리기 교체와 해제가 통과했다. 두 실행 로그 전체가 각각 기존 [Vue](../x05-svelte-2026-12-28/vue.txt), [Svelte](../x05-svelte-2026-12-28/svelte.txt) 기록과 바이트 단위로 일치했다. [해시와 실행 환경](sessions.json)을 남겼다. 기기의 입력은 세션 dispatch이며 실제 OS 터치나 물리 기기를 다루지 않는다.

## 재현

두 번째 명령은 실제 Chrome에만 연결한다. 마지막 두 명령은 [모바일 V8 빌드](../u06-input-default-value-2027-01-01/README.md#재현)와 준비한 두 가상 기기가 필요하다. BIN은 ios-session과 android-session이 들어 있는 경로다.

```sh
node --test packages/renderer/fixture/close.test.mjs
node packages/renderer/fixture/close.test.mjs --chrome
node packages/vue/fixture/verify.mjs "$BIN" "$SPINON_SIM_DEVICE_SET" "$SIM_ID" "$AVD_SERIAL"
node packages/svelte/fixture/verify.mjs "$BIN" "$SPINON_SIM_DEVICE_SET" "$SIM_ID" "$AVD_SERIAL"
```
