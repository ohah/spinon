# C20 · U06 · 한 줄 편집기의 포커스와 CSS

0.1.0-draft · [비교 계획](../../../../plan/c20-editor-state.md) · [편집기와 스타일](../../0109-document-controls.md#포커스에-따른-스타일) · [재현 결과](../x16-editor-state-2026-12-30/README.md)

## 비교 조건

2026-12-30에 React·Vue·Svelte 각각을 Vite와 Rspack으로 빌드했다. [수집기](../../../../packages/cli/scripts/editor-state/collect.mjs)로 Chrome 159, Android 17 ARM64 AVD, iOS 26.2 ARM64 Simulator에서 18개 앱을 실행했다. 비교를 위해 변경 전 4e52c60bf의 React와 Vite로 만든 [Android](before-react-vite-android/build.json)와 [iOS](before-react-vite-ios/build.json)도 실행했다. [앱 산출물](payload.json)에서 모바일 14개의 출처를 확인한다. 같은 구성의 변경 전후에는 JS와 소스 맵, HTML이 동일하고 네이티브 실행 코드가 다르다.

| 순서 | 입력 | 첫째와 둘째 표시 | 조상 표시 |
| --- | --- | --- | --- |
| ready | 진입 | 회색 | 회색 |
| first | A 누름 | 녹색 | 노랑 |
| same | A 다시 누름 | 녹색 | 노랑 |
| edit | A에 7을 입력해 a7로 변경 | 녹색 | 노랑 |
| second | 읽기 전용 B 누름 | 청록 | 노랑 |
| back | A로 돌아감 | 녹색 | 노랑 |
| leave | 바깥 누름 | 회색 | 회색 |

[앱의 이벤트 기록](../../../../packages/cli/scripts/editor-state/trace.js)은 마지막 이탈까지 메모리에만 쌓는다. 문자 편집 시 제어 값을 갱신한다. [CSS](../../../../packages/cli/scripts/editor-state/App.css)가 형제 두 곳과 공통 조상 안의 한 곳을 바꾸는지 화면에서 따로 확인한다. 각 표시의 오른쪽에서 글자가 없는 아홉 점을 읽었다. Android는 픽셀, iOS는 포인트 단위의 상자를 각 화면에 맞춰 대조했다. 140장의 3,780점 모두 각 버전의 예상값에 일치했다.

## 결과

- 변경 전 [A 진입](before-react-vite-android/first.png)과 [B 이동](before-react-vite-ios/second.png)에서 세 표시가 모두 회색이었다. [마지막 기록](before-react-vite-android/leave.json)에서 앱 처리기 호출 6회와 편집 1회가 있었고 상태 검사가 12번 어긋났다.
- 변경 후 [웹](react-vite-web/first.png), [Android](react-vite-android/first.png), [iOS](react-vite-ios/first.png) 모두 A에서 녹색 두 곳과 노란색 한 곳이 나타났다. [B 이동](react-vite-ios/second.png)에서 두 곳이 청록으로 바뀌고 조상은 노란색을 유지했다. [최종 이탈](react-vite-android/leave.png)에서 셋 모두 회색으로 돌아갔다.
- [마지막 기록](react-vite-android/leave.json)의 문서 캡처 이벤트 12개에서 `:focus`와 `:focus-visible`은 각각 `AA--BB--AA--`였다. 공통 조상의 `:focus-within`은 `YYYYYYYYYYnn`이었다. 앱 처리기 호출 6회, 편집 1회, 불일치 0회였다. 전파가 끝난 뒤 기록하므로 React의 마지막 버블 처리기도 포함한다.
- [검증기](../../../../packages/cli/scripts/editor-state/verify.mjs)는 앱 구성, 입력 값과 대상, 기록 순서, 화면 위치와 색을 확인한다. 저장소 루트에서 다음 명령으로 다시 검사한다.

```sh
node packages/cli/scripts/editor-state/verify.mjs spec/internal/evidence/c20-editor-state-2026-12-30
```

이 결과는 한 줄 텍스트 편집기에 한정한다. 실기기, 키보드 순회 순서, 다른 컨트롤의 포커스 정책과 화면 전체의 픽셀 일치는 판정하지 않았다.
