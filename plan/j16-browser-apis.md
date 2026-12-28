# J16 · 모바일의 추가 브라우저 전역 사용 진단

2026-12-28 · 30e08d272 · 0.1.0-draft

[세 프레임워크의 출석 기록](j18-frameworks.md) 18개 JS 바이트와 Vue runtime-core의 직접 코드를 조사한다. XMLHttpRequest, requestIdleCallback과 취소, navigator의 geolocation·mediaDevices·clipboard·share·canShare가 어느 출력에 나타나는지 확인한다. 식별자 등장은 호출이나 기능 요구의 증거와 구분한다.

- Chrome 159 루프백 문서와 전용 AVD·Simulator의 V8 세션에서는 typeof만 관찰한다. 위치나 장치 목록, 클립보드를 읽지 않으며 공유·권한 요청을 호출하지 않는다. Android 6개 APK의 권한 선언과 iOS 6개 앱의 사용 목적 키를 구분한다.
- 모바일의 구문 진단은 [기존 실행 환경 검사](../spec/api/host-diagnostics.md)에 연결한다. 경고의 API·원본 위치, 지역 변수와 타입, typeof, 고정된 속성과 선택 접근, 웹의 무경고를 비교한다. 동적 별칭과 문자열로 계산한 이름은 보장하지 않는다.
- 조사 결과를 현재 모바일 미제공과 후속 검토 사유로 남긴다. 브라우저에서 이름이 있는 것만으로 권한 허용이나 앱의 제공을 주장하지 않는다. 권한 요청과 기기별 승인 동작은 별도다.
