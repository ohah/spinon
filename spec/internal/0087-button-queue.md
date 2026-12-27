# 내부 인터페이스 0087 · 확인된 버튼의 비동기 접수

**0.1.0-draft** · S05.2 · [판정 기준](../../plan/s05-button-queue.md) · [구현](../../crates/spinon-runtime/src/session/button.rs) · [실행 근거](evidence/s05-button-queue-2026-12-27/README.md)

[0086의 등록부](0086-confirmed-button-input.md)를 만들 때부터 Rust 런타임 세션과 결합한다. [0085의 단일 버튼](0085-react-button-host.md)을 대상으로 한다. 앱에 공개하는 JavaScript API나 C ABI는 추가하지 않는다.

```rust
let mut registry = session.create_button_registry(surface, 2)?;
let token = registry.submit_button(frame, &document, target, [12., 6.])?;
// 플랫폼에서 이 프레임의 표시를 확인한 뒤 호출한다.
registry.confirm_presented(&token)?;
let click = registry.select_button(surface, [27., 21.])?;
let completion = session.try_dispatch_button(click)?;
// UI 스레드 밖에서 completion의 RuntimeButtonReply를 회수한다.
```

- 초기화 시 하나의 등록부만 생성한다. 생성 인수의 오류는 Frame으로 감싼다. 이미 결합했다면 AlreadyBound다. 표면을 교체할 때는 같은 등록부의 세대를 바꾼다. 불투명한 세션 식별자가 다르면 StaleRuntimeGeneration, 이미 접수한 순번 이하이면 InputOutOfOrder다.
- 접수는 제출·제어·스케줄러의 잠금을 기다리지 않는다. 잠금 경합이 있거나 대기 64개가 차면 QueueFull이다. 일반 명령과 용량을 공유하고 user-blocking 우선순위 안에서 접수 순서를 지킨다. 실패한 입력을 내부에서 재시도하거나 다른 입력과 합치지 않는다. 종료 중에는 SessionClosing이다.
- JS 소유 스레드가 실행 직전에 문서 스냅샷을 읽는다. 선택 당시의 세션, 문서 세대, 표시 revision의 선후 관계, 렌더러 소유자와 루트 연결을 확인한다. 현재 JS 연결 키를 조회해 V8 dispatch에 전달한다. 같은 버튼의 처리기 교체는 허용한다. 다른 버튼을 대신 호출하지 않는다.
- 응답에는 선택한 입력 순번과 프레임 번호, 처리 결과를 담는다. 성공은 V8 dispatch 호출이 정상 반환한 경우다. 처리기 실행과 상태 갱신은 별도 관찰이 필요하다. 대상 오류는 Target에 담는다. JS 예외는 JavaScript, 실행 취소는 Cancelled, 작업자 실패는 Worker, 종료로 폐기한 대기 입력은 SessionClosing이다. 응답 수신자를 먼저 버려도 작업자는 대기하지 않는다.

## 확인 범위

Rust 테스트는 실제 문서와 모의 V8을 사용한다. 별도 실행 프로그램은 Android와 iOS의 내장 V8에서 React와 같은 Rust 큐를 실행한다. 여기서 입력 위치와 표시 확인은 시험 코드가 공급한다. 앱의 터치 인식, GPU가 제출한 화면과 플랫폼 표시 신호의 연결, 처리기 해제의 원인별 보고, 실기기, 입력 지연 측정은 남아 있다. S04.10과 S05.2는 미완료다.
