# R01·J10·J05 · 링크와 이미지 주소 대조

2026-12-31 · 0.1.0-draft · [사전 비교](../../../../plan/r01-link-address.md) · [주소 처리](../../0093-url.md#html-요소의-주소) · [예제](../../../api/html-observations.md#링크와-이미지-주소)

## 관찰과 수정

- macOS 26.5.1 arm64, agent-browser 0.31.1, Headless Chrome 159의 표준 모드에서 분리한 빈 문서를 사용했다. [관찰 함수](../../../../examples/bootstrap/link-address.fixture.mjs)의 잘못된 유니코드 입력을 행 이름에도 그대로 넣은 첫 수집에서 응답이 지연됐고 종료 확인 시간도 초과했다. 전용 세션을 닫고 종료를 다시 확인했다. 원래 입력을 유지하고 행 이름은 JSON으로 이스케이프했다. 최종 [Chrome 결과](chrome.json)를 두 번 더 수집해 바이트 일치와 매번 전용 세션 종료를 확인했다.
- addresses는 원문, 문자열, 주소의 각 부분과 이미지 주소 34건, changes는 초기값·조작·오류·결과 132건이다. descriptors는 전용 접근자 12개와 문자열 변환 함수, errors는 쓰기 11종의 예외와 재진입, shadow는 공개 메서드를 가린 결과다. 주소의 일부를 순서대로 변경하는 사례와 매번 원본에서 다시 시작하는 사례를 나눴다.
- [Node 24.20.0 결과](node.log)는 0d519c1a9에서 추가 검사 세 건 실패, 구현 뒤 기존 속성 검사와 합쳐 여섯 건 통과, 전체 JS 집계 순이다. [대역](../../../../examples/bootstrap/link-address.test.ts)은 실제 DOM과 URL 스크립트를 실행하며 문서 저장과 Rust URL 함수만 대체한다.
- [기기용 검사](../../../../packages/cli/scripts/element-types/address.mjs)는 같은 배열, 렌더러 소유 링크와 이미지의 재설정·제거, 직접 대입 거부, 독립적인 복제본과 URLSearchParams 갱신을 확인한다. 첫 iOS 실행에서 문서 루트를 두 개로 만들어 거절됐다. 하나의 div로 묶은 뒤 Android API 37 ARM64 AVD와 iOS 26.2 ARM64 Simulator에서 두 번씩 통과했다. 기존 요소 속성, 타입과 입력 속성도 한 번씩 재실행했다. [실행 기록](sessions.json)에 최종 소스와 바이너리의 해시, 인수와 결과를 남겼다.
- 앱 기준 주소를 고르는 정책, URL 파서의 알려진 차이, 기본 이동과 네트워크 요청, 실기기 화면은 검증 범위 밖이다.

## 재현

저장소 루트에서 아래 명령으로 실행한다.

```sh
out=$(mktemp -d)
node packages/cli/scripts/element-types/capture-address.mjs "$out/chrome.json"
cmp "$out/chrome.json" spec/internal/evidence/r01-link-address-2026-12-31/chrome.json
node --test examples/bootstrap/link-address.test.ts examples/bootstrap/html-attributes.test.ts
bun run test:js
bun build packages/cli/scripts/element-types/address.mjs --target=browser --format=iife --outfile="$out/address.js"
```

Rust 1.100.0의 spinon-ffi 기본 기능, Bun 1.4.2와 [고정 V8](../../../../tools/v8/v8-revision.txt)을 사용해 [요소 타입 검증](../r01-element-types-2026-12-31/README.md#재현)과 같이 두 플랫폼의 세션을 빌드했다. --browser-apis 뒤에 address.js 경로를 넘긴다. 배열이나 렌더러 상태 비교가 예외로 끝나면 세션도 실패해야 한다.
