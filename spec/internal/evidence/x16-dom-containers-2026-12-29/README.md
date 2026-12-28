# X16 · 일괄 편집과 상자 크기 조건을 포함한 실행 자료

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/x16-dom-containers.md) · [시나리오와 명령](../../../0009-conformance-scenarios.md#dom-앱-일괄-검사) · [이전 12종](../x16-dom-style-2026-12-29/README.md)

## 새로 빌드한 앱

한국 시각 06시 39분부터 06시 57분 25초까지 [9eb907eee](https://github.com/ohah/spinon/commit/9eb907eeefd1bb503bc1dd25bc99fe42559f6a06)의 앱 소스와 이 변경의 검사기로 14종 371행을 실행했다. macOS ARM64, Node 24.20.0, Bun 1.4.2, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7 프로덕션 빌드다. 웹은 HeadlessChrome 159, Android는 17 API 37.1 ARM64 AVD, iOS는 iPhone 17 Pro iOS 26.2 Simulator다.

- 84개 앱을 열고 각 앱에서 버튼을 두 번 눌렀다. 입력 168회와 초기 화면을 포함한 252개 상태가 기대와 일치했다. 화면과 빌드 보고 등 632개 파일을 [입력별 목록](matrix.json)으로 다시 확인했다. 매번 Chrome에서 새로 얻은 기준도 이전 기록과 대조했다.
- [자식 편집 34행](records/children/vite/chrome.json)은 문자열과 노드 순서, 같은 객체의 이동과 오류 뒤 상태를 포함한다. [Android의 두 번째 실행](records/children/rspack/android-run2.png)에서 비교 결과를 확인할 수 있다.
- [크기 조건 18행](records/containers/vite/chrome-2.625.json)은 배율 1·2.625·3에서 상자 여섯 개의 처음·변경·복원 좌표와 스타일을 비교했다. [iOS의 두 번째 실행](records/containers/vite/ios-run2.png)은 복원이 끝난 화면이다.

## 기존 판정 재현

[재현 모드](replay.json)는 종료 코드 0, [엄격 모드](strict.json)는 2다. 시나리오 12개에서 자료 폴더 28개, 파일 1,788개와 검사기 호출 35건을 대조했다. 플랫폼별 판정은 통과 24개, 실패 3개, 부분 검증 3개, 판정 차단 5개, 해당 없음 1개다. 두 모바일 기본 글꼴과 웹 버튼을 교체할 때의 클릭은 기존 비교에서 실패한 상태로 유지한다. 첫 재검사에서 CSSOM 입력 수를 두 개로 고정한 검사가 실패해 크기 조건을 더한 세 개로 고쳤다. [검사기 테스트](../../../../tools/conformance/check.test.mjs)에서 배율 변경과 누락도 확인한다.

```sh
p=spec/internal/evidence
bun run test:conformance:dom --verify-original "$p/x16-dom-matrix-2026-12-29"
bun run test:conformance:dom --verify-style "$p/x16-dom-style-2026-12-29"
bun run test:conformance:dom --verify "$p/x16-dom-containers-2026-12-29"
bun run test:conformance
bun run test:conformance --strict
```

위 명령은 저장 결과를 읽는다. 실기기, 모든 DOM 연산과 CSS 속성, 접근성 읽기와 최종 화면 표시 시점은 별도로 검증해야 한다.
