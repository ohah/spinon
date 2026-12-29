# S08 · 버튼 교체 도중의 입력과 제출

2026-12-29 · 0.1.0-draft · [비교 기준](../../../../plan/s08-replaced-frame.md) · [제어 순번과 장면](../../0144-button-click.md) · [이전 연속 탭 검사](../s08-tap-frames-2026-12-29/README.md)

## 실행 조건

macOS ARM64, Node 24.20.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7을 사용했다. Android 17 API 37.1 ARM64 AVD와 iOS 26.2 iPhone 17 Pro Simulator에서 [같은 버튼 앱](../../../../packages/cli/scripts/burst/replace/App.jsx)을 각각 두 번 새로 시작했다. 기본 스케줄러와 개발용 표면 제출 검사를 사용했다. 앱 8개에서 단계별로 접근성 이름, 버튼의 위치, JS 호출 수, 조사 트리와 같은 프로세스의 UI 계수·표면 제출 자료, 화면 36장을 보관했다.

| 입력 | Android | iOS |
|---|---|---|
| 누르는 동안 교체 | [Vite](android/replace-vite/run.json) · [Rspack](android/replace-rspack/run.json) | [Vite](ios/replace-vite/run.json) · [Rspack](ios/replace-rspack/run.json) |
| 이동한 뒤 다시 누름 | [Vite](android/pan-vite/run.json) · [Rspack](android/pan-rspack/run.json) | [Vite](ios/pan-vite/run.json) · [Rspack](ios/pan-rspack/run.json) |

## 첫 버튼과 새 버튼

1. 첫 탭은 첫 장면의 버튼을 골랐다. 호출 수는 1과 0으로 바뀌고 두 번째 프레임이 제출됐다. 타이머가 230ms 뒤 새 키를 쓰도록 요청했다. 실제 교체 후 세 번째 프레임의 버튼은 위치가 같고 노드 번호가 달랐다.
2. 교체 실험에서는 첫 탭 직후 같은 자리를 180ms 누르도록 요청했다. 네 실행 모두 두 번째 입력이 UI에서 처리됐고 시작 시 컨트롤 순번 2와 전달 직전 순번 3의 재검사가 실패했다. 이때까지 표면 제출은 3회다. 선택과 호출은 첫 버튼 한 건만 남았다. 별도 이동 실험에서는 이동한 뒤 떼는 동작이 버튼을 선택하지 않았다. 그 뒤 새로 누른 첫 탭만 호출됐다.
3. 새 버튼을 다시 누르면 실제로 선택한 노드가 새 ID이고 호출 수는 1과 1이 됐다. 네 번째 프레임에서 핸들러를 지웠다. 마지막 탭에서도 같은 버튼을 선택하고 다섯 번째 프레임을 제출했으나 JS 호출 수와 문서·렌더 버전은 바뀌지 않았다.

제출은 앱당 5회, 버튼 선택은 3회, JS 핸들러는 2회였다. 이동한 뒤의 컨트롤 순번은 이동량과 환경에 따라 달라질 수 있다. 재검사 실패만으로 거절의 세부 원인을 판정하지 않는다. iOS의 강제 취소·중복 종료, 모든 포인터 경로, 실기기와 OS의 표시 완료는 별도다. 웹 기본 동작의 [교체 중 클릭 차이](../s08-touch-2026-12-28/README.md)도 그대로다.

## 재검사

[비교기](../../../../packages/cli/scripts/burst/replace/verify.mjs)가 단계별 PNG 해시와 누적 기록을 대조한다. 순번·대상·문서·카운터와 중복 기각 등을 바꾼 84건을 거절했다. [C++ 모의 검사](../../../../packages/cli/test/fixtures/tap-frames.cc)의 29개 결과에는 기각 8회와 제출 16회 한도 초과, 쓰기 실패와 다음 제출 뒤의 기록 보존이 포함된다. Clang의 주소 및 정의되지 않은 동작 검사도 통과했다.

```sh
node --test packages/cli/test/tap-frames.test.mjs
node packages/cli/scripts/burst/replace/verify.mjs spec/internal/evidence/s08-replaced-frame-2026-12-29
```

새로 실행할 때 [수집기](../../../../packages/cli/scripts/burst/pressure.mjs)에 빈 출력 경로, 전용 가상 기기 식별자, 번들러와 replace 또는 pan을 전달한다. iOS는 마지막에 해당 시뮬레이터의 idb 소켓도 지정한다.
