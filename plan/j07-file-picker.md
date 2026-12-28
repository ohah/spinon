# J07 · 사용자가 선택한 파일 한 개 읽기

2026-12-28 · 0.1.0-draft · [메모리 본문](j07-body-budget.md) · [버튼 입력](j14-platform-actions.md)

- 웹은 [파일 입력](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/file), Android는 [시스템 문서 선택](https://developer.android.com/training/data-storage/shared/documents-files)과 [데이터 읽기](https://developer.android.com/reference/android/content/ContentResolver#openInputStream(android.net.Uri)), iOS는 [문서 열기](https://developer.apple.com/documentation/uikit/uidocumentpickerviewcontroller/init%28foropeningcontenttypes%3Aascopy%3A%29)와 [결과 위임](https://developer.apple.com/documentation/uikit/uidocumentpickerdelegate)을 기준으로 한다.
- 문서 앱에서 명시적으로 선택한 파일 버튼만 OS 창을 연다. 렌더 큐는 활성 버튼을 확인하고 OS UI 스레드는 선택 요청을 담당한다. 파일 읽기와 크기 검사는 백그라운드에서 하고 최대 256 KiB를 넘으면 거절한다. URI와 파일 경로, 영구 권한을 JS에 노출하지 않는다. 파일명과 불변 바이트만 File로 복사한다. 경로 지정 함수, 전체 저장소 권한과 미리보기 앱의 권한 추가는 제공하지 않는다.
- Node 24.20.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7, Chrome 159와 전용 Android 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator를 사용한다. 합성한 시험 파일만 선택한다. 취소, 한도 초과와 성공을 구분하고 선택한 바이트의 길이와 내용, 다시 시도, 구독 해제, File과 FormData 왕복을 대조한다. 웹의 자동 파일 입력을 실제 데스크톱 OS 선택창의 조작으로 세지 않는다.
- 지연되는 외부 제공자, 전체 메모리 상한, 화면 종료 뒤 보장과 실기기는 판정하지 않는다. 전용 시험 기기에서 파일이 보이지 않거나 OS가 접근을 제한하면 실제 실행하지 못한 경로로 기록한다.
