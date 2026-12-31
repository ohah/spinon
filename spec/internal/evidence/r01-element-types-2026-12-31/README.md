# R01·J10 · 첫 HTML 요소의 생성자와 복제

2026-12-31 · 0.1.0-draft · [계획](../../../../plan/r01-element-types.md) · [객체 규칙](../../0109-document-controls.md#요소별-dom-객체) · [사용 방법](../../../api/html-observations.md#요소별-dom-타입)

## 비교 결과

- macOS 26.5.1 arm64에서 agent-browser 0.31.1과 Headless Chrome 159를 사용했다. [같은 관찰 함수](../../../../examples/bootstrap/element-types.fixture.mjs)로 [기준 기록](chrome.json)을 얻었다. 표준 모드 빈 문서에서 반복한 결과가 같았고 수집기 종료 직후 전용 세션이 남지 않았다.
- 첫 HTML 요소 9종과 style을 각각 일반 생성, HTML 이름공간의 소문자 생성, 얕은 복제, 같은 문서의 가져오기, 깊은 복제에서 처음 읽은 자손으로 나눴다. nodes의 각 행은 로컬 이름, 문자열 태그, 프로토타입과 생성자 일치, HTMLElement 상속, 10개 생성자에 대한 instanceof 순이다. 각 행에서 해당 타입 한 개에만 일치했다. 이름공간을 지정해 대문자로 만든 경우와 전역 생성자를 바꾼 경우도 확인했다.
- [Node 24.20.0의 문서 대역](../../../../examples/bootstrap/element-types.test.ts)에서 변경 전 f711a1c03은 HTMLDivElement가 없어 두 건이 실패했다. [검사 기록](node.log)에 변경 전후 개별 검사와 전체 JS 검사 집계를 차례로 발췌했다. 첫 전체 검사에서는 DIV의 이름공간만 제공하던 대역 6곳이 로컬 이름 조회를 거부해 17건이 실패했다. 대역에 div 조회를 추가한 뒤 61건 모두 통과했다. 외부 이름공간의 기존 노드와 일반 객체 키를 닮은 이름도 대역에서 검사했다.
- [모바일 비교](../../../../packages/cli/scripts/element-types/session.mjs)는 Android API 37 ARM64 AVD와 iOS 26.2 ARM64 Simulator에서 각각 두 번 수행했다. Chrome의 rows와 text를 대조하고 공통 렌더러가 만든 요소 9종의 원본과 복제본, 같은 노드를 다시 읽은 참조를 검사했다. 기존 [입력 속성 587건과 렌더러 검사](../u06-input-properties-2026-12-31/README.md)도 각각 한 번 실행했다. [세션 기록](sessions.json)은 스크립트, 문서 소스와 실행 파일의 해시, 실행 인자 및 출력을 담는다. 비교가 실패하면 JS가 예외를 던져 [세션](../../../../spikes/js-compat/session.cc)이 실패한다.

## 재현

Node 24.20.0과 Bun 1.4.2로 저장소 루트에서 실행한다. Chrome은 매번 생성한 세션만 닫는다.

```sh
out=$(mktemp -d)
node packages/cli/scripts/element-types/capture.mjs "$out/chrome.json"
cmp "$out/chrome.json" spec/internal/evidence/r01-element-types-2026-12-31/chrome.json
node --test examples/bootstrap/element-types.test.ts
bun run test:js
bun build packages/cli/scripts/element-types/session.mjs --target=browser --format=iife --outfile="$out/element.js"
bun build packages/cli/scripts/input-reflection/session.mjs --target=browser --format=iife --outfile="$out/input.js"
```

Rust 1.100.0에서 spinon-ffi를 기본 기능으로 aarch64-apple-ios-sim과 aarch64-linux-android에 각각 빌드했다. release의 opt-level 1, codegen-units 32, panic abort, LTO 끔, 증분과 디버그 정보 끔을 사용했다. [고정 V8](../../../../tools/v8/v8-revision.txt)과 [세션 빌드](../../../../spikes/js-compat/build-engine.sh)에 출력 위치와 Rust 대상 디렉터리를 전달했다. 각 플랫폼에서 --browser-apis 다음에 element.js나 input.js 경로를 주고 실행했다.

두 실행 환경 모두 기기용 V8과 Rust 문서를 연결한 검사다. 화면 출력, 실제 기기, 폼 전송과 링크 이동, HTMLUnknownElement의 세부 분류는 이 기록으로 판단하지 않는다.
