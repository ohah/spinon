# 0002 · UI 트리와 이벤트

**상태:** 제안 · **명세 버전:** `0.1.0-draft`

## 호스트 작업

프레임워크 어댑터는 다음 의미의 작업을 스피논 호스트에 제출한다. 이 목록은 **언어 간 C ABI 형식이 아니라 의미 계약**이다.

| 작업 | 입력과 효과 | 실패 조건 |
| --- | --- | --- |
| `create` | 새 노드 ID, 태그 종류, 초기 속성으로 분리된 노드를 만든다. | 같은 수명의 중복 ID, 미지원 태그, 잘못된 속성 |
| `insert` | 부모 ID와 삽입 위치를 지정해 노드를 트리에 연결한다. | 없는 부모, 순환 참조, 허용되지 않는 자식 종류 |
| `update` | 속성 또는 텍스트 값을 바꾸고 필요한 스타일·배치·그리기 영역을 무효화한다. | 제거된 노드, 잘못된 값 |
| `move` | 살아 있는 노드와 하위 트리를 새 위치로 옮긴다. | 순환 참조, 다른 트리 수명 |
| `remove` | 노드와 하위 트리를 표시 부모에서 분리한다. DOM JS 래퍼 객체가 살아 있는 동안 노드 ID와 자식 순서를 보존하며, 자원·콜백 회수는 별도 폐기 수명에 따른다. | 부모·문서·소유자 불일치, 이미 폐기된 노드 |
| `commit` | 앞선 작업 묶음을 검증해 새 트리 revision으로 공개한다. | 묶음 내부의 참조·순서 오류 |

초기 Rust 코어는 0이 아닌 64비트 노드 ID를 받고, 성공한 생성·삭제 뒤 같은 트리 수명에서 ID를 재사용하지 않는다. 커밋은 기준 revision을 검사하고 작업 묶음 전체를 후보 상태에 적용한다. 어느 작업이 실패하면 기존 트리와 revision을 보존하고 묶음 전체를 거부한다. 이 초안의 오류에는 실패한 작업의 0 기반 위치가 포함되며 자동 재시도는 하지 않는다. 빈 묶음은 revision을 올리지 않는다. 세부 Rust API와 제한은 [내부 트리 코어 명세](internal/0002-rust-tree-core.md)를 따른다.

이 결정은 내부 Rust 코어의 실험 계약이다. `spec/0002`의 웹·모바일 공통 의미와 제안 상태를 확정하지 않으며 C ABI, JavaScript 어댑터의 재동기화·재시도, 이벤트 수명은 별도 작업으로 남는다. `commit` 성공은 트리 갱신을 뜻하며 픽셀 표시 완료를 뜻하지 않는다.

웹 DOM 이름과 호출 형태를 일부 제공하는 제안은 [모바일 DOM 호환 명세](0007-dom-compatibility.md)를 따른다. 현재 S01 트리 모델은 요소 안의 선택적 텍스트와 노드 자식 목록으로 되어 있어, DOM의 요소·텍스트 노드가 순서대로 섞인 자식을 표현하지 못한다. DOM 호환 계층이 이 실험 구조를 곧바로 공개 API로 감싸서는 안 된다. 문서·노드 종류, 동기 조회·변경, JS 래퍼 객체 수명과 오류 의미를 포함한 별도 트리 계약이 필요하다.

이 문서에서 `remove`는 논리 트리에서 떼는 동작입니다. DOM `removeChild()`는 같은 노드를 반환하고 다시 삽입할 수 있어야 합니다. 어댑터가 더는 소유하지 않는 노드의 실제 메모리 회수는 `dispose` 수명으로 분리합니다. 현재 S01의 `Operation::Remove`는 하위 노드를 트리에서 폐기하므로 이 DOM 의미와 다릅니다. [R03 내부 호스트 계약 초안](internal/0003-shared-host-contract.md)은 이 차이를 포함한 공통 제안을 기록하며 아직 공개 API 지원을 뜻하지 않습니다.

프레임워크의 React Fiber, [Vue 반응성](api/vue.md), [Svelte 컴파일 결과](api/svelte.md)는 각 어댑터가 소유한다. Rust 코어는 이 알고리즘을 재구현하지 않고 호스트 작업과 그 결과만 소유한다.

