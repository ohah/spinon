# U10 · 이동한 화면의 제목과 접근성

2026-12-28 · 0.1.0-draft · [화면 이동 시나리오](../spec/0006-routing.md#적합성-시나리오)

첫 HTML 범위에서 본문 문단 하나를 앱의 화면 제목으로 명시한다. 앱은 전용 id spinon-screen-title을 붙인다. 웹에는 heading 역할과 단계 1을 함께 붙이고 앱이 브라우저 제목을 변경한다. 모바일은 [Android의 접근성 제목과 창 영역](https://developer.android.com/reference/android/view/View)과 [iOS 제목 속성](https://developer.apple.com/documentation/uikit/uiaccessibilitytraits/header), [화면 변경 알림](https://developer.apple.com/documentation/uikit/uiaccessibility/notification/screenchanged)을 사용한다. 앱의 모든 문단에 자동으로 역할을 주지 않는다.

- React 19.2.8 문서 앱, Vite 8.3.1과 Rspack 2.2.7에서 목록 → 상세 42 → 교체한 상세 43 → 목록을 비교한다. [기존 방문 기록 예제](../packages/cli/examples/history/App.jsx)의 처음 목록은 방문 키와 쿼리·해시가 복원된 경우만 표시된다.
- Chrome 159에서 문서 제목·접근성 제목·주소를 확인한다. Android 37.1 ARM64 AVD는 앱 밖의 검사 패키지가 OS의 heading과 paneTitle을 직접 조회한다. iPhone 17 Pro iOS 26.2 시뮬레이터에서 idb의 OS 접근성 요소와 역할을 검사한다. 공개된 조회값으로 제목 특성을 구별하지 못하면 별도 검사나 미검증 표시가 필요하다.
- 제목 누락·중복·빈 값은 지정 해제한다. 제목을 바꿔도 이전 제목과 뒤로 가기 대상이 살아 있으면 실패다. 기본 예제의 터치와 시스템 뒤로 가기, 제목 없는 앱을 다시 확인한다. 실제 TalkBack·VoiceOver 음성, 포커스 순서와 실기기 지원은 이 결과로 판단하지 않는다.
