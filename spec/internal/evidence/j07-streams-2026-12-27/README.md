# J07 기본 읽기 스트림 실행 근거

2026-12-27 · [내부 계약](../../0098-readable-streams.md) · [공통 JS](../../../../spikes/js-compat/streams.js) · [해시](build.txt)

[Chrome 159](chrome.json)에서 수집한 20개 관측이 세 번 같았다. [Android API 37 에뮬레이터](android.txt)와 [iOS 26.2 시뮬레이터](ios.txt)의 ARM64 세션에서도 각각 세 번 일치했다. 262,161바이트를 순서대로 읽고 반환된 청크를 수정해도 다시 읽은 원본은 보존됐다. 대기 중 releaseLock, 생산자 예외, 취소, 동시 읽기와 비동기 반복 종료를 검사했다.

[앱의 전환 검사](../../../../spikes/js-compat/lifecycle/body-lifecycle.inc)는 보류 중 읽기 잠금과 디코더 중간 상태를 만들고 복귀 때 분할 한글·폼 파일·취소 사유·독자 잠금 해제를 검사한다. 최초 Android 시험 중 [프레임 시각 중복](../j04-repeat-2026-12-27/README.md)이 관측됐다. 수정 후 [Android 시험 앱](android-app.txt)과 [iOS 시험 앱](ios-app.txt)에서 각각 세 번 앱을 새로 띄웠다. 프로세스마다 백그라운드와 복귀를 세 차례 반복했다. body-ok는 복귀 뒤 본문 검사 통과를 나타낸다. 실기기 및 네트워크 스트리밍 검증은 남아 있다.
