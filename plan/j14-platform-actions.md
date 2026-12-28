# J14 · 카메라 권한과 촉각 버튼

2026-12-28 · 0.1.0-draft · [플랫폼 상태](../spec/api/platform.md)

- 권한이 없는 기본 문서 앱에서 카메라 사용 설명과 Android 권한을 추가하지 않는다. 명시적인 카메라 사용 이유 또는 촉각 사용 설정을 읽고 해당 설정만 빌드에 반영한다. 서명 OTA 미리보기와 사전 빌드 개발 앱의 권한 확장을 거절한다.
- 사용자 입력으로 현재 표시한 활성 버튼을 눌렀을 때만 OS 작업을 요청한다. JS 함수만 호출하면 권한 창이 열리지 않아야 한다. 앱이 등록한 결과 수신자로 요청 결과를 전하고 종료와 중복 구독을 검사한다. 촬영이나 카메라 데이터 접근은 포함하지 않는다.
- Android는 [권한 요청과 거절](https://developer.android.com/training/permissions/requesting)과 [촉각 피드백](https://developer.android.com/develop/ui/views/haptics/haptic-feedback)을 기준으로 삼는다. iOS는 [권한 상태와 요청](https://developer.apple.com/documentation/avfoundation/requesting-authorization-to-capture-and-save-media), [용도 설명](https://developer.apple.com/documentation/bundleresources/information-property-list/nscamerausagedescription)과 [선택 피드백](https://developer.apple.com/documentation/uikit/uiselectionfeedbackgenerator)을 기준으로 한다.
- Node 24.20.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7, Chrome 159와 Android 37.1 ARM64 AVD, iOS 26.2 시뮬레이터를 사용한다. 웹은 지원하지 않음을 알리고 모바일은 촉각 요청 여부와 카메라 권한 거절을 화면에 표시한다. OS 확인창이 뜨면 전용 시험 앱과 거절 버튼만 대조해서 선택한다. 기기에서 권한이 이미 거절된 경우와 요청 자체가 불가능한 경우를 구분한다. 실기기의 진동 강도, 카메라 승인과 데이터, 웹의 브라우저별 권한 API는 판정하지 않는다.
