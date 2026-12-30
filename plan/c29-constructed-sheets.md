# C29 · 생성 시트의 교체와 문서 적용

2026-12-31 · 0.1.0-draft · [연결과 편집](../spec/internal/0161-stylesheet-list.md)

## 사전 비교

macOS arm64의 표준 모드 Chrome 159에서 아래 입력을 두 번씩 실행했다. 기존 4a3110577의 Android 17 ARM64 AVD와 iOS 26.2 Simulator에서는 [문서](../tools/css-reference/cssom-sheets/constructed.js) 첫 행의 생성 제공이 거짓이고 [앱](../packages/cli/scripts/dom/constructed.js)은 생성 시트 누락으로 중단돼야 한다.

- 생성·교체 23행에서 생성한 CSSStyleSheet에는 소유 노드가 없다. 같은 CSS를 다시 넣어도 목록 객체만 유지되고 이전 규칙은 시트에서 분리된다. 이전 자식의 부모 관계는 그대로다. import는 가져오지 않는다. 요소의 시트를 교체하면 NotAllowedError다. replace는 반환 직후 새 규칙을 읽을 수 있고 성공하면 같은 시트로 이행한다. 변환과 호출 오류는 거부된 Promise로 전달한다.
- [문서 목록](../tools/css-reference/cssom-sheets/adoption.js) 28행에서 document.adoptedStyleSheets는 배열이며 새 목록을 대입해도 같은 참조다. 셋 반복, 중복과 재정렬, 마지막 삭제, 중간 삭제 거절과 인덱스의 건너뛰기를 검사한다. 원소 타입이 잘못되면 원래 배열이 유지된다. 올바른 원소 뒤에 요소의 시트가 있으면 앞의 원소만 적용하고 NotAllowedError가 발생한다.
- [매체 목록](../tools/css-reference/cssom-sheets/media.js) 17행에서 생성 옵션을 읽는 순서와 목록 복사, mediaText의 변환, 잘못된 구문, 중복의 삭제, CSSMediaRule 조건과의 동기화를 검사한다.
- 앱 31행은 배율 1, 2.625, 3의 브라우저 기준과 두 번들러로 만든 웹·Android·iOS 앱을 대조한다. 128px에서 뒤에 추가한 시트와 순서에 따라 88px, 61px, 88px, 61px이다. 중복 정지, 선언 교체, 클래스 변경, 자식 수정, 복귀와 제거에서 88px, 81px, 77px, 71px, 64px, 77px, 77px, 61px, 128px이다. 인쇄 조건에서는 128px, 화면 조건에서는 54px, 비우면 128px이다. 기존 style 요소의 원문과 목록 길이도 확인한다.

## 검토할 실패 경로

문서에 연결하기 전에는 생성 시트의 편집이 화면에 영향을 주지 않아야 한다. 연결한 시트의 중복은 순서대로 반영하고 시트마다 독립된 파싱 문맥을 유지한다. 일반 노드를 추가하지 않으며 후보의 용량과 문서 변경 수락을 확인하기 전에는 기존 규칙을 떼지 않는다. 요청 길이와 변환 중 재진입, 잘못된 호출자, 문서 수집 중 문자열 사용량과 스냅샷 격리도 검사한다. 실기기 비용과 Shadow DOM은 별도로 확인해야 한다.
