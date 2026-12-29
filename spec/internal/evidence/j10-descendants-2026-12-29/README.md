# J10 · 태그와 클래스에 따른 라이브 목록

2026-12-29 · 0.1.0-draft · [판정 계획](../../../../plan/j10-descendant-collections.md) · [동작과 한계](../../0137-dom-collections.md#태그와-클래스로-자손-찾기) · [비교 입력](../../../../packages/cli/scripts/dom/descendants.js)

## 대조 결과

macOS ARM64, Node 24.20.0, Bun 1.4.2, Vite 8.3.1·Rspack 2.2.7, Chrome 159, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 비교했다. 먼저 표준 모드 빈 문서에 앱 루트를 만들고 [독립 입력](../../../../packages/cli/scripts/dom/descendants.js)을 실행했다. [Vite](vite/chrome.json)와 [Rspack](rspack/chrome.json) 앱을 만들 때 새로 얻은 두 기준은 모두 최초 기록과 바이트 단위로 같았다.

- 태그 검색어 sPaN과 span은 같은 두 요소를 찾았지만 목록 자체는 달랐다. 같은 부모의 같은 검색어는 다음 작업까지 보관한 목록을 반환했다. 공백과 중복을 포함한 클래스 검색, 요소의 순서 변경, 클래스 제거와 반복 중 첫 항목 삭제에 따른 결과를 비교했다.
- 같은 문단 안의 두 span을 선택해 둔 뒤 다른 부모로 옮겼다. 두 번째 요소가 첫 번째보다 앞서게 되면 라이브 목록은 그 순서를 따라갔다. 기존 querySelectorAll의 목록은 원래 순서를 유지했다.
- 프로덕션 React 앱 여섯 개에서 각각 버튼을 두 번 눌렀고, 26개 항목이 매번 일치했다. 중간 단계는 실행 중인 앱이 판정하고 화면에는 검사 횟수와 결과가 표시된다.

| 환경 | Vite 두 번째 입력 | Rspack 두 번째 입력 |
| --- | --- | --- |
| 웹 | [화면](vite/web-run2.png) | [화면](rspack/web-run2.png) |
| Android | [화면](vite/android-run2.png) | [화면](rspack/android-run2.png) |
| iOS | [화면](vite/ios-run2.png) | [화면](rspack/ios-run2.png) |

[모의 HostDocument](../../../../examples/bootstrap/editing.test.ts)는 깊이 12,000의 단일 경로를 제공했다. 기준 요소의 자손 11,999개와 문서 전체 12,000개를 세고 일치하지 않는 이름을 찾은 뒤에도 등록한 래퍼는 기준 요소 하나였다. 두 목록에서 마지막 항목을 꺼낸 뒤 같은 객체였고 등록된 래퍼는 두 개였다. 변경 묶음과 예약은 없었다. 실제 가비지 컬렉션 시점과 모바일 성능을 측정한 실험은 아니다.

## 재현

전용 기기와 Simulator 세트, idb 소켓, 새 결과를 쓸 부모 폴더가 필요하다. [보관 자료 재검사](../../../../packages/cli/scripts/verify-dom.mjs)는 기기 없이 마지막 한 줄만 실행한다.

```sh
set -eu
for b in vite rspack; do
  node packages/cli/scripts/check-dom.mjs "$out/$b" "$avd" "$simulator" "$socket" "$b" descendants
done
node packages/cli/scripts/verify-dom.mjs "$out" descendants
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-descendants-2026-12-29 descendants
```
