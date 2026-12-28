# X13 · 화면 조사와 JS 작업자 통계

2026-12-29 · 0.1.0-draft · [실행 전 기준](../../../../plan/x13-queue.md) · [내부 형식](../../0113-document-inspect.md#모바일-js-대기열) · [큐 포화 비교](../e05-sources-2026-12-29/README.md)

## 실행 결과

[기존 컨트롤 앱](../../../../packages/cli/scripts/semantics/app/App.jsx)을 Vite 8.3.1과 Rspack 2.2.7에서 각각 두 정책으로 개발 빌드했다. Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 이름 없는 비활성 버튼을 다른 버튼으로 활성화하고 이름을 부여한 다음 복원했다. 각 정책 폴더에서 번들러·OS별 0, 1, 2번 JSON은 앱의 첫 상태와 두 번의 입력 뒤 상태다. 같은 이름의 PNG로 화면을 남겼다.

- [기본 Android](strict/vite/android/1.json)와 [기본 iOS](strict/rspack/ios/1.json)의 정책은 strict-priority-fifo다. [순환 Android](weighted/rspack/android/2.json)와 [순환 iOS](weighted/vite/ios/2.json)는 weighted-8-4-1-fifo다. 8개 앱에서 활성화 명령의 수락과 꺼냄이 모두 0 → 1 → 2였고 포화 거절과 실패 회수는 없었다. 스크립트 한 건, 최대 대기 한 건, 관측 시점 대기 0건이었다. 첫 장면에서는 Android의 타이머 선택 수가 1, iOS는 0이었다. 시간에 따라 달라질 수 있으므로 이 횟수 차이를 통과 조건으로 쓰지 않는다.
- [실행기](../../../../packages/cli/scripts/semantics/run.mjs)는 각 장면에서 OS 정보와 CLI 트리·단일 노드를 읽고 [MCP와 CLI 조회 및 이전 번호 거부](../../../../packages/cli/test/mcp.test.mjs)를 확인했다. 24개 보고의 컨트롤 총 216개에서 이름 유무, 역할과 활성 여부를 대조했다. 기기 위쪽 여백을 뺀 뒤 물리 픽셀 기준 네 변의 최대 차이는 0.5였다. 원본 rows에는 합성 앱의 OS 레이블이 있다. CLI가 돌려준 scene에는 레이블·입력 원문·링크 주소를 담지 않는다.
- [오류 검사](../../../../packages/cli/test/tree.test.mjs)에서 잘못된 정책·계수·필드와 등급·출처 불일치를 거절했다. [크기 제한](../../../../crates/spinon-ffi/src/runtime_gpu/ffi/inspect/tests.rs)에서는 대기열과 컨트롤 순으로 추가 자료를 제외했다. 기존 컨트롤 보고도 계속 읽는다. 장면을 확인한 다음에 버튼을 한 번씩 눌렀다. 더 빠른 정책이나 실기기 성능을 판정하지 않는다.

## 재현

다른 미리보기 앱이 없는 전용 기기를 사용한다. iOS 전용 SPINON_SIM_DEVICE_SET, IDB_SOCKET과 두 기기 ID를 지정한다. 새 출력 위치에서 실행하고 마지막 줄로 저장 결과만 재검사할 수 있다.

```sh
for mode in strict weighted; do
  export SPINON_CLI_WEIGHTED_TASKS=0
  if test "$mode" = weighted; then export SPINON_CLI_WEIGHTED_TASKS=1; fi
  for b in vite rspack; do
    mkdir -p "$out/$mode/$b"
    node packages/cli/scripts/semantics/run.mjs "$out/$mode/$b/android" "$b" android "$avd"
    node packages/cli/scripts/semantics/run.mjs "$out/$mode/$b/ios" "$b" ios "$sim" "$IDB_SOCKET"
  done
done
node packages/cli/scripts/semantics/queue.mjs "$out"
node packages/cli/scripts/semantics/queue.mjs spec/internal/evidence/x13-queue-2026-12-29
```
