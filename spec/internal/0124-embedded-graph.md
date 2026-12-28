# 0124 · 내장 그래프의 문서 앱 부팅

**0.1.0-draft** · X01, J13 · [계획](../../plan/x01-embedded.md) · [CLI 예제](../api/cli.md#문서-앱의-청크-빌드) · [실행 근거](evidence/x01-embedded-2026-12-28/README.md)

[CLI](../../packages/cli/src/graph.mjs)는 graph --embed를 선택한 React 문서 앱을 프로덕션 ESM으로 빌드한다. 디스크의 [형식 1](0103-local-graph.md)과 내장 매니페스트는 같은 JSON 바이트다. Vite와 Rspack의 실제 이름을 유지한다. [스타일 확장](0131-graph-css.md)부터 App.css를 별도 객체로 전달한다. [PNG 주소 확장](0125-graph-png.md)부터 가져온 PNG를 별도 객체로 쓴다. 원격 다운로드는 포함하지 않는다.

## 호출과 검증

embedded-graph Cargo 기능과 SPINON_EMBEDDED_GRAPH를 켠다. [호스트](../../packages/cli/native/app.h)는 첫 배치에서 아래 함수를 호출한다.

```cpp
int result = spinon_runtime_gpu_host_eval_embedded(
    host, target, targetLength, payload, payloadLength, 5000, report, capacity);
```

- 렌더 큐가 소유한 유효한 문서 호스트, 지정된 길이의 읽기 전용 두 버퍼, 양의 CSS 대기 시간과 쓰기 가능한 보고 공간을 전달한다. 포인터는 호출 중에만 유효하다. 성공은 0, 잘못된 인수와 그래프는 -1이다. 실행 또는 장면 게시 실패는 기존 eval과 같은 음수다.
- target은 앱 ID, 런타임 ID, 매니페스트의 소문자 SHA-256을 담은 JSON 배열로 최대 32 KiB다. 플랫폼과 아키텍처는 컴파일한 대상에서 얻는다. payload는 매니페스트 원문 문자열과 객체 목록을 순서대로 담은 JSON 배열이며 최대 8 MiB다. 각 객체는 소문자 SHA-256과 내용의 쌍이다. JS와 CSS 내용은 UTF-8 원문, PNG 내용은 표준 Base64 문자열 하나를 담은 배열이다. 이 두 버퍼는 네이티브 컴파일용 내부 표현이며 배포 형식을 변경하지 않는다.
- [검증기](../../crates/spinon-ffi/src/runtime_gpu/ffi/embedded.rs)는 매니페스트와 기대 해시를 대조하고, 중복 객체와 여분을 거절한다. [기존 로더](../../crates/spinon-graph/src/lib.rs)가 모든 객체의 크기와 해시, 대상·참조·도달성을 확인한다. 검증된 전체 스냅샷을 V8 소유 스레드에 한 번 넘긴다. 그래프 본문과 기대 해시는 같은 앱에 들어가므로 별도 발행자의 서명을 검증하는 기능은 아니다.
- main 기능을 [모듈 실행 경로](0106-v8-modules.md)에서 평가한다. 장면 게시, 접근성 연결, 타이머로 만든 변경은 기존 문서 앱과 같다. 표면 재생성은 같은 세션과 모듈 캐시를 유지한다. 프로세스를 다시 만들면 새 세션이 시작된다.

이 버전은 앱에 포함한 모든 JS 바이트를 부팅 때 검증한다. 동적 import로 모듈 평가를 미룰 수 있다. 각 청크의 필요 시 다운로드, 그래프 교체와 OTA의 첫 프레임 확인은 남아 있다.
