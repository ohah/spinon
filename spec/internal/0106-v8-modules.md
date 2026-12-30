# 0106 · V8 세션에서 로컬 모듈 실행

**계약 버전** `0.1.0-draft` · J13·X01 내부 인터페이스 · 첫 공개 버전 미정

## 네이티브 호출

[헤더](../../crates/spinon-ffi/include/spinon_ffi.h)의 진입점은 다음과 같다.

```c
int32_t spinon_runtime_session_eval_local_graph(
    SpinonRuntimeSession *session, const SpinonLocalGraph *input,
    char *output, size_t output_capacity);
```

[검증 도구](../../spikes/js-compat/module-checks.inc)와 같은 Android 입력을 한 번 실행하는 예다. `path`는 [빌드 결과](0105-bundler-graph.md)의 manifest.json과 objects가 들어 있는 디렉터리를 가리킨다. iOS 시뮬레이터에서는 대상에 맞게 `ios`와 `arm64`를 쓴다.

```c
#include "spinon_ffi.h"
int run_once(const char *path) {
    char report[65536];
    SpinonRuntimeSession *session = spinon_runtime_session_new(report, sizeof report);
    if (!session) return -7;
    SpinonLocalGraph input = {path, "net.example.app", "android",
                              "arm64-v8a", "runtime:test", "main"};
    int result = spinon_runtime_session_eval_local_graph(session, &input, report, sizeof report);
    spinon_runtime_session_free(session);
    return result;
}
```

호출자는 세션과 입력, 겹치지 않는 출력 공간을 반환 시점까지 유지한다. 여섯 필드는 순서대로 고정 디렉터리, 앱 ID, 플랫폼, 아키텍처, 런타임 ID, 진입 기능이다. 모두 비어 있지 않고 NUL로 끝나는 UTF-8 문자열이다. 기본값은 없다. 앱과 대상은 신뢰하는 호스트가 정한다. 파일을 읽는 도중 경로를 다른 주체가 바꿀 수 있는 디렉터리는 이 API의 입력으로 쓰지 않는다.

## 소유권과 실행 순서

1. [FFI](../../crates/spinon-ffi/src/runtime_session/modules.rs)가 호출 스레드에서 [open_local](../../crates/spinon-graph/src/local.rs)로 [0103](0103-local-graph.md)의 전체 파일을 읽고 검증한다. JS 청크는 1,024개, import 관계는 16,384개, UTF-8 JS 원본은 청크별 길이의 합계 64 MiB까지다. V8에서 청크 ID 길이는 4,096바이트까지다. 이 한도는 설치나 전체 메모리 한도를 정의하지 않는다.
2. [RuntimeSession::eval_graph](../../crates/spinon-runtime/src/session/modules.rs)가 기능 진입점을 확인하고 스냅샷을 세션 큐로 이동한다. FFI는 UserVisible 우선순위로 응답까지 기다린다. UI 스레드에서 파일 I/O를 피한다. JS에서 세션을 재호출하지 않는다. 요청별 취소 API는 없다.
3. 세션 소유 스레드에서만 [V8](../../native/v8/src/spinon_modules.inc)에 길이를 명시한 원본·지정자와 청크 인덱스를 잠시 빌려준다. 모든 모듈을 컴파일하고 정적 요청과 매핑을 양방향으로 대조한 뒤 연결한다. 동적 대상도 이때 구문과 연결을 검사한다. 진입 모듈을 평가한 뒤 마이크로태스크를 처리한다. 이후 [동적 요청](../api/js-modules.md)은 V8에 남은 모듈과 해당 출발 모듈의 매핑을 쓴다. 파일을 다시 읽지 않는다.
4. 평가 전 준비에 실패하면 후보를 버려 같은 세션으로 재시도할 수 있다. 평가 시작 뒤에는 예외가 나도 그래프가 고정되고 이미 실행한 JS 부작용을 되돌리지 않는다. 새 그래프가 필요하면 세션을 새로 만든다. 기존 세션은 모든 호출이 끝난 뒤 해제한다. 모듈과 출처 식별자의 V8 참조는 Isolate 폐기 전에 해제한다.

## 반환과 진단

| 반환 | 의미 |
| --- | --- |
| 0 | 진입점의 동기 평가 성공. 나중에 호출하는 동적 import는 별도 Promise로 결과를 받는다. |
| -1 | 인자·파일·호환성·해시·기능·Rust 원본 한도 오류 |
| -3 | UTF-8 보고와 마지막 NUL을 쓸 공간이 부족하다. 이미 실행됐을 수 있다. |
| -4 | 구문·정적 연결·최상위 await·평가 오류 또는 두 번째 그래프 요청 |
| -5 / -6 / -7 / -8 | 기존 세션의 큐 포화 / 닫힘 / 작업 스레드 실패 / 취소 |

입력 포인터나 문자열이 잘못되면 보고를 쓰기 전에 거부할 수 있다. 보고는 진단용이며 문장을 파싱해 분기하지 않는다. [실행 근거](evidence/j13-v8-modules-2026-12-28/README.md)에서 모바일 두 환경의 성공과 거부 사례를 확인할 수 있다. 이 경로는 서명·업데이트·CSS 적용·실기기 지원을 제공하지 않는다.

## 지연 스타일과 모듈 평가

0.1.0-draft · C02 · [청크 연결](0134-style-import.md#모바일-지연-모듈의-전용-스타일) · [모바일 실행 기록](evidence/c02-mobile-lazy-css-2026-12-30/README.md)

[문서 세션](../../crates/spinon-runtime/src/session/modules.rs)이 지연 스타일을 받으면 내부 [spinon_v8_runtime_eval_styled_graph](../../native/v8/include/spinon_v8.h)를 쓴다. 기존 spinon_v8_runtime_eval_graph는 콜백 없이 호출한다. 그래프 입력은 호출 중에만 빌린다. 세션의 user_data와 활성화 함수는 V8 해제까지 유효해야 한다. 소유 스레드에서만 호출하며 콜백 안에서 V8에 재진입하지 않는다.

- 전체 컴파일과 정적 연결 뒤에 진입 청크 번호를 한 번 전달한다. 0이면 평가하고 다른 값이면 진입에 실패한다. 진입 JS가 첫 화면을 만들기 때문에 여기서 장면을 기다리지 않는다.
- 동적 import의 평가 직전에 대상 번호를 전달한다. 0이면 평가하고 1이면 다음 표시 프레임에 다시 확인한다. 프레임을 쓸 수 없는데 대기가 필요하거나 콜백이 오류를 반환하면 요청을 거부한다. 평가 중 JS가 던진 예외는 해당 요청에 전달한다.
- 청크마다 대기 항목을 하나만 둔다. 앱의 requestAnimationFrame 번호와 분리하고 이번 처리 도중 추가한 프레임 콜백은 다음 차례에 실행한다. 세션을 닫을 때 미처리 Promise 핸들을 함께 해제한다.
