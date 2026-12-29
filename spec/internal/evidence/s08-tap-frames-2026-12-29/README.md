# S08 · 탭이 소비한 장면과 뒤따른 표면 제출

2026-12-29 · [사전 기준](../../../../plan/s08-tap-frames.md) · [시나리오](../../../0009-conformance-scenarios.md#연속-탭의-선택과-표면-제출)

[기존 Android](../e05-android-tap-counters-2026-12-29/README.md)와 [기존 iOS](../e05-ios-tap-counters-2026-12-29/README.md)의 네 번 조회로는 중간 장면이 빠져도 구별하기 어려웠다. Rust에서 실제 탭이 소비한 장면의 키와 노드를 복사했다. 입력을 승인한 뒤 예약했던 표면 프레임의 제출이 성공하면 같은 렌더 큐에서 그 선택과 제출 번호를 함께 기록했다.

| 플랫폼 | 기본 Vite | 기본 Rspack | 가중 Vite | 가중 Rspack | 기록 끔 |
| --- | --- | --- | --- | --- | --- |
| Android 17 AVD | [원본](android/strict-vite/run.json) | [원본](android/strict-rspack/run.json) | [원본](android/weighted-vite/run.json) | [원본](android/weighted-rspack/run.json) | [가중 Vite](off/android/run.json) |
| iOS 26.2 Simulator | [원본](ios/strict-vite/run.json) | [원본](ios/strict-rspack/run.json) | [원본](ios/weighted-vite/run.json) | [원본](ios/weighted-rspack/run.json) | [가중 Vite](off/ios/run.json) |

조합마다 새 앱 한 개씩 실행했다. 첫 장면은 입력 없이 제출했다. 다음 7회는 A·B·C·D·L·A·B에 대응한다. 탭을 처음 누른 컨트롤 순번은 1·1·1·1·5·5·7, 전달 전 순번은 1부터 7이다. 소비한 장면은 2부터 8까지 각각 한 번이고, 최종 조회의 순번은 9다. 표면 세대 1에서 프레임 1부터 8까지 누락이나 중복이 없었다. 8개 앱에서 제출 64회와 버튼 선택 56건을 확인했다. 기록을 끈 두 앱에서 클릭 결과와 UI·JS 계수도 같았다.

각 단계의 frames.buttons에는 문서 순서대로 읽은 버튼 ID가 들어 있다. frames.trace에는 PID와 초과 여부, 누적 제출 배열이 들어 있다. 제출은 표면 세대·프레임 번호로 시작한다. 탭에 이어진 제출은 시작·전달 컨트롤 순번, 소비한 장면 순번, 문서 세대, 문서 버전, 렌더 트리 버전, 대상 노드 순으로 이어진다.

```sh
node packages/cli/scripts/burst/verify-frames.mjs spec/internal/evidence/s08-tap-frames-2026-12-29
node --test packages/cli/test/tap-frames.test.mjs
```

새 수집은 [입력 수집기](../../../../packages/cli/scripts/burst/pressure.mjs)에 SPINON_CLI_FRAME_PROBE=1을 지정한다. 중간 제출의 삭제·중복, PID, 버전, 노드 교체 등 18가지 변형을 조합별로 거절했다. 별도 C++ 검사에서 16회 한도와 쓰기 실패를 검사했다. 탭 선택 자체는 JS 호출이나 표시 완료를 뜻하지 않는다. 이 고정 입력은 UI 결과와 JS 누계도 함께 확인한다. 실제 표시 시각, 교체 도중 재시도와 취소 전 과정은 판정하지 않았다.
