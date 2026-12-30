# U06 · 입력 방향과 편집기 응답

2026-12-30 · 0.1.0-draft · [선택 관측](../spec/internal/0109-document-controls.md#선택-위치의-관측) · [선택 알림](u06-selection-events.md)

## 구현 전 비교

5f3baa69f에서 명시한 forward는 편집기가 오름차순으로 돌려준 위치 쌍을 읽을 때 none으로 바뀔 수 있다. iOS에서는 backward도 같은 문제가 생긴다. [HTML의 선택 방향](https://html.spec.whatwg.org/multipage/form-control-infrastructure.html#dom-textarea/input-selectiondirection)과 macOS ARM64의 Chrome 159를 비교 기준으로 삼는다. 브라우저에서 abcd의 1~3과 2~2에 none, forward, backward를 각각 주고 포커스 유무에 따라 즉시, 다음 작업, 같은 요청 반복과 포커스 해제·재획득을 확인했다.

- 비어 있지 않은 범위는 Chrome에서 포커스와 관계없이 각 방향을 유지했다. 같은 요청을 반복해도 선택 알림이 늘지 않았다. 커서만 지정하면 backward가 포커스를 얻었을 때 forward로 보였다. 포커스가 없는 입력의 방향과 구분한다.
- 앱이 요청한 양끝과 같은 값을 편집기가 다시 알렸을 때 그 응답이 표현할 수 없는 방향까지 취소하지 않는다. Android의 역방향 위치는 실제 순서를 우선하고 iOS는 문서 순서의 양끝으로 전달한다. 다른 범위로 이동하거나 값이 바뀌었을 때 이전 요청을 새 선택에 적용하지 않는다. 같은 범위에서 방향만 바꿔도 실제 변화를 전달해야 한다.
- Rust에서 같은 범위, 방향 반전, 이동, 오래된 장면, 잘못된 값과 위치, 다른 입력, 재요청과 입력 중 선택을 확인한다. 포커스 보정은 새 편집기 응답과 요청 방향을 구분한다. 포커스 정보가 없는 기존 호출자도 유지한다.
- Chrome, Android 17 ARM64 AVD, iOS 26.2 ARM64 Simulator의 문서 앱에서 범위를 지정한 직후와 편집기가 반영할 시간을 둔 뒤 방향을 읽는다. select와 selectionchange를 따로 센다. 같은 범위의 반복은 비어 있는 알림을, 실제 범위와 방향 변경은 각각 한 번의 알림을 기대한다. 최종 1~3 역방향 선택에 7을 입력하면 a💙bc가 a7bc로 바뀌고 커서는 2다. 기기와 앱의 관찰을 비교한다.
- 원본 앱은 React와 Vite로 비교하고 수정 후에는 React·Vue·Svelte와 Vite·Rspack을 함께 확인한다. 앱별 소스, 실행 파일, 화면과 값이 변조된 자료를 거부한다. 과거 자료와 이번 관찰의 입력 경로를 구분한다.

양끝을 문서 순서로만 주는 편집기에서 사용자가 같은 범위의 방향만 바꾸는 행동, 문서 전체의 포커스 API, 화면 읽기 프로그램과 실기기는 이 증거로 판정하지 않는다.

## 구현과 검증

[이전 두 앱과 18개 비교 앱](../spec/internal/evidence/u06-direction-2026-12-30/README.md)에서 같은 범위를 다시 받은 경우와 위치가 이동한 경우를 분리했다. 이전 앱은 첫 forward가 사라졌고 iOS에서 backward도 사라졌다. JS 요청과 편집기 응답이 같은 선택을 두 번 알렸다. 입력값과 장면이 같은 경우에만 위치의 순서와 포커스를 받아들이고, 편집기가 구별하지 못하는 방향만 보존한다. 포커스가 옮겨간 뒤 이전 입력의 해제 응답이 새 입력에 영향을 주지 않게 했다.

- [문서 테스트](../crates/spinon-runtime/src/host/document/selection_tests.rs)에서 기준점 뒤집기, 새 위치, 두 입력, 포커스 이동·해제와 재진입, 편집 중 보류, 값 변환, 길이 보정, 분리·회수, 오래된 장면과 값, 비활성화 및 기존 호출을 다룬다. [모바일 경계](../crates/spinon-ffi/src/runtime_gpu/ffi/controls/selection.rs)는 알 수 없는 비트와 문서 순서에 어긋난 쌍을 거부한다.
- 과거 J12·U06의 편집기 검증용 앱 네 개는 수정 전 호스트를 사용했다. [검사기](../packages/cli/scripts/editor-input/evidence.mjs)는 해당 빌드 기록 전체가 일치할 때에만 당시 원본과 가공본의 지문을 사용한다. 드라이버와 실행 파일 검사는 계속 수행한다.
- [SC-KEYBOARD-001](../spec/internal/evidence/x16-direction-2026-12-30/README.md)에 새 관찰과 훼손 검사를 추가한다. 변경 전후의 알림 횟수, 포커스별 방향과 값, 실제 실행 파일과 앱 자료를 구분한다. 전체 선택 이벤트 순서와 실기기 판정은 남긴다.