## 이벤트

플랫폼 입력 → 플랫폼 presentation 확인 신호로 선택한 frame의 좌표·대상 판정 또는 접근성 동작 → 노드 ID·이벤트 종류 → JS 핸들러 순서로 전달합니다. 이벤트는 대상 판정에 사용한 frame ID와 revision을 가져야 합니다. presentation 확인 신호가 광학 표시 완료를 증명하지는 않습니다. 내부 첫 클릭 전달의 frame 확인·입력 순서·stale target·handler 소유 정책은 [0023 S05 입력 이벤트 전달 계약](internal/0023-s05-event-delivery.md)에 제안했습니다. 일부를 내부 문서 앱에서 확인했습니다. 공개 이벤트 호환은 검증 대기입니다.

모바일 문서 앱은 단일 탭을 승인한 뒤 적중 요소와 조상을 [활성 표시](api/html-observations.md#터치와-활성-표시)에 사용한다. [대상 검증과 해제](internal/0143-dom-events.md#터치로-활성화한-경로)는 클릭 실행 여부와 별도로 처리한다.

웹 문서 앱의 [버튼 터치](api/platform.md#웹-터치-중-버튼-교체)는 주 접촉이 시작한 버튼 객체와 같은 포인터 번호의 클릭 대상을 비교한다. 기본 설정에서는 그 사이에 다른 버튼이 나타나면 새 버튼을 실행하지 않는다. 앱의 핸들러만 바뀐 경우는 같은 대상으로 본다. 키보드와 마우스 입력에는 이 비교를 적용하지 않는다.

기본 이벤트 handler는 UI·GPU 경로가 완료를 기다리지 않도록 JS 실행 경로에 비동기로 제출합니다. 이 정책만으로 preventDefault() 등 웹의 동기 이벤트 취소 의미를 지원한다고 약속하지 않습니다. 동기 기본 동작 제어는 별도 적합성 계약으로 남습니다.

S05.1은 내부 입력 envelope와 callback owner 정책을 문서화했습니다. 내부 앱은 [JS 이벤트 전파와 리스너 수명](internal/0143-dom-events.md), [제출 장면의 버튼과 내부 링크 활성화](internal/0144-button-click.md#내부-링크와-처리기-인자)를 확인했습니다. 문서 세대와 변경 번호가 같은 활성 버튼과 내부 링크의 click을 JS 경로에서 캡처·대상·버블 순으로 보냅니다. 문서 캡처에서 전파를 멈추면 앱 처리기를 건너뜁니다. 취소 상태는 앱 처리기와 문서 버블에서 공유합니다. 플랫폼의 기본 동작을 동기 취소하는 기능은 열어 둡니다.

[이벤트 처리기 프로퍼티](internal/0143-dom-events.md#이벤트-처리기-프로퍼티)는 일반 리스너와 별도로 등록합니다. 모바일에서 DOM의 onclick에 대입한 함수와 프레임워크에 전달한 onClick은 각각의 경로에서 실행합니다.

[스크립트의 click 호출](internal/0144-button-click.md#스크립트로-호출한-클릭)은 DOM 리스너에 신뢰되지 않은 PointerEvent를 동기 전파합니다. 모바일에서 플랫폼 입력을 승인하거나 기본 이동 및 프레임워크 처리기를 실행하지 않습니다.

첫 수직 구현의 목표는 button의 단일 손가락 tap에 대한 click입니다. 플랫폼 recognizer의 tap 판정은 웹과 같다고 간주하지 않습니다. onClick은 React adapter의 작성 문법이며 Vue·Svelte는 자체 문법을 사용합니다. onClick의 public event argument, 일반 요소의 DOM Event 전파·캡처, stopPropagation(), preventDefault(), pointer 취소, 키보드·접근성 활성화 순서는 아직 미정입니다. 분리된 target을 버리는 첫 내부 정책은 일부 Pointer Events mapped mouse event의 조상 target 권고와 차이가 있으며 웹 이벤트 동등성을 주장하지 않습니다. 기준과 제외 범위는 [0023](internal/0023-s05-event-delivery.md)에 둡니다.

## 표시 프레임과 revision

다음은 트리 변경·계산·화면 입력 사이의 일관성을 위한 제안 계약이다. 공개 JavaScript API나 구현 완료 선언은 아니다.

- HostDocument 변경은 JavaScript 실행 경로에서 동기적으로 커밋할 수 있지만 스타일·레이아웃·표시 snapshot의 계산과 GPU 제출은 비동기 단계다. 성공한 논리 변경이 그 즉시 화면에 표시됐다고 간주하지 않는다.
- 계산 결과와 표시 frame은 입력 출처를 식별해야 한다. HostDocument의 `DocumentGeneration`, `DocumentRevision`, `RenderTreeRevision`을 서로 합치지 않는다. 스타일 입력 소유자는 DOM 문서 바깥 stylesheet 목록·순서·내용과 UA/style profile 입력의 `StyleRevision`을 소유하고, 플랫폼 환경 snapshot 소유자는 viewport 등 레이아웃 입력의 `EnvironmentRevision`을 소유한다. `spinon-layout::LayoutInputRevision`과 결과는 이 두 revision과 문서 source를 함께 보존한다. `FrameId`와 `SurfaceGeneration`은 아직 runtime stamp에 연결하지 않았다.
- 현재 `CssViewport`는 너비·높이·device scale factor를 보존하며 `EnvironmentRevision`이 그 값을 식별한다. 이후 safe area·시스템 글꼴 크기·color scheme 등이 실제 계산 입력에 연결되면 같은 환경 snapshot의 대상과 revision 갱신 규칙도 명세해야 한다. 환경 변경만으로 `DocumentRevision`을 인위적으로 증가시키지 않는다.
- 기존 S04 fixture의 snapshot admission은 호출자가 함께 제공하는 현재 style revision·viewport와 계산 결과를 비교해 불일치 전체를 거부한다. 이를 제품 렌더 경로의 완료된 stale 폐기로 간주하지 않는다. 제품용 다중 소유자 현재 입력의 원자 snapshot, 계산 취소·재예약, GPU queue의 최종 재검증은 아직 구현되지 않았다. 자세한 소유권·갱신 규칙과 한계는 [레이아웃 엔진 계약](internal/0009-layout-engine.md), 고정 비교 기준은 [S02 revision gate 기준](internal/evidence/s02-layout-revision-precomparison-2026-10-04.md)을 따른다.
- 플랫폼 입력은 최신 커밋 문서가 아니라 플랫폼 presentation 확인 신호로 입력 시점에 선택한 frame의 식별자와 표시 트리를 사용해야 한다. 이벤트와 frame이 연결되지 않거나 대상 노드가 그 뒤 분리됐다면 새 문서의 다른 노드로 대상을 바꾸지 않는다. 플랫폼별 입력 sampling·presentation 확인 연결은 S04.10·S05·S07 검증 전까지 미정이다.
- 네이티브 프레임 구동기는 문서 commit 뒤 GPU 화면을 예약하는 내부 경로다. JavaScript `requestAnimationFrame()`·`cancelAnimationFrame()`의 노출과 시간 의미는 [J04](STATUS.md#javascript-api-구현-체크리스트)에서 별도로 결정한다. JavaScript 작업 우선순위 대기열도 GPU 프레임 대기열과 별개이며 [내부 스케줄러 계약](internal/0006-js-task-scheduler.md)의 소유다.
- [중첩 스크롤](internal/0148-nested-drag.md)은 첫 이동 방향에서 한 번만 대상을 고르고 프레임 갱신 중 대상이 사라지면 나머지 이동을 중단한다. 접근성 동작 영역에 각 스크롤 창의 잘림을 반영한다.
- 모바일 문서 앱은 [드래그 중의 프레임 예약](internal/0147-scroll-frames.md)에서 화면 범위를 동기화한 뒤 같은 표면에 같은 장면을 이미 제출했다면 직전 프레임을 유지한다. 명시적 그리기와 재연결 뒤 첫 제출은 유지 대상에서 제외한다.
- GPU 제출 또는 `Queue::present()` 호출은 화면 표시 완료 증거가 아니다. 실제 표시 frame과 콜백의 연결 방법은 플랫폼 계약과 검증 근거가 준비될 때까지 완료로 주장하지 않는다.

## 스레드와 수명

### 결정된 실행 기본값

- 앱 JavaScript와 일반 이벤트 핸들러는 UI 입력·GPU 프레임 처리와 분리된 백그라운드 실행 경로에서 처리한다. UI·GPU 프레임 경로는 앱 JavaScript 완료를 동기 대기하지 않는다.
- 각 V8 Isolate는 한 번에 한 실행 경로만 소유한다. [R06 실험](internal/0005-v8-runtime-session.md)은 세션별 전용 OS 스레드와 직렬 명령 큐를 사용하지만, 제품에서 세션별 스레드와 공유 실행기 중 무엇을 택할지는 아직 정하지 않았다.
- 기본값은 UI·GPU 경로가 일반 앱 JavaScript에 동기적으로 막히지 않도록 한다. 실행 중인 JavaScript가 같은 Isolate에 제출된 후속 이벤트·작업을 지연시키는 것과 전체 CPU 경합은 별도 문제다.
- UI 스레드에서 직접 실행하는 스크립트는 향후 선택적 기능으로만 검토한다. 대상 함수나 이벤트를 명시적으로 선택하고, 실기기 측정으로 입력 지연 개선이 확인된 짧은 상호작용에 한정한다. 일반 프레임워크 렌더링, 네트워크·네이티브 모듈 호출, 동기 교차 스레드 대기, 장시간 계산은 UI 실행 대상에 포함하지 않는다.
- UI 실행 기능에 별도 Isolate가 필요한지, 값 전달과 렌더 커밋을 어떻게 연결할지는 정하지 않았다. 현재 백그라운드 Isolate를 UI 스레드로 옮겨 호출하는 설계는 기본 계약으로 삼지 않는다. 구체적 API 문법과 실행 환경은 미정이다.
- Worker API는 기본 백그라운드 실행과 별도 기능이다. Worker 지원을 암묵적으로 약속하지 않으며 추가 Isolate의 수명·메시지 전달·취소·오류·플랫폼 지원을 별도로 명세한다.
- 앱 작업의 우선순위 분류는 Chromium의 작업 출처 중심 설계와 웹의 `user-blocking`·`user-visible`·`background` 개념을 참고한다. 이는 Blink 내부 스케줄러 복제나 해당 JavaScript API의 지원 선언이 아니다. 자세한 결정 방향과 미정 계약은 [내부 JavaScript 작업 스케줄러 설계](internal/0006-js-task-scheduler.md)에 둔다.

### 아직 확정할 동작

- JS Isolate, Rust 문서 트리, GPU 표면은 각각 소유 경계가 있다. 핸들·콜백·GPU 자원을 경계 너머로 넘길 때 소유자, 해제 시점, 오류 전달을 정한다.
- Android 에뮬레이터와 iOS 시뮬레이터는 기본 UI 분리와 R06 세션 소유권 실험만 확인했다. 실기기 지연·메모리, iOS JITless 제약, 앱별 전용 OS 스레드와 공용 실행기의 공정성·head-of-line 대기·종료 격리는 미검증이다.
- HostDocument 소유자, UI 커밋 경계, revision 전달과 충돌 복구, 제품 작업 출처 매핑·backpressure, 취소·종료 제한 시간 및 오류 복구는 미정이다. R06 실험 큐의 기본은 strict priority/FIFO이며 일반 기아 방지를 두지 않는다. Android·iOS 시뮬레이터의 실제 V8에서 혼합 우선순위 여섯 작업 단일 배치 선택 순서와 등급별 FIFO를 확인했다. 별도 [가중 순환 세션](internal/0006-js-task-scheduler.md#가중-순환-세션)에서 등급별 선택 간격을 검증했다. [검증 기록](internal/evidence/r06-priority-simulators-2026-09-30.md)
- 첫 화면의 초기 JavaScript 실행과 첫 GPU 프레임 순서, 초기화 지연·실패 때 표시 동작은 미정이다.
