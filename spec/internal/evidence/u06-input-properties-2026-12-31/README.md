# U06·J10 HTML 공통 속성과 입력 속성 검증

2026-12-31 · 0.1.0-draft · [구현 전 기준](../../../../plan/u06-input-properties.md) · [변환·오류 계약](../../0109-document-controls.md#html-공통-속성과-입력-속성) · [예제](../../../api/html-observations.md#입력-프로퍼티와-속성)

## 대조 결과

- [관찰 함수](../../../../examples/bootstrap/input-properties.fixture.mjs)로 Chrome 159.0.8154.113에서 [원본 데이터](chrome.json)를 수집했다. 두 번의 최종 결과는 바이트 단위로 같았다. 수집마다 Chrome을 종료했고 전용 프로세스와 임시 프로필이 남지 않았다.
- hierarchy에는 생성자와 상속, descriptors에는 프로퍼티 이름, 접근자 이름과 인수 수, 열거·재정의 가능 여부, 잘못된 수신자에서의 예외와 변환 여부, setter 인수 생략 결과와 인스턴스 자체 속성 여부를 넣었다. cases의 각 행은 프로퍼티, 조작, 성공 또는 예외 이름, 읽은 값, getAttribute 원문 순이다. shadow는 공개 메서드를 같은 이름의 함수로 가린 경우이고 tags는 div·input·img·style에 적용한 공통 속성이다.
- 수정 전 a57d6412b에서 [신규 검사](../../../../examples/bootstrap/input-properties.test.ts) 세 건이 실패했다. HTMLElement가 없었고 기존 요소의 readonly와 inputmode를 프로퍼티로 읽지 못했다. 수정 후 Node 24.20.0의 문서 대역에서 29개 프로퍼티와 587개 관찰, 소유권 거절, 다른 이름공간의 같은 이름을 검사했다. 기존 테스트의 div 대역에도 실제 호스트와 같이 이름공간 조회를 추가했다. JS 검사 56건이 통과했다.
- [모바일 실행 코드](../../../../packages/cli/scripts/input-reflection/session.mjs)는 같은 관찰을 비교한 다음 [공통 렌더러](../../../../packages/renderer/src/document.mjs)로 입력 속성을 생성·교체·제거했다. 여덟 가지 직접 쓰기가 모두 거절됐고 같은 객체에서 갱신과 제거를 확인했다. DOM 복제본의 읽기 전용 여부와 키보드 힌트 변경은 원본에 전파되지 않았다.
- Android API 37 AVD와 iOS 26.2 Simulator 모두 V8과 Rust를 연결한 [세션](../../../../spikes/js-compat/session.cc)에서 전부 일치했다. [플랫폼별 기록](sessions.json)의 compare는 이번 비교와 렌더러 검사, range는 [기존 범위 교체 검사](../u06-range-text-2026-12-31/README.md)의 출력이다. 두 세션 모두 결과가 다르면 오류를 던진다. 공통 수집 코드로 다시 얻은 범위 교체 JSON도 종전 기록과 같았다.

## 확인 방법

저장소 루트에서 Node 24.20.0과 Bun 1.4.2를 사용했다.

```sh
out=$(mktemp -d)
node packages/cli/scripts/input-reflection/capture.mjs "$out/chrome.json"
node --test examples/bootstrap/input-properties.test.ts
bun run test:js
bun build packages/cli/scripts/input-reflection/session.mjs --target=browser --format=iife --outfile="$out/check.js"
node packages/cli/scripts/input-range/bundle-text.mjs "$out/range.js"
```

Rust 1.100.0으로 aarch64-linux-android와 aarch64-apple-ios-sim 대상에서 spinon-ffi를 기본 기능으로 빌드했다. 증분 빌드를 끄고 release 프로필에 opt-level 1, codegen-units 32, LTO 끔, panic abort와 디버그 정보 제거를 적용했다. [고정한 V8](../../../../tools/v8/v8-revision.txt)과 [세션 빌드](../../../../spikes/js-compat/build-engine.sh)의 플랫폼별 명령으로 한 번에 한 대상만 연결했다. 각 세션에 --browser-apis와 위 두 파일 중 하나를 인수로 전달해 두 번 실행했다.

## 남은 범위

같은 이름의 외부 이름공간 요소는 Node 문서 대역에서 검사했다. 모바일에서는 HTML 입력을 사용했다. OS 키보드 종류 변경, 실제 편집 화면, 폼 제출과 유효성 검사, IME 조합이나 실기기에서의 동작까지 확인한 결과는 아니다.
