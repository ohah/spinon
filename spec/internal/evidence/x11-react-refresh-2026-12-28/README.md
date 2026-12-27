# X11·X07 · 상태를 유지한 코드 교체와 실패 복구

2026-12-28 KST. macOS arm64, Node 24.20.0, React 19.2.8, react-refresh 0.18.0. [사전 비교](../../../../plan/x11-react-refresh.md) · [계약과 한계](../../0116-react-refresh.md)

| 환경 | Vite 8.3.1 | Rspack 2.2.7 |
| --- | --- | --- |
| Chrome 159 | [화면](web-vite/next.png) · [DOM](web-vite/observations.json) · [이벤트](web-vite/events.jsonl) | [화면](web-rspack/next.png) · [DOM](web-rspack/observations.json) · [이벤트](web-rspack/events.jsonl) |
| Android 37.1 ARM64 AVD | [화면](android-vite/next.png) · [UIAutomator](android-vite/observations.json) · [이벤트](android-vite/events.jsonl) | [화면](android-rspack/next.png) · [UIAutomator](android-rspack/observations.json) · [이벤트](android-rspack/events.jsonl) |
| iOS 26.2 iPhone 17 Pro Simulator | [화면](ios-vite/next.png) · [AX](ios-vite/observations.json) · [이벤트](ios-vite/events.jsonl) | [화면](ios-rspack/next.png) · [AX](ios-rspack/observations.json) · [이벤트](ios-rspack/events.jsonl) |

첫 실행은 웹·Android의 Vite와 iOS의 Rspack이었다. 반대 조합은 진단 메시지와 훅 별칭 제외를 추가한 뒤 실행했다. 기존 사용자 앱과 분리된 전용 가상 기기에서 확인했다. 모바일 관찰 파일은 접근성 이름·값·영역과 앱의 PID별 제출 기록을 발췌했다. 웹은 문서에 직접 설정한 표식과 폼 값을 읽었다. 기기 접근성 트리와 스크린 리더로 실행한 결과는 구분한다.

## 재현 순서

[폼](../../../../packages/cli/examples/form/App.jsx)을 임시 디렉터리에 복사해 [dev](../../../api/cli.md#문서-앱의-react-fast-refresh)를 각 환경에서 실행한다. 각 변경 뒤 제출 또는 DOM 업데이트를 기다린다.

1. 97531을 입력한다. Studio를 Orbit으로, Clear를 Save로, 해당 클릭의 빈 문자열을 Saved로 바꾼다. 같은 입력값에 제목과 버튼이 변경돼야 한다. 배경색 #254cdc를 #007464로 바꾸고 Save를 누르면 입력값과 출력이 Saved가 돼야 한다.
2. App.jsx 전체를 `export const broken = ;`로 바꾸면 1행 23열이 보고된다. 직전 소스를 복원하며 제목만 Recovered로 바꾼다. 이전 값 Saved를 확인한다.
3. return 앞에서 name이 비어 있지 않으면 예외를 던지고 제목은 Fallback으로 바꾼다. 이전 상태에서만 실패하므로 재시작 시 Ready로 복구한다. 웹은 복구한 페이지에 이전 실행 오류가 남으면 실패다. 첫 실험에서 이 문제가 발생해 교체 중 오류와 새 페이지 오류의 처리를 분리한 후 다시 검증했다.
4. Recovered 버전에서 97531을 입력한다. 반환 직전에 useState(0)을 추가하며 제목을 Reset으로 바꾸면 새 루트의 값은 비어 있어야 한다.
5. 추가했던 훅을 지우고 첫 줄에서 icon.png를 기본 가져오기한다. 버튼 뒤에 64×64 이미지로 표시하고 Save를 누른다. 같은 경로의 PNG만 변경한다. [픽셀 검사](colors.swift)가 12개 캡처를 원본과 대조했다. [결과](colors.txt)는 각각 RGB (246, 50, 41), (31, 92, 243)이고 두 번째 화면도 Saved였다.
6. 6행 return 앞에 항상 던지는 예외를 삽입한다. [웹](web-rspack/crash.png)과 두 OS 모두 새로 시작한 앱에 6행 9열 실행 오류가 남고 정상 버전 저장으로 복구돼야 한다.
7. 모바일에서 홈 또는 설정으로 전환하고 Reset을 Timeout으로 바꾼다. 활성 화면의 응답이 없을 때 새 PID로 다시 시작한다.

## 확인

저장소 루트에서 다음 명령을 사용했다. [대조 결과](results.txt)와 [테스트](tests.txt)를 보관했다. [교체 단위 검사](../../../../packages/cli/test/refresh.test.mjs)는 이전 효과의 해제와 새 효과 등록 순서, 이전 콜백 폐기, 같은 React 인스턴스, 소스맵을 검사한다. 실기기·성능·미지원 모듈은 범위에서 제외했다.

```sh
dir=spec/internal/evidence/x11-react-refresh-2026-12-28
python3 -I -S "$dir/verify.py"
xcrun swift "$dir/colors.swift"
node --test packages/cli/test/*.test.mjs packages/react/test/*.test.mjs packages/router/test/*.test.mjs
NODE_ENV=production node --test packages/react/test/*.test.mjs
```
