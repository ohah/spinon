# J12·R01 · 스크립트가 요청한 클릭의 전파

2026-12-31 KST · 0.1.0-draft · [사전 비교](../../../../plan/j12-script-click.md) · [이벤트 계약](../../0144-button-click.md#스크립트로-호출한-클릭) · [사용 예](../../../api/html-observations.md#스크립트에서-클릭-호출)

## 결과

- macOS 26.5.1 arm64, agent-browser 0.31.1, Headless Chrome 159 표준 모드에서 [관찰 함수](../../../../examples/bootstrap/script-click.fixture.mjs)를 실행했다. 최종 [기준 파일](chrome.json)을 세 번 수집해 바이트 단위로 비교했고 매번 전용 세션이 남지 않았다.
- elements와 events는 9종의 호출 횟수, 반환값, 전파 상태와 포인터 필드다. groups는 비활성 fieldset에서 첫 legend와 다음 legend, 그 밖의 자식에 대한 12건이다. propagation은 취소, 캡처 차단, 대상의 두 가지 중단, 한 번만 호출하는 리스너를 구분한다. moving은 리스너가 대상을 다른 부모로 옮긴 경우, recursion은 재진입, shadow는 공개 메서드와 생성자를 가린 경우다. descriptor와 invalid는 메서드와 수신자 확인이다.
- [Node 24.20.0](../../../../examples/bootstrap/script-click.test.ts)에서 4ecaf3aec의 새 검사 네 건이 실패했다. [실행 발췌](node.log)는 변경 전후 관련 검사와 전체 JS 집계, 기존 라우팅 기록 재검사 순이다. 이 문서 대역에서는 이벤트 설치 함수가 반환한 비공개 활성화 함수를 직접 호출해 앱 처리기가 승인 경로에서 한 번만 실행되고 재전송으로 다시 호출되지 않음을 확인했다. 예외가 발생한 뒤 두 번째 클릭도 전달됐다.
- [기기용 검사](../../../../packages/cli/scripts/element-types/click.mjs)는 Chrome의 배열을 대조한 뒤 React 문서 루트에 실제 처리기를 등록했다. 버튼·링크 호출, 버튼 비활성화와 재활성화, 마운트 해제 뒤 호출을 거치면서 문서 버블 리스너에 세 건이 전달되고 React onClick은 호출되지 않았다. Android API 37 ARM64 AVD와 iOS 26.2 ARM64 Simulator에서 두 번씩 실행했다. 링크 관계와 주소 검사도 각 플랫폼에서 한 번 실행했다. [실행 기록](sessions.json)에 소스와 실행 파일의 해시, 인수와 출력을 남겼다.
- 이번 기기용 검사는 Rust 문서와 V8의 스크립트 경로다. OS 입력 승인은 새로 실행하지 않았다. [기존 모바일 클릭](../j12-routed-click-2026-12-29/README.md)은 저장한 결과로만 대조했다. 실기기와 OS 기본 동작, Vue·Svelte가 마운트한 화면에서의 스크립트 호출은 검증하지 않았다.

## 재현

```sh
out=$(mktemp -d)
node packages/cli/scripts/element-types/capture-click.mjs "$out/chrome.json"
cmp "$out/chrome.json" spec/internal/evidence/j12-script-click-2026-12-31/chrome.json
node --test examples/bootstrap/script-click.test.ts examples/bootstrap/validity.test.ts examples/bootstrap/link-relations.test.ts
bun run test:js
node packages/cli/scripts/routed-click/verify.mjs spec/internal/evidence/j12-routed-click-2026-12-29
bun build packages/cli/scripts/element-types/click.mjs --target=browser --format=iife --define 'process.env.NODE_ENV="production"' --outfile="$out/click.js"
```

Bun 1.4.2와 Rust 1.100.0, [고정한 V8](../../../../tools/v8/v8-revision.txt)을 사용해 [기존 세션 절차](../r01-element-types-2026-12-31/README.md#재현)로 빌드했다. --browser-apis 뒤에 click.js를 주고 실행한다. 어느 한 행이라도 다르거나 앱 처리기와 DOM 리스너 수가 잘못되면 예외로 실패한다.
