# D06 · 종료 응답 뒤의 전용 Chrome 세션과 관찰 문자열

2026-12-31 KST · 0.1.0-draft · [사전 비교](../../../../plan/d06-record-retry.md) · [공통 수집기](../../../../packages/cli/scripts/record-host.mjs) · [기준 수집](../../../../packages/cli/scripts/input-reference.mjs)

## 종료 동작

[링크 기준 수집](../r01-link-address-2026-12-31/README.md)에서 한 번은 닫기 응답 뒤 3초 동안 전용 세션이 사라지지 않아 따로 종료했다. 이전에 열려 있던 세션은 유지한다. 이후에는 공통 수집기가 닫기 요청마다 최대 3초를 기준으로 세션 목록을 확인한다. 명령의 응답 대기 시간은 별도다. 해당 실행에서 연 이름이 계속 보일 때만 한 번 더 닫는다. 목록을 읽지 못했거나 닫기 명령이 실패한 경우 검사 실패를 보고한다. 다시 닫아도 남는 경우에는 실패한다.

- [명령 기록기](../../../../packages/cli/test/record-close.test.mjs)에서 [변경 전](before.log)에는 첫 응답 뒤 남는 세션에 두 번째 요청이 없었다. [변경 후](after.log)에는 첫 응답만 누락한 retry가 통과한다. recover는 정리에 성공하고도 명령 오류를 보고한다. gone은 목록에서 사라진 뒤 다시 닫지 않는다. close와 stuck은 두 번 요청해도 사라지지 않는 모형이므로 검사 대상이 실패하고 부모 검사가 그 사실을 확인한다. 실제 Chrome을 남긴 사례가 아니다.
- macOS 26.5.1 arm64, Node 24.20.0, agent-browser 0.31.1, Headless Chrome 159에서 [전용 세션 12건](chrome.log)을 실행했다. retry는 첫 close만 실행하지 않고 성공을 반환한 경우다. 실제 Chrome이 실행 중임을 목록으로 확인한 수집기가 같은 이름을 다시 닫았다. 12건 모두 부모가 확인한 남은 세션 수가 0이며 추가 정리가 없었다. 이는 통제된 재현이며 자연 발생 빈도는 측정하지 않았다.

## 문자열과 기준 파일

[추가 검사](../../../../packages/cli/test/input-close.test.mjs)는 짝 없는 상위·하위 서로게이트, 역슬래시가 포함된 문자열과 한글·보조 평면 문자를 구분한다. 명령 대역에 화면 초기값이 빠져 처음에는 관찰 함수 이전에 실패했다. 초기값을 넣고 변경 전 코드가 짝 없는 서로게이트를 그대로 전달해 대역이 종료 코드 15를 반환하는지 확인했다.

브라우저 안에서 관찰값을 JSON 문자열로 바꿔 전달한다. 첫 구현에서는 이전에 정렬되던 객체 키가 생성 순서로 전송되어 필수 입력과 유효성 결과 두 파일의 [원문 대조가 실패](order.log)했다. 배열 순서를 보존하면서 객체 키를 정렬한 뒤 [필수 입력](../c20-required-2026-12-31/chrome.json), [유효성](../c20-validity-2026-12-31/chrome.json), [요소 타입](../r01-element-types-2026-12-31/chrome.json), [속성](../r01-html-attributes-2026-12-31/chrome.json), [주소](../r01-link-address-2026-12-31/chrome.json)에서 모두 기존 파일과 바이트 단위로 일치했다.

```sh
node --test packages/cli/test/record-close.test.mjs packages/cli/test/input-close.test.mjs
node packages/cli/test/record-close.test.mjs --chrome
node packages/cli/test/input-close.test.mjs --chrome
```

기존 [세션 종료 검증](../d06-record-close-2026-12-31/README.md)의 신호와 닫기 중복 검사도 유지한다. 강제 종료, 브라우저가 계속 응답하지 않는 상황과 모바일 실기기는 보장하지 않는다.
