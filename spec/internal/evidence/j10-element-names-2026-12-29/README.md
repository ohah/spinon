# J10 · 일반 HTML 요소 이름과 생성 옵션

2026-12-29 · 0.1.0-draft · [이름과 옵션의 계약](../../0137-dom-collections.md#일반-요소의-이름과-생성-옵션) · [계획](../../../../plan/j10-element-names.md) · [입력](../../../../packages/cli/scripts/dom/localnames.js)

기존 일반 생성은 일부 ASCII 이름만 통과시키고 옵션을 읽지 않았다. [모형에서 처음 실패한 두 검사](before/tests.txt)를 확인한 뒤 이름의 첫 글자와 나머지 글자 검사를 바꾸고, 이름공간 생성과 옵션 변환·저장 가능 여부 검사를 공유했다. 두 메서드의 콜론 처리, 대소문자 처리, 기존 길이 초과 오류는 각각 유지했다.

## Android에서 추가로 발견한 차이

처음 Vite 앱의 [첫 탭](before/android-run1.png)은 [열거 가능 여부](before/android-run1.json)가 false였다. [Chrome 기준](before/chrome.json)은 true였다. JavaScript 클래스 메서드는 기본적으로 열거할 수 없다. 두 생성 함수를 같은 방식으로 프로토타입에 등록했다. 모형의 [서술자 검사](before/tests.txt)에서 차이를 재현했고 수정한 앱의 [첫 탭](vite/android-run1.png)과 [두 번째 탭](vite/android-run2.png)이 모두 일치했다.

## 재실행

[Chrome 159의 Vite 기준](vite/chrome.json)과 [Rspack 기준](rspack/chrome.json)은 구현 전 별도 표준 모드 문서에서 모은 21행과 일치했다. 한글과 영문자가 섞인 이름, 콜론이 든 이름, 옵션의 getter가 노드를 분리한 결과, 잘못된 수신자와 이름을 확인했다. [이름공간을 지정하는 생성](htmlns/vite/chrome.json)도 30행을 다시 비교했다. 웹과 Android 17 API 37 AVD, iOS 26.2 Simulator의 두 번들러에서 수정 후 앱 12개, 탭 24회, 화면 36개를 확인했다. 각 빌드의 입력 파일 3개는 길이와 SHA-256을 원본과 대조했다.

```sh
d=spec/internal/evidence/j10-element-names-2026-12-29
bun run test:js
node packages/cli/scripts/verify-dom.mjs "$d" localnames
node packages/cli/scripts/verify-dom.mjs "$d/htmlns" htmlns
```

[재검사](../x16-element-names-2026-12-29/README.md)는 처음 수집한 실패 기록과 수정 후 결과를 구분한다. 사용자 정의 요소 등록, 별도의 XML 문서, 실기기는 검증 범위 밖이다.
