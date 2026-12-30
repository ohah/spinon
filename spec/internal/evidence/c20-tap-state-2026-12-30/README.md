# 단일 터치, 클릭 조회와 스타일 해제

2026-12-30 · 0.1.0-draft · [판정 기준](../../../../plan/c20-tap-state.md) · [동작과 오류](../../0143-dom-events.md#터치로-활성화한-경로) · [적합성](../x16-tap-state-2026-12-30/README.md)

## 입력과 기록

- 변경 전 7532a4f7b에서 React·Vite Android와 iOS를 실행했다. 이후 React·Vue·Svelte 각각 Vite·Rspack으로 웹, Android, iOS를 비교했다. 모바일은 진단 기능이 없는 production 문서 앱이다. Android 17 API 37 ARM64 AVD 배율 2.625와 iPhone 17 Pro iOS 26.2 ARM64 Simulator 배율 3을 사용했다. 웹은 Chrome 159.0.8154.113의 CDP 터치 에뮬레이션으로 402×874, 배율 1이다.
- [예비 입력](../../../../packages/cli/scripts/tap-state/oracle.mjs)의 [터치](time.json) 72행, [높이와 touch-action 변형](variants.json) 96행, [마우스와 JS](mouse.json) 27행을 보관했다. 각 행은 동작, 시간, 활성 경로, 형제 배경색과 이벤트 목록이다. 터치는 CDP 응답에서 표본 요청까지 걸린 시간이다. 마우스는 표본 사이에 지정한 대기 시간이다. 새 수집 시 정확한 시간과 해제 표본은 달라질 수 있다.
- [앱의 기록 코드](../../../../packages/cli/scripts/tap-state/trace.js)는 클릭 순서, 클릭 중 일치한 대상, 430ms 뒤 조회, 첫 정적 목록, ResizeObserver가 관찰한 너비를 차례로 출력한다. 마지막 열의 기호 -, A, B, C는 64, 112, 160, 208 CSS px다. 화면의 글자는 클릭 후 타이머에서만 갱신한다. 비활성 버튼과 드래그의 결과는 그 다음 정상 클릭까지 모은다.
- ready, first, second, off, drag, again 순서로 입력했다. First와 Second는 서로 다른 버튼이며 Off는 disabled다. 드래그는 First에서 아래로 이동한다. 각 단계에서 960ms 대기 후 문서 또는 접근성 트리와 PNG를 기록한다. 웹은 신뢰된 이벤트와 그때의 일치 상태를 추가한다. 모바일은 adb와 idb로 입력했다.

| 실행 | 첫 클릭 뒤 | 마지막 클릭 뒤 |
| --- | --- | --- |
| [이전 Android](before-react-vite-android/again.json)와 [이전 iOS](before-react-vite-ios/again.json) | A - - - - | ABA --- --- - - |
| [Chrome](react-vite-web/again.json), [Android](react-vite-android/again.json), [iOS](react-vite-ios/again.json)와 나머지 조합 | A A - A -A- | ABA ABA --- A -A-B-C-A- |

Off에서는 표시가 바뀌고 클릭은 없었다. 드래그 뒤에는 추가 너비 변경이 없었다. 모바일에서 일시적 너비는 레이아웃 관찰 결과다. 120장의 PNG에서 영역 안과 밖 2,160점은 복원된 화면을 검증한다. 실제 활성 프레임의 광학 표시, 실기기, 모든 취소 및 보조 입력 장치는 이 기록으로 판정하지 않는다.

## 다시 검사하기

저장소 루트에서 다음을 실행한다.

```sh
node packages/cli/scripts/tap-state/verify.mjs spec/internal/evidence/c20-tap-state-2026-12-30
node --test --test-name-pattern='탭의 적중' tools/conformance/check.test.mjs
```

재수집에는 비어 있는 별도 경로를 쓴다. [예비 입력](../../../../packages/cli/scripts/tap-state/oracle.mjs)에 time, variants, mouse를 각각 한 인수로 주면 JSON을 출력한다. [앱 수집기](../../../../packages/cli/scripts/tap-state/collect.mjs)의 인수는 새 빌드 디렉터리, 새 기록 디렉터리, 프레임워크, 번들러, 플랫폼, 기기 ID, iOS용 idb 소켓 순서다. web은 기기와 소켓이 필요 없다. 이전 빌드는 같은 수집기와 앱 소스를 변경 전 체크아웃에 복사한다.

```sh
node packages/cli/scripts/tap-state/collect.mjs "$build" "$records/react-vite-web" react vite web
node packages/cli/scripts/tap-state/collect.mjs "$android" "$records/react-vite-android" react vite android "$serial"
node packages/cli/scripts/tap-state/collect.mjs "$ios" "$records/react-vite-ios" react vite ios "$udid" "$socket"
```

두 이전 앱에는 before- 접두어를 붙인다. [실행 파일 검사기](../../../../packages/cli/scripts/editor-input/payload.mjs)에 기록 루트, --tap-state, 모바일 14개 빌드의 out 경로를 넘겨 [실행 파일과 내장 자료 목록](payload.json)을 만든다. 원본 APK와 앱 실행 파일은 저장소에 포함하지 않는다. 재검사는 보관한 해시, 입력, 트리와 PNG의 대응을 확인한다.
