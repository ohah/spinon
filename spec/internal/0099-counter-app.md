# 내부 인터페이스 0099 · React 카운터 시험 앱

**0.1.0-draft** · S05.2 · S04.10 · [사전 기준](../../plan/s05-counter-app.md) · [실행 근거](evidence/s05-counter-app-2026-12-27/README.md)

[한 버튼](0085-react-button-host.md)의 현재 Rust 문서와 [확인 등록부](0086-confirmed-button-input.md), [비동기 접수](0087-button-queue.md)를 한 앱 세션에서 연결한다. [시험 C 선언](../../crates/spinon-ffi/include/spinon_ffi.h)은 `SPINON_ENABLE_S05_COUNTER_APP_FIXTURE_TEST=1`, [Rust 구현](../../crates/spinon-ffi/src/fixtures/s05_counter_app.rs)은 `s05-counter-app-fixture-test`일 때만 들어간다.

## 직렬 작업자

```c
SpinonS05Counter *state = spinon_s05_counter_new(source);
SpinonS05Frame f;
if (state && spinon_s05_counter_surface(state, width, height, &f) == 0) {
    // f로 그린 OS 화면과 숫자·세대·프레임이 일치할 때만 확인을 보낸다.
    if (observed && spinon_s05_counter_confirm(state, f.surface, f.frame) == 0 &&
        spinon_s05_counter_press(state, f.frame) == 0) {
        // 같은 프레임에서 실제 손을 뗀 좌표를 사용한다.
        if (spinon_s05_counter_tap(state, f.frame, px, py, &f) == 0) submit(f);
    }
}
spinon_s05_counter_free(state);
```

- 시험 앱은 단일 포인터를 사용한다. UI는 누르기와 떼기, 표면 변경을 작업자에게 전달한다. JS 결과 대기와 파일 읽기는 UI에서 하지 않는다. 새 누르기는 이전 누르기를 대체하고, 취소한 포인터에는 떼기를 전달하지 않는다. 확인 도착 전에 시작한 입력은 확인 후에도 거부한다.
- `surface`는 물리 너비·높이 각 200~16384를 받는다. 복귀 시 이전 세대의 확인과 처리 중인 누르기를 버린다. 프레임 번호는 세대 교체를 넘어 증가한다. 그림과 hit-test에 같은 버튼 상자를 사용한다. 세대와 프레임은 각각 1~65535, 10진수 표시는 0~999로 제한한다.
- `tap`은 뗀 좌표를 기준으로 등록부의 버튼을 찾는다. 실제로 접수한 입력의 응답 순번과 프레임이 맞고 표시 revision이 증가해야 다음 그림을 내보낸다. 출력은 성공 시에만 유효하다. 화면 확인은 프레임당 한 번이다. `new`의 실패는 null, 정수 결과는 성공 0, 빗나감 1, 오래된 입력·확인 또는 확인 전 입력 2, 인수·상태 오류 −1, 세션 오류 −2, 장면 오류 −3이다. 접수 후 응답 불명이나 새 문서 조회 실패 시 중복 실행을 피하도록 중단한다.
- Android는 GLSurfaceView의 픽셀, iOS는 UIView의 지점에 배율을 곱한 픽셀을 쓴다. 시험 전용 호스트가 OS 화면 검사기의 파일을 읽어 확인을 전달한다. 파일의 작성자는 신뢰하는 시험 실행기로 한정한다. 일반 앱의 표시 콜백·실제 디스플레이 시각이나 입력 시각과의 관계는 정의하지 않는다.
