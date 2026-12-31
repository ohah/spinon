# R01·J10·J11 · 링크 관계 목록과 본문

2026-12-31 KST · 0.1.0-draft · [비교 계획](../../../../plan/r01-link-relations.md) · [계약](../../0109-document-controls.md#링크의-관계와-본문) · [예제](../../../api/html-observations.md#링크-관계와-본문)

## 대조 결과

- macOS 26.5.1 arm64, agent-browser 0.31.1, Headless Chrome 159 표준 모드에서 [관찰 함수](../../../../examples/bootstrap/link-relations.fixture.mjs)로 [기준](chrome.json)을 수집했다. 같은 최종 입력을 두 번 더 실행해 세 파일이 같고 매번 전용 세션이 사라진 것을 확인했다.
- mutations는 두 속성의 원문, 토큰 목록, 순회와 변경 25건이다. supported는 36가지 이름과 대문자 표기를 대조한 72행, failures는 잘못된 인수와 재진입 12건이다. descriptors, clone, shadow, forward는 접근자, 사본, 공개 메서드와 value를 덮어쓴 경우다. text는 중첩된 자손, 복제, 제거, 변환 중 변경 등 18행이다.
- [Node 24.20.0 결과](node.log)는 41190d008에서의 실패와 수정 후 링크 관련 검사 및 집계를 발췌했다. 새 7건과 기존 85건을 실행했다. 처음에는 [문서 대역](../../../../examples/bootstrap/attribute-context.ts)에 URL 변환기를 연결하지 않아 href가 빠졌다. [주소 검사 환경](../../../../examples/bootstrap/address-context.ts)을 공유하고 요소 이름과 이름공간의 인수 순서를 바로잡았다. [관계 검사](../../../../examples/bootstrap/link-relations.test.ts)와 [React](../../../../packages/react/test/document.test.mjs), [Vue](../../../../packages/vue/test/document.test.mjs), [Svelte](../../../../packages/svelte/test/document.test.mjs)의 발행 명령 검사가 통과했다.
- [모바일 세션](../../../../packages/cli/scripts/element-types/relations.mjs)에서 위 배열 전체와 렌더러 소유 링크의 본문·관계 변경, 직접 쓰기 거부, 사본 독립성과 참조 유지를 검사했다. 두 가상 기기에서 각각 두 번씩 실행했다. [주소](../r01-link-address-2026-12-31/README.md)와 [기존 속성](../r01-html-attributes-2026-12-31/README.md)도 각각 한 번 실행했다. [세션 기록](sessions.json)은 소스와 실행 파일의 해시, 실행 인수와 결과다.
- 기기용 V8과 Rust 문서에서는 공통 렌더러를 사용했다. 프레임워크별 앱의 네이티브 화면과 외부 창, 탐색, OS 입력과 실기기는 검증하지 않았다.

## 재현

```sh
out=$(mktemp -d)
node packages/cli/scripts/element-types/capture-relations.mjs "$out/chrome.json"
cmp "$out/chrome.json" spec/internal/evidence/r01-link-relations-2026-12-31/chrome.json
node --test examples/bootstrap/link-relations.test.ts packages/react/test/document.test.mjs packages/vue/test/document.test.mjs packages/svelte/test/document.test.mjs
bun run test:js
bun build packages/cli/scripts/element-types/relations.mjs --target=browser --format=iife --outfile="$out/relations.js"
```

Bun 1.4.2와 Rust 1.100.0, [고정한 V8](../../../../tools/v8/v8-revision.txt)으로 [기존 타입 검사](../r01-element-types-2026-12-31/README.md#재현)와 같은 설정을 사용했다. 기기용 세션에 --browser-apis와 relations.js의 경로를 넘긴다. 어느 한 행이라도 다르면 예외가 발생해 세션이 실패한다.
