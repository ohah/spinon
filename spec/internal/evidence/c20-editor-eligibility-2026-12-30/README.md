# C20 · U06 · 편집 가능 여부와 안내 문구

0.1.0-draft · [구현 전 비교](../../../../plan/c20-editor-eligibility.md) · [사용 예](../../../api/html-observations.md#편집-가능-여부와-안내-문구) · [재현과 엄격 판정](../x16-editor-eligibility-2026-12-30/README.md)

## 비교 조건

2026-12-30에 [Chrome 단독 검사](../../../../packages/cli/scripts/editor-eligibility/oracle.mjs)로 [44가지 상태](chrome.json)를 기록했다. 각 행은 이름 뒤에 `:read-only`, `:read-write`, `:placeholder-shown`, `:enabled`, `:disabled` 순으로 일치하면 1을 담는다. 상태를 바꾸는 순서와 입력 종류, 비활성 조상, 편집 가능한 영역은 수집기에서 확인할 수 있다. 구현 전 관찰과 같은 결과를 다시 얻었다.

[앱 검사](../../../../packages/cli/scripts/editor-eligibility/collect.mjs)는 React·Vue·Svelte에 Vite와 Rspack을 각각 사용했다. Chrome 159, Android 17 ARM64 AVD, iOS 26.2 ARM64 Simulator에서 새 프로덕션 앱 18개를 실행했다. 비교군은 d5e14e424의 [Android](before-react-vite-android/build.json)와 [iOS](before-react-vite-ios/build.json)에서 같은 React·Vite 앱을 사용했다. [모바일 산출물](payload.json)에서 JS와 맵, HTML, 편집기와 실행 파일의 해시를 대조한다.

## 화면과 조회

[앱의 기록](../../../../packages/cli/scripts/editor-eligibility/trace.js)은 숫자 7을 입력한 처리기에서 앱이 새 값을 쓰기 전에 시작한다. 그 뒤 매번 Next를 눌렀을 때 전환 직전의 상태를 읽는다. 첫 조회의 정적 목록을 보존하고 matches와 closest, 문서·요소 검색을 대조한다. 마지막 단계에서만 누적 결과를 화면에 쓴다. W는 편집 가능, R은 읽기 전용, H는 안내 문구 표시, 대시는 미표시다.

| 단계 | 값과 설정 | 편집 가능 여부 | 안내 문구 | 사용 가능 여부 |
| --- | --- | --- | --- | --- |
| ready | 빈 값, Hint | 녹색 | 노랑 | 녹색 |
| edit | 7 입력 | 녹색 | 회색 | 녹색 |
| locked | 빈 값, 읽기 전용 | 청록 | 노랑 | 녹색 |
| disabled | 빈 값, 비활성 | 청록 | 노랑 | 주황 |
| both | B, 읽기 전용이며 비활성 | 청록 | 회색 | 주황 |
| absent | 빈 값, placeholder 제거 | 녹색 | 회색 | 녹색 |
| restored | 빈 값, Hint 복원 | 녹색 | 노랑 | 녹색 |
| done | 같은 상태에서 기록 표시 | 녹색 | 노랑 | 녹색 |

- 변경 전 두 모바일은 [읽기 전용](before-react-vite-android/locked.png)과 [비활성](before-react-vite-ios/disabled.png)에서 앞 두 표시가 모두 회색이었다. 이전부터 지원한 사용 가능 여부만 바뀌었다. [마지막 기록](before-react-vite-android/done.json)의 일곱 번 조회에서 모두 두 검사가 어긋났다.
- 변경 후 [Chrome](react-vite-web/done.json), [Android](react-vite-android/done.json), [iOS](react-vite-ios/done.json)에서 `W-W-RHRHR-W-WH`가 일치했다. 첫 W 뒤의 대시는 편집 중에 새 값을 읽었다는 뜻이다. [읽기 전용](react-vite-android/locked.png)과 [비활성](react-vite-ios/disabled.png)의 앞 두 표시는 같고 마지막 색이 다르다. [두 속성을 동시에 적용](react-vite-android/both.png)하고 B를 넣었을 때 안내 문구가 사라진다.
- [검증기](../../../../packages/cli/scripts/editor-eligibility/verify.mjs)는 모바일에서 값이 비면 안내 문구가 접근성 트리의 값 자리에 나타나는 것을 구별한다. 웹의 실제 값, 두 모바일의 접근성 정보, 버튼, Android의 포커스와 세 상자를 대조한다. 160장의 상자마다 글자가 없는 아홉 점씩 총 4,320점에서 각 버전의 예상색을 확인한다.

저장소 루트에서 다음 명령으로 다시 검사한다.

```sh
node packages/cli/scripts/editor-eligibility/oracle.mjs
node packages/cli/scripts/editor-eligibility/verify.mjs spec/internal/evidence/c20-editor-eligibility-2026-12-30
```

모바일 앱의 검증 범위는 한 줄 텍스트 입력이다. 다른 종류의 컨트롤과 편집 가능 HTML의 브라우저 관찰을 모바일 실행 결과로 확대하지 않는다. 실기기, 안내 문구의 글꼴과 색, 전체 화면의 픽셀 일치는 확인하지 않았다.
