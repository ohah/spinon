# X11 · 사용자 정의 훅의 로직 변경과 상태 초기화

2026-12-28 KST · [판정 기준](../../../../plan/x11-refresh-hooks.md) · [구현 계약](../../0116-react-refresh.md#로컬-사용자-정의-훅) · [React 예제](../../../../packages/cli/examples/hooks/App.jsx)

macOS arm64에서 Node 24.20.0, React 19.2.8, react-refresh 0.18.0으로 실행했다. 원본은 보관하고 각 임시 복사본에서 CLI dev를 시작했다. 처음에는 같은 입력의 교체 후보가 두 번들러에서 모두 비어 있었다.

| 환경 | Vite 8.3.1 | Rspack 2.2.7 |
| --- | --- | --- |
| Chrome 159 | [화면](web-vite/plus6.png) · [DOM](web-vite/observations.json) · [이벤트](web-vite/events.jsonl) | [화면](web-rspack/plus6.png) · [DOM](web-rspack/observations.json) · [이벤트](web-rspack/events.jsonl) |
| Android 37.1 ARM64 AVD | [화면](android-vite/plus6.png) · [UIAutomator](android-vite/observations.json) · [이벤트](android-vite/events.jsonl) | [화면](android-rspack/plus6.png) · [UIAutomator](android-rspack/observations.json) · [이벤트](android-rspack/events.jsonl) |
| iOS 26.2 iPhone 17 Pro Simulator | [화면](ios-vite/plus6.png) · [AX](ios-vite/observations.json) · [이벤트](ios-vite/events.jsonl) | [화면](ios-rspack/plus6.png) · [AX](ios-rspack/observations.json) · [이벤트](ios-rspack/events.jsonl) |

- 97531을 입력하고 Add를 누른다. useStep.js에서 size에 곱하는 1을 3으로 변경한다. 기존 값 1을 확인하고 Add를 눌러 4를 확인한다.
- useCount.ts의 step을 2로 바꾼다. 기존 값 4를 확인하고 Add를 눌러 10을 확인한다.
- useStep.js의 초기값을 10으로 바꾼다. 입력이 초기화되어 Guest / 10이 보이고 문서 표식 또는 프로세스가 달라지는지 확인한다.

[대조 결과](results.txt)는 웹 문서 표식과 모바일의 PID별 제출 기록 및 접근성 노드에서 필요한 값과 위치를 추출한 자료에 근거한다. [회귀 검사](tests.txt)는 공유 훅, 조건부 호출 제외, 출처 불일치와 소스맵을 포함한다. 실기기·스크린 리더와 임의 모듈은 범위 밖이다.

```sh
python3 -I -S spec/internal/evidence/x11-hooks-2026-12-28/verify.py
node --test packages/cli/test/*.test.mjs packages/react/test/*.test.mjs packages/router/test/*.test.mjs
```
