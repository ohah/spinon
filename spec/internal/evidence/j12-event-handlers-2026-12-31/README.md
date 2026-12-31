# 이벤트 처리기 대입과 해제

2026-12-31 · 0.1.0-draft · [비교 계획](../../../../plan/j12-event-handlers.md) · [계약](../../0143-dom-events.md#이벤트-처리기-프로퍼티)

## 관찰한 결과

- [기준 파일](chrome.json)은 macOS arm64의 Headless Chrome 159에서 표준 모드 문서를 열고 [공통 함수](../../../../examples/bootstrap/event-handlers.fixture.mjs)를 실행한 결과다. 전역과 문서에 직접 보낸 클릭까지 넣은 최종 입력을 세 번 실행해 바이트 단위로 일치했다. 매번 전용 브라우저를 닫고 세션이 남지 않았음을 확인했다.
- fields의 첫 칸 0은 HTML 요소, 1은 문서, 2는 전역이다. 각각 103, 118, 100개의 접근자와 초기값·호출·취소·해제를 대조했다. receivers와 values는 수신자와 대입한 값, 나머지 배열은 리스너와의 순서·중첩·반환값·전파를 기록한다. 전역에 직접 보낸 이벤트에서는 늦게 등록한 캡처 리스너가 처리기 뒤에 실행됐다. 전역 onerror는 일반 Event만 대조했다.
- Node 24.20.0에서 4c8cea52c의 제품 코드로 새 검사 5건이 실패했다. 일반 대입은 저장만 되고 이벤트를 받지 못했다. Node의 문맥 프록시가 전역 접근자의 수신자를 바꾸는 문제도 있어 DONT_CONTEXTIFY로 실행했다. [실행 발췌](node.log)에 초기 실패, 이후 [처리기와 클릭](../../../../examples/bootstrap/event-handlers.test.ts) 9건, 전체 JS 80건, 입력과 오류 6건, 기존 라우팅 기록, 회수 기록 검사와 이전 기록 재검사 결과를 담았다.
- [모바일 검사](../../../../packages/cli/scripts/element-types/handlers.mjs)는 Android API 37 ARM64 AVD와 iOS 26.2 ARM64 Simulator에서 두 번씩 실행했다. React 문서의 버튼을 비활성화하고 다시 활성화한 뒤 복제와 분리를 확인했다. 앱 처리기는 등록 상태에서도 스크립트 클릭을 받지 않았다. 필수 입력의 oninvalid는 신뢰된 이벤트를 받았고 취소한 뒤에도 checkValidity는 실패했다. 기존 클릭과 링크 관계도 양쪽에서 한 번씩 재검사했다. [세션 기록](sessions.json)에 인수, 출력과 해시가 있다.
- [수명 검사](../../../../spikes/js-compat/listener-checks.inc)는 각 플랫폼에서 연결된 버튼과 분리된 형제를 거쳐 같은 처리기를 24회 유지하고 마지막 참조가 사라지면 회수했다. 교체된 함수 25개와 명시적으로 지운 함수 하나도 회수됐다. 메모리 압력만으로 대조 객체가 사라지지 않아 검사 전용 강제 회수 함수를 사용했다. [세션 실행 파일 네 개](binaries.json)를 NDK 27.1의 llvm-nm과 바이트 검색으로 확인했다. 강제 회수 기호와 검사 문구는 두 검사 빌드에만 있다. 이전 앱의 바이너리 표는 저장한 결과로 재검사했다.
- 실기기, 화면과 OS 입력, 새 앱 패키지, 일반 사용 중 회수 시점과 성능, 문자열 속성 실행과 창 전용 처리기 전체는 검증하지 않았다.

## 재현

```sh
out=$(mktemp -d)
node packages/cli/scripts/element-types/capture-handlers.mjs "$out/chrome.json"
cmp "$out/chrome.json" spec/internal/evidence/j12-event-handlers-2026-12-31/chrome.json
node --test examples/bootstrap/event-handlers.test.ts examples/bootstrap/script-click.test.ts
bun run test:js
node --test spikes/js-compat/input-events.test.mjs spikes/js-compat/task-errors.test.mjs spikes/js-compat/verify-listeners.test.mjs
node packages/cli/scripts/routed-click/verify.mjs spec/internal/evidence/j12-routed-click-2026-12-29
node spikes/js-compat/check-listeners.mjs spec/internal/evidence/j12-dom-events-2026-12-28
node spikes/js-compat/check-listeners.mjs spec/internal/evidence/s03-collection-allocation-2026-12-29 --allocation
for item in handlers click
do
  bun build "packages/cli/scripts/element-types/$item.mjs" --target=browser --format=iife --define 'process.env.NODE_ENV="production"' --outfile="$out/$item.js"
done
bun build packages/cli/scripts/element-types/relations.mjs --target=browser --format=iife --outfile="$out/relations.js"
```

Bun 1.4.2, Rust 1.100.0과 [세션 빌드 절차](../r01-element-types-2026-12-31/README.md#재현)를 사용했다. 기본 세션은 --browser-apis 뒤에 각 번들 경로를 준다. 새 출력 디렉터리와 같은 Rust 대상 경로 뒤에 --listener-gc를 추가해 빌드한 세션은 별도로 --listeners를 실행한다. 기록에서는 이 파일을 플랫폼 이름에 -gc를 붙여 구분했다.
