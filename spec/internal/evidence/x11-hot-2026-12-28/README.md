# X11 · 자기 수락 JS 모듈

2026-12-28 · 0.1.0-draft · [내부 계약](../../0116-react-refresh.md#js-모듈-수락과-정리) · [비교 기준](../../../../plan/x11-hot-leaves.md)

Node 24.20.0과 React 19.2.8에서 [실행기](../../../../packages/cli/scripts/check-hot.mjs)로 [예제](../../../../packages/cli/examples/hot/App.jsx)를 복사했다. 실행기 인자는 새 출력 디렉터리, 전용 AVD 일련번호, 전용 시뮬레이터 UDID, idb 소켓, 번들러 이름 순이다. SPINON_SIM_DEVICE_SET으로 전용 장치 집합을 지정한다. Chrome은 agent-browser로 버튼을 클릭하고 DOM과 performance.timeOrigin을 기록했다. 모바일은 OS 트리에서 버튼 중앙을 찾아 누르고 문구와 조사 명령의 PID를 기록했다. JSON 옆에 같은 플랫폼 이름과 단계 이름의 PNG를 두었다.

| 번들러 | Chrome 159 | Android 37.1 ARM64 AVD | iOS 26.2 iPhone 17 Pro 시뮬레이터 |
| --- | --- | --- | --- |
| Vite 8.3.1 | [7단계](vite/web.json) | [7단계](vite/android.json) | [7단계](vite/ios.json) |
| Rspack 2.2.7 | [7단계](rspack/web.json) | [7단계](rspack/android.json) | [7단계](rspack/ios.json) |

여섯 조합 모두 A 0 → A 1 → A→B A 수락 1 → CSS만 교체해 같은 문구 → B→C B 수락 1까지 같은 인스턴스와 버튼을 유지했다. D 수락 중 예외에 refresh-fallback이 한 번 발생하고 새 인스턴스에서 D 0 → D→E D 수락 0을 확인했다. 화면의 문구는 직전 정리가 넘긴 값과 직전 수락 처리기의 버전을 함께 표시한다. 파일 단위 전송, 종료 시 해제와 실기기는 판정하지 않았다.

[회귀 검사](../../../../packages/cli/test/refresh.test.mjs)는 두 컴포넌트가 공유하는 TS 파일의 단일 정리, 예외, 비동기 결과와 위치 매핑도 대조한다. Rspack 프로덕션 ESM에 비활성 콜백이 남는 문제를 수정했다. 두 번들러와 세 대상의 청크 실행 코드에서 개발 분기를 제거하고 소스맵에는 원문을 남겼다. 프로덕션에서 소스맵을 공개할 때 원문도 노출된다.
