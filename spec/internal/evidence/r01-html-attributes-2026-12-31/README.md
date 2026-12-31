# R01·J10 · 요소별 HTML 프로퍼티와 속성 원문

2026-12-31 · 0.1.0-draft · [구현 전 기준](../../../../plan/r01-html-attributes.md) · [변환 규칙](../../0109-document-controls.md#요소별-속성-변환) · [사용 예](../../../api/html-observations.md#요소별-속성-읽기와-쓰기)

## 재현 결과

- macOS 26.5.1 arm64에서 agent-browser 0.31.1과 Headless Chrome 159로 [기준](chrome.json)을 두 번 수집했다. 두 파일이 같았고 매번 종료 직후 전용 세션이 없어졌음을 확인했다. [관찰 함수](../../../../examples/bootstrap/html-attributes.fixture.mjs)는 버튼·링크·이미지·목록·항목·문단·div에서 프로퍼티 41개의 변환 788건을 기록한다. cases의 한 행은 이름, 조작, 성공 또는 오류 이름, 읽은 값, 속성 원문 순이다. descriptors는 접근자와 수신자 검사, copies는 복제 후 원본 보존, shadow는 공개 메서드를 가린 경우다. buttons는 다른 속성과 부모에 따른 종류를 기록했다.
- f8429f751에서는 [세 신규 검사](../../../../examples/bootstrap/html-attributes.test.ts)가 실패했다. 처음에는 존재하지 않는 접근자를 호출해도 TypeError가 나와 잘못된 수신자를 검출한 것처럼 보였다. 접근자 존재를 먼저 확인하도록 고친 검사로 변경 전후를 대조했다. [Node 24.20.0 결과](node.log)는 새 검사와 기존 입력 검사를 함께 실행한 전후 결과와 최종 전체 JS 검사 집계다. 외부 이름공간의 프로토타입 교체는 Node 문서 대역에서 검사했다.
- [기기용 비교](../../../../packages/cli/scripts/element-types/attributes.mjs)는 Chrome의 다섯 배열을 대조한 뒤 공통 렌더러로 버튼을 생성하고 속성을 변경·제거했다. 직접 쓰기 네 건이 거부되고 사본과 원본이 독립된 것을 확인했다. Android API 37 ARM64 AVD와 iOS 26.2 ARM64 Simulator에서 각각 두 번 실행했다. [타입 비교](../r01-element-types-2026-12-31/README.md)와 [입력 속성의 변환 587건](../u06-input-properties-2026-12-31/README.md)도 각 플랫폼에서 한 번씩 실행했다. [세션 기록](sessions.json)은 소스와 실행 파일의 해시, 인수와 출력을 포함한다.

## 실행 방법

저장소 루트에서 Node 24.20.0과 Bun 1.4.2를 사용했다.

```sh
out=$(mktemp -d)
node packages/cli/scripts/element-types/capture-attributes.mjs "$out/chrome.json"
cmp "$out/chrome.json" spec/internal/evidence/r01-html-attributes-2026-12-31/chrome.json
node --test examples/bootstrap/html-attributes.test.ts examples/bootstrap/input-properties.test.ts
bun run test:js
bun build packages/cli/scripts/element-types/attributes.mjs --target=browser --format=iife --outfile="$out/attributes.js"
```

Rust 1.100.0의 spinon-ffi 기본 기능과 [고정 V8](../../../../tools/v8/v8-revision.txt)으로 [타입 비교의 실행 절차](../r01-element-types-2026-12-31/README.md#재현)를 따랐다. [세션](../../../../spikes/js-compat/session.cc)에 --browser-apis와 attributes.js 경로를 넘겼다. 비교 실패 시 예외가 발생하면 세션도 실패한다. 실기기와 화면 표시, 폼 제출, 탐색, 이미지 요청은 실행하지 않았다.
