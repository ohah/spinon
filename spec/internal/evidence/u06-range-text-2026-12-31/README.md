# U06·J10 한 줄 입력 범위 교체 결과

2026-12-31 · 0.1.0-draft · [계약](../../0109-document-controls.md#한-줄-범위-교체) · [비교 기준](../../../../plan/u06-range-text.md) · [사용 예](../../../api/html-observations.md#선택한-글자-바꾸기)

## 관찰

- [같은 함수](../../../../examples/bootstrap/range-text.fixture.mjs)를 실제 Chrome 159.0.8154.113과 모바일 문서에서 실행했다. [브라우저 원본](chrome.json)의 results 각 행은 이름, 반환 상태 또는 오류 이름, 값, 시작, 끝, 방향, 인수 변환 기록 순이다. 범위 교체 51건 외에 메서드 길이와 속성, 잘못된 수신자, 첫 빈 값 대입과 개행 제거 후 같은 값 대입, null로 비우기를 따로 기록했다. 두 번 수집한 최종 JSON은 바이트 단위로 같았다.
- a💙bcd에서 위치 1부터 3까지 교체하면 이모지 전체를 바꾼다. 한쪽 코드 단위만 바꾸거나 고립된 코드 단위를 넣어도 UTF-16 원문이 유지된다. CR, LF, A, LF로 교체한 결과는 aAbcd이고 select의 끝은 5다. 새 끝을 계산할 때는 개행을 포함하고 실제 값에서는 제거한다.
- 수정 전 b25e0a4c2에 새 검사를 붙이면 JS 두 건이 실패했다. setRangeText가 없어 정상 호출이 불가능했고 역순 요청도 TypeError가 났다. [Rust 콜백 검사](../../../../crates/spinon-runtime/src/host/document/input_value_tests.rs) 두 건도 범위와 값을 한 번에 쓰려는 첫 정상 요청에서 -2를 받았다.
- 수정 뒤 [Node 문서 대역](../../../../examples/bootstrap/range-text.test.ts) 세 건은 전체 관찰, 거절 뒤 상태와 제출 횟수, 이벤트 계층에 알리는 시점을 확인했다. Rust 문서에서 값과 선택의 원자성, 번호와 용량 집계, 지원하지 않는 입력, 소유권과 잘못된 위치, 거절 뒤 정상 재시도를 검사했다. 문서 관련 CI 명령에서 94건이 통과했다.
- Android API 37 arm64 AVD와 iOS 26.2 arm64 Simulator는 모두 [실제 세션](../../../../spikes/js-compat/session.cc)의 --browser-apis로 [비교 코드](../../../../packages/cli/scripts/input-range/bundle-text.mjs)를 실행해 browser_apis=matched를 반환했다. 비교 항목 하나라도 다르면 JS에서 오류를 던진다. [세션별 출력과 SHA-256](sessions.json)에 실행 파일과 라이브러리를 구분했다.

## 다시 확인하기

저장소 루트에서 빈 작업 폴더를 사용한다. Node 24.20.0, Rust 1.100.0에서 검사했다. Chrome 버전과 실행 파일이 바뀌면 브라우저 식별 정보와 observation을 구분해 비교한다.

```sh
out=$(mktemp -d)
node packages/cli/scripts/input-range/capture-text.mjs "$out/chrome.json"
node --test examples/bootstrap/range-text.test.ts
sh tools/ci/runtime-document.sh
node packages/cli/scripts/input-range/bundle-text.mjs "$out/range.js"
```

모바일은 [고정한 V8](../../../../tools/v8/v8-revision.txt)과 두 대상의 spinon-ffi 기본 기능을 사용했다. cargo build --locked --offline --release에 대상별 --target과 -p spinon-ffi를 지정했다. release 프로필을 opt-level 1, codegen-units 32, LTO 끔, panic abort, 디버그 정보 제거로 설정하고 증분 빌드는 껐다. [세션 빌드](../../../../spikes/js-compat/build-engine.sh)의 두 플랫폼 명령을 한 번에 하나씩 실행했다. Android는 AVD의 임시 폴더에서 android-session --browser-apis range.js로 실행하고 iOS는 simctl spawn으로 ios-session에 같은 인수와 파일을 전달했다.

## 범위와 한계

- 수집 중 한 번은 Chrome이 종료 응답보다 먼저 연결을 끊었다. 해당 프로세스 그룹이 사라지고 열린 파일이 없음을 확인한 뒤 남은 시험 프로필을 정리했다. 이후 수집기는 종료 요청에서만 이 연결 종료를 처리하고 공통 도구가 프로세스 그룹 종료를 확인한다. 최종 두 실행에서 전용 프로세스와 프로필은 각각 0개였다.
- 분리된 일반 HTML input에 JS로 요청한 결과다. 운영체제 편집기 표시, 포커스 이동, IME 조합, 이벤트의 실제 상대 순서와 실기기 검증은 포함하지 않는다. 브라우저처럼 초기값과 현재값을 완전히 분리하거나 렌더러가 관리하는 값을 DOM에서 바꾸지는 않는다.
