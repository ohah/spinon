# J10 · 위치를 지정하는 두 삽입 메서드

2026-12-29 · 0.1.0-draft · [판정 계획](../../../../plan/j10-adjacent.md) · [동작과 제한](../../0156-dom-children.md#요소-안팎에-삽입) · [입력](../../../../packages/cli/scripts/dom/adjacent.js)

## 대조 결과

macOS ARM64, Node 24.20.0, Bun 1.4.2, Vite 8.3.1과 Rspack 2.2.7의 프로덕션 React 앱, Chrome 159, Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 실행했다.

- 구현 전 Chrome 표준 모드에서 독립 실행한 31개 관찰값은 두 번들러에서 새로 수집한 [Vite 기준](vite/chrome.json)·[Rspack 기준](rspack/chrome.json)과 바이트가 일치했다.
- [수집기](../../../../packages/cli/scripts/check-dom.mjs)가 각 앱에서 검사 버튼을 두 번 눌렀다. 매번 분리된 트리에서 동기 관찰과 다음 작업의 결과를 비교했다. 여섯 앱에서 31개씩 두 번 모두 일치했다.
- 앞뒤의 기존 형제를 자식으로 옮기거나 자기 위치에 다시 삽입해도 요소 객체는 유지됐다. 빈 문자열은 별도 Text였다. 위치 변환 중 요소를 이동시키면 새 위치가 기준이 됐다. 문자열로 받은 마크업은 그대로 남았다. 순환과 잘못된 수신자, 노드 종류 및 변환 오류를 거절했다.
- [Bun 검사](../../../../examples/bootstrap/editing.test.ts)에서 단일 루트와 1,048,576 UTF-16 단위 한도 초과를 제출 전에 거절했다. 변경 묶음 거부 때 텍스트 생성과 연결은 한 번만 요청했다. 모의 호스트의 명령 대조이며 실기기의 시간과 메모리 비용은 측정하지 않았다.

| 환경 | Vite 두 번째 실행 | Rspack 두 번째 실행 |
| --- | --- | --- |
| Chrome | [화면](vite/web-run2.png) | [화면](rspack/web-run2.png) |
| Android | [화면](vite/android-run2.png) | [화면](rspack/android-run2.png) |
| iOS | [화면](vite/ios-run2.png) | [화면](rspack/ios-run2.png) |

## 재현

전용 AVD와 Simulator에 한 번에 한 앱만 설치한다. 먼저 SPINON_SIM_DEVICE_SET과 기기 변수, Simulator의 idb 소켓, 새 결과를 쓸 부모 폴더를 설정한다. 마지막 명령은 저장한 자료만 [다시 검사](../../../../packages/cli/scripts/verify-dom.mjs)한다.

```sh
set -eu
for b in vite rspack; do
  node packages/cli/scripts/check-dom.mjs "$out/$b" "$avd" "$simulator" "$socket" "$b" adjacent
done
node packages/cli/scripts/verify-dom.mjs "$out" adjacent
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-adjacent-2026-12-29 adjacent
```
