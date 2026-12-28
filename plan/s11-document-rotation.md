# S11 · 문서 앱 회전과 백그라운드 복귀

2026-12-28 · 0.1.0-draft · [표면과 입력](../spec/0002-ui-tree-events.md) · [개발 문서 트리](../spec/internal/0113-document-inspect.md)

- Android는 [구성 변경](https://developer.android.com/guide/topics/resources/runtime-changes)과 [표면 콜백](https://developer.android.com/reference/android/view/SurfaceHolder.Callback), iOS는 [레이아웃 변경](https://developer.apple.com/documentation/uikit/uiview/layoutsubviews())과 [기기 방향 변경](https://developer.apple.com/documentation/xcuiautomation/xcuidevice/orientation)을 기준으로 한다. 사용자 저장소나 실제 기기를 사용하지 않는다.
- React 19.2.8의 CLI 개발 문서 앱을 전용 Android 17 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 실행한다. Vite 8.3.1, Rspack 2.2.7과 Node 24.20.0을 쓴다. OS 화면의 실제 좌표 입력 전후를 CLI inspect tree의 같은 앱·세대와 대조한다. 세로 → 가로 → Home → 앱 복귀 → 세로로 진행한다. Android에서 이전 회전 모드와 각도를 기록해 복원하고 iOS는 전용 시험 기기에서 XCTest로 회전한다.
- 화면이 바뀌어도 사용자 상태, 렌더러의 노드 ID, 앱 프로세스와 JS 초기화 시점의 식별값을 유지한다. 같은 화면에서 버튼 한 번마다 1씩 증가하며 다음 화면의 콜백도 한 번만 적용되어야 한다. 회전 후 실제 가로·세로 비율이 뒤집혀야 하고 버튼의 위치는 새 너비로 산출한다. 타이머와 프레임은 복귀 후 다시 전달되어야 한다.
- 고정 320×240의 SC-LIFE-001, 실제 디스플레이 시각과 장시간 누수 측정, 앱 프로세스 강제 종료 후 복구는 이 대조의 성공으로 처리하지 않는다. 이전 프레임 거절·파괴 순서와 실패 경로는 하위 런타임 검사와 별도 기록한다. 실패가 나면 화면·트리와 버전을 함께 남기고 같은 입력으로 재검증한다.

## 안전 영역과 반응형 카운터

2026-12-28 · S10·U09 · [화면 상태](../spec/api/platform.md) · [CSS](../spec/0008-css-compatibility.md)

- 세로와 가로에서 JS로 받은 안전 영역 네 변을 각 화면에 표시한다. 전체 화면에서 좌우·상하 여백을 뺀 크기는 제출한 뷰포트와 일치해야 한다. Android 출력은 물리 픽셀, iOS의 앱 좌표는 포인트다. 각 축에 배율을 적용한 뒤 허용 오차는 물리 픽셀 2 미만이다. 화면 전체 기준 버튼의 중심 좌표도 안전 영역과 제출한 상자로 재계산한다.
- 첫 화면의 버튼은 파란색 #244fca, 높이 48 CSS px, 너비는 양옆 24 CSS px를 뺀 값이다. CSS 뷰포트의 최소 너비 600px에서 녹색 #057a42, 높이 56px로 바뀐다. OS의 회전이나 복귀 자체가 입력을 만들면 실패한다. 가로에서 세로로 돌아오면 원래 색과 크기를 복원한다. 웹은 같은 카운터를 Chrome 159에서 실행해 너비 599, 600과 다시 599에서 색·높이·너비를 대조한다. 반올림한 RGBA8 값은 정확히 일치해야 한다. CSS 크기의 허용 차는 웹 0.01px, 모바일은 물리 2px 미만이다.
- iOS는 별도 XCTest에서 현재 앱의 접근성 버튼과 상태를 읽고 창 안의 중앙 좌표를 탭한다. 회전 도구가 끝난 뒤 idb가 빈 접근성 목록을 반환한 경우와 회전 좌표 실패는 각각 보존한다. 기기 식별자와 세션 접속 정보는 수집물에서 제외한다. 자동 회전 설정, 안전 영역과 배율을 바꾸는 다중 창, 색상 선호 변경이나 임의 CSS 지원은 판정하지 않는다.
