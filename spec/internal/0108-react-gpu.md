# 0108 · React 문서의 모바일 GPU 표시와 탭

**계약 버전** `0.1.0-draft` · S05·S06·S07 · 개발 빌드 전용

[CLI 예제](../api/cli.md#react-문서-빌드)에서 한 화면을 빌드한다. Chrome은 React DOM을 쓰고 모바일은 V8의 [문서 렌더러](0102-react-document.md), Stylo, Taffy, wgpu를 쓴다. 기존 단일 버튼 앱은 별도 빌드를 유지한다.

## 문서 수명

- [C 헤더](../../crates/spinon-ffi/include/spinon_ffi.h)의 `SPINON_ENABLE_C04_RUNTIME_GPU=1`과 Cargo `c04-runtime-gpu`를 함께 사용한다. `spinon_runtime_gpu_host_new_app(source, length, output, capacity)`은 1 MiB 이하의 UTF-8 HTML을 복사해 렌더러 소유로 만든다. 인라인 스크립트는 실행하지 않는다. 생성 실패는 null이다. 기존 `new_with_root_html`의 소유권은 그대로다.
- 세션에서 [createAppRoot()](../../packages/react/src/document.mjs)는 HTML의 body 바로 아래 첫 main이 비어 있고 id가 app인지 확인한다. 루트 키를 읽은 다음 한 번만 렌더러를 얻는다. `createAppRoot().render(<App />)`에서 App은 루트 한 개를 반환한다. unmount는 렌더러가 붙인 자식만 제거한다. DOM과 렌더러는 상대 노드를 변경할 수 없다. 변경 묶음은 256개 명령까지다.
- [모바일 호스트](../../packages/cli/native/app.h)는 직렬 렌더 큐에서 초기화한 뒤 `set_environment`에 **표면의 물리 픽셀**과 배율, 어두운 모드 여부를 전달한다. 문서 경로가 viewport와 CSS 좌표를 계산한다. `eval`은 첫 마운트에 한 번만 수행한다. 이후 화면 크기가 바뀌면 환경과 표면을 갱신한다.
- Android는 SurfaceView의 ANativeWindow 참조를 renderer 파괴 뒤 해제한다. iOS는 메인 큐에서 UIView의 Metal 표면 준비·구성·크기 변경을 처리하고 장치 생성과 그리기는 직렬 큐에서 한다. UIKit의 안전 영역 안에서 입력을 받는다. 같은 호스트를 해제하는 동안 다른 호출을 하지 않는다. 완료 뒤 `spinon_runtime_gpu_host_free`로 소유권을 반환한다.

## 입력과 실패

1. 성공한 `draw`가 제출한 장면만 탭을 받는다. 두 앱은 화면 수명이 바뀐 입력을 폐기한다. 같은 화면에서 직전 탭과 비동기 갱신이 겹친 경우에는 [연속 버튼 확인](0144-button-click.md#연속-입력)을 적용한다. GPU 제출과 OS 합성 완료 사이에는 시간차가 있다.
2. `spinon_runtime_gpu_host_tap(host, x_px, y_px, timeout_ms, output, capacity)`은 draw와 같은 큐에서 표면 왼쪽 위 기준 물리 픽셀을 받는다. [장면](../../crates/spinon-ffi/src/runtime_gpu/presentation.rs)의 현재 순번을 소비하고 배율, 변환, 클립, 스크롤과 그리기 순서를 반영해 최상단 요소를 찾는다. 새 draw 전에는 다시 입력할 수 없다.
3. V8 소유 스레드가 문서 세대, 문서와 렌더 트리 revision, 연결과 소유권을 검사한다. 가장 가까운 button 또는 a의 **외부 키**를 JS에 보낸다. 비활성 버튼, 처리기가 없는 대상, 빈 공간은 상태를 바꾸지 않는다. 마운트와 onClick의 동기 변경을 지원한다. DOM 이벤트 전파나 링크 이동은 제공하지 않는다.
4. 성공(0) 뒤에는 변경이 없어도 draw를 호출한다. null 인자, 음수·비유한 좌표, 0인 제한 시간, 오래된 화면, JS 예외, CSS 실패와 작은 출력 버퍼는 오류다. 호출 내내 출력 버퍼는 쓰기 가능해야 한다. 실패는 0 이외의 값으로 보고한다. 실행한 이벤트를 자동 재시도하지 않는다. 소유 스레드가 JS 호출 전에 대상 확인에서 거절한 경우만 `-13`으로 구분한다. 예제는 오류를 기기 로그에 남기고 추가 입력을 중지한다. 레이아웃 대기 5초는 JS 실행 시간에 적용되지 않는다.

## 검증 범위

[사전 판정](../../plan/s05-react-gpu.md)과 [원본 로그·캡처](evidence/s05-react-gpu-2026-12-28/README.md)를 연결한다. 요소·속성의 문서 지원과 화면 지원은 별도로 판정한다. 이번 확인 범위는 div·p·button·span, 일반 텍스트와 동기 상태 갱신이다. 한 줄 편집, 끌기와 접근성 트리는 [후속 입력 계약](0109-document-controls.md)을 따른다. 자동 비동기 재표시, OS 표시 완료 콜백, 실기기와 스토어 배포는 남아 있다.
