# S08 · 누르는 동안 바뀐 링크

2026-12-31 KST · 0.1.0-draft · [계획](../../../../plan/s08-link-tap.md) · [웹 동작](../../../api/platform.md#웹-터치-중-버튼-교체) · [적합성 대조](../x16-link-tap-2026-12-31/README.md)

## 터치와 이동

macOS 26.5.1 arm64에서 Node 24.20.0과 Chrome 159.0.8154.113을 사용했다. [같은 문서 앱](../../../../packages/cli/scripts/guard/links/build.mjs)을 React·Vue·Svelte 각각 Vite와 Rspack으로 빌드했다. 각 조합에서 기본 설정과 webButtonTaps가 browser인 설정을 [변경 전](before/vite-react-default.json)과 [수정 후](after/vite-react-default.json)에 비교했다. 24개 앱에서 각각 12단계를 실행했다. 아래 값은 단계별 호출 증가량과 해시다. 여섯 조합에서 모두 같았다.

| 누른 뒤의 변화 | 458e38ca5 기본 | 변경 후 기본 | browser 두 실행 |
| --- | --- | --- | --- |
| 같은 버튼 | 1 | 1 | 1 |
| 같은 링크 | 1, #one | 1, #one | 1, #one |
| 버튼 → 링크 | 1, #two | 0 | 1, #two |
| 링크 → 다른 주소의 링크 | 1, #two | 0 | 1, #two |
| 링크 → 같은 주소의 새 링크 | 1, #one | 0 | 1, #one |
| 글자 → 링크 | 1, #two | 0 | 1, #two |
| 링크 → 버튼 | 0 | 0 | 1 |
| 링크의 href 변경 | 1, #changed | 0 | 1, #changed |
| 링크의 href 제거 | 1 | 0 | 1 |
| 자손만 교체 | 1, #one | 1, #one | 1, #one |
| 다른 링크를 표시한 뒤 취소 | 0 | 0 | 0 |
| 취소 뒤 정상 탭 | 1, #two | 1, #two | 1, #two |

- [수집기](../../../../packages/cli/scripts/guard/links/capture.mjs)가 새 프로필의 402×874 화면, 배율 1에서 CDP로 좌표 (201, 150)에 터치를 보냈다. 주소 조각은 매번 지웠다. before와 after에는 적중 요소 이름, href 속성, 처음 요소와의 동일성, 처음 자식과의 동일성이 있다. 각 이벤트는 종류, 포인터 번호, 포인터 종류, 신뢰 여부, 관찰한 요소, 기본 동작 취소 여부 순서다. 처리기에서 증가시킨 화면 숫자와 location.hash도 따로 읽었다.
- Chrome이 pointerup을 처음 누른 요소에 보낸 뒤 다른 요소로 click을 보내는 경우가 있었다. 기본 앱은 window 캡처에서 클릭을 취소한다. 그보다 먼저 설치한 관찰기에서는 취소된 이벤트도 보인다. 링크의 href를 없애면 변경 전에도 기본 이동은 없었으나 처리기는 실행됐다. 수정 후에는 이 호출도 막는다.
- [함수 시험](../../../../packages/platform/test/touch.test.mjs)은 변경 전 기존 8건 통과와 추가 3건 실패, 수정 후 11건 통과였다. 주소 해석 결과만 바뀐 경우와 다른 종류의 입력은 이 시험에서 분리했다. 실기기·다른 엔진·라우터의 비동기 완료나 OS가 표시한 프레임을 판정하지 않는다.

## 재검사

```sh
node packages/cli/scripts/guard/links/verify.mjs spec/internal/evidence/s08-link-tap-2026-12-31
```

[비교기](../../../../packages/cli/scripts/guard/links/verify.mjs)는 [수집 소스](sources.json)를 대조하고 변경 전의 [터치 모듈](../../../../packages/cli/scripts/guard/links/button-only.mjs.txt)을 임시 사본에만 복원한다. 24개 앱을 재빌드해 파일과 소스맵에 포함된 처리기의 지문을 확인하고 이벤트, 호출 횟수와 이동을 대조한다. 브라우저를 다시 실행하려면 수집기의 인자로 아직 없는 폴더 경로를 지정한다.

첫 예비 실행에서는 공통 비교 도구가 종료 시점에 프로세스 그룹의 소유권을 확인하지 못했다. 해당 임시 프로필의 부모만 종료하고 그룹이 사라진 뒤 프로필을 지웠다. 이 실행은 제외했다. 최종 수집기는 각 문서의 검사를 마칠 때 전용 Chrome에 먼저 종료를 요청한다. 두 차례의 12개 실행이 끝난 뒤 해당 프로세스와 프로필이 남지 않았고 별도 종료도 필요하지 않았다.
