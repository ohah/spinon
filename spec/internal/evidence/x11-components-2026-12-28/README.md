# X11 · JSX·TSX 컴포넌트 간 상태 유지

2026-12-28 KST · [사전 기준](../../../../plan/x11-refresh-components.md) · [계약](../../0116-react-refresh.md#여러-컴포넌트-파일) · [예제](../../../../packages/cli/examples/components/App.jsx). macOS arm64에서 Node 24.20.0, React 19.2.8, Vite 8.3.1, Rspack 2.2.7을 사용했다.

| 환경 | Vite | Rspack |
| --- | --- | --- |
| Chrome 159 | [화면](web-vite/parent.png) · [DOM](web-vite/observations.json) · [로그](web-vite/events.jsonl) | [화면](web-rspack/parent.png) · [DOM](web-rspack/observations.json) · [로그](web-rspack/events.jsonl) |
| Android 37.1 AVD ARM64 | [화면](android-vite/parent.png) · [UIAutomator](android-vite/observations.json) · [로그](android-vite/events.jsonl) | [화면](android-rspack/parent.png) · [UIAutomator](android-rspack/observations.json) · [로그](android-rspack/events.jsonl) |
| iOS 26.2 iPhone 17 Pro Simulator | [화면](ios-vite/parent.png) · [AX](ios-vite/observations.json) · [로그](ios-vite/events.jsonl) | [화면](ios-rspack/parent.png) · [AX](ios-rspack/observations.json) · [로그](ios-rspack/events.jsonl) |

각 조합에서 새 예제 복사본으로 dev를 실행한다. 입력란에 97531을 넣고 Add를 누른다. 매번 다음 화면이 보인 뒤 저장한다.

1. Label.jsx의 구분점을 /로 바꾼다. 출력은 97531 / 1이다.
2. Counter.tsx에서 Add를 Step으로, 증가량 1을 3으로 바꾼다. 그대로 1이 표시되고 한 번 더 누르면 4가 된다.
3. App.jsx에서 Studio를 Orion으로 바꾼다. 두 값과 모바일 앱 PID 또는 브라우저 문서 표식이 유지된다.
4. Counter.tsx에서 useState의 초기값을 10으로 바꾼다. 전체 리로드로 Guest / 10을 표시한다.
5. 같은 파일 6행의 return 앞에 들여쓰기 두 칸 뒤 throw new Error 호출을 삽입한다. 세대 6에서 교체 실패, 재시작과 6행 9열의 원본 오류를 확인하고 해당 호출을 삭제해 세대 7에서 복구한다.

[이벤트와 화면 관찰 대조](verify.py)는 [여섯 결과](results.txt)를 냈다. 모바일은 OS 트리에서 발췌한 값과 앱이 남긴 제출 기록을 사용했다. 실기기나 스크린 리더 동작은 검증하지 않았다. [테스트](tests.txt)는 두 번들러의 원본 위치, 경로 순환, 별칭, 검사와 컴파일 사이 원본 변경을 포함한다.

```sh
python3 -I -S spec/internal/evidence/x11-components-2026-12-28/verify.py
node --test packages/cli/test/*.test.mjs packages/react/test/*.test.mjs packages/router/test/*.test.mjs
```
