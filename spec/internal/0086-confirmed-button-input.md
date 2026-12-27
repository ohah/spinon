# 내부 인터페이스 0086 · 표시를 확인한 버튼 선택

**0.1.0-draft** · S04.10, S05.2 Rust 경로 · [판정 기준](../../plan/s04-confirmed-button-input.md) · [등록부 테스트와 합계](evidence/s04-confirmed-button-2026-12-27/render.log)

[0079](0079-s04-10-confirmed-frame-registry.md)의 한 등록부는 한 런타임에서만 사용한다. [0085](0085-react-button-host.md)처럼 HostRoot 바로 아래에 HTML button이 있는 경우만 다룬다. [구현](../../crates/spinon-render/src/runtime/presented_frame_registry/button.rs)과 [입력 사례](../../crates/spinon-render/src/runtime/presented_frame_registry/button_tests.rs)는 다음 호출 순서를 검증한다.

```rust
let session = registry.button_session();
let token = registry.submit_button(render, &document, button, [12.0, 6.0])?;
// 플랫폼이 이 토큰에 대응하는 프레임 표시를 확인한 뒤에만 호출한다.
registry.confirm_presented(&token)?;
let click = registry.select_button(generation, [27.0, 21.0])?;
// JS 소유자가 최신 문서에서 연결을 확인하고 현재 처리기를 선택한다.
let target = click.into_connected_target(&session, &current_document, owner)?;
```

1. 제출할 때 render key와 HostDocumentSnapshot의 문서 세대·문서 revision·표시 revision이 같아야 한다. 해당 문서의 실제 핸들, 태그·부모와 유한 원점, 양의 기기·페이지 배율을 확인한다. 잘못된 제출은 frame ID와 대기 용량을 쓰지 않는다. 등록부는 문서 전체를 보존하지 않고 대상 핸들과 소유자, 물리 원점만 렌더 스냅샷과 함께 둔다.
2. 표시 확인과 입력 선택은 같은 직렬 실행 경로에서 호출한다. 제출만 한 프레임, 폐기하거나 역순으로 확인한 프레임은 입력에 쓰지 않는다. 일반 submit으로 만든 프레임이 확인되면 이전 버튼은 승계되지 않는다.
3. 입력은 실패해도 순번을 소비한다. 물리 원점을 빼고 해당 화면에서 사용한 기기 배율과 페이지 배율의 곱으로 나눈다. 좌·상단은 포함하고 우·하단은 제외한다. 기존 hit test가 정확한 버튼 ID를 돌려줄 때만 토큰·전체 RuntimeRenderKey·입력 순번·CSS 위치·소유자·핸들을 한 묶음으로 만든다. 번호는 순환하지 않는다.
4. 새 화면이나 표면 크기가 이미 선택한 대상과 좌표를 바꾸지 않는다. 입력을 소비할 때 등록부의 불투명 세션 식별자, 문서 세대, 소유자와 현재 루트 연결을 확인한다. 선택 시점보다 오래된 스냅샷, 분리·교체된 버튼은 거부한다. 같은 버튼을 다시 연결했다면 허용한다. 다른 버튼이나 조상을 다시 찾지 않는다.

오류는 RuntimeButtonInputError로 분리한다. 제출·표면·프레임 번호 오류는 기존 RuntimeConfirmedFrameError를 보존한다. 문서 세대·revision·소유자·루트 불일치, 미확인 화면, 좌표 오류·영역 밖·대상 없음, 입력 번호 소진은 각각 별도 값이다. Rust 핸들은 JS façade의 정수 ID와 구분한다.

## 2026-12-27 확인 범위

`cargo test --locked -p spinon-render --lib`에서 185개가 통과했다. 신규 10개는 위 좌표가 배율 2 × 1.5에서 (5, 5)로 변환되는 경우, 이동·배율 변경 전후, 경계 좌표와 잘못된 입력, 서로 다른 세션·문서·소유자, 제거·재연결, 오래된 문서·표시 확인 거부, 번호 소진을 포함한다. 플랫폼 콜백을 테스트가 직접 호출했다. 실제 Android·iOS 표시 확인, 입력 인식·비차단 큐, JS 처리기까지의 전체 경로는 [0023의 검증 행렬](0023-s05-event-delivery.md#s052-실행-전-고정-검증-행렬)에 남는다.
