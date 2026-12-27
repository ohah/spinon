# J06 로컬 요청·응답 실행 근거

2026-12-27 · [내부 계약](../../0095-fetch-objects.md) · [공통 JS](../../../../spikes/js-compat/fetch.js) · [빌드와 관측 해시](build.txt)

[Chrome 159의 56개 관측](chrome.json)을 세 번 수집했다. [Android API 37 에뮬레이터](android.txt)와 [iOS 26.2 시뮬레이터](ios.txt)의 ARM64 V8 세션에서 각각 세 번 실행했고 모든 행과 순서가 같았다. 마지막 행은 앱이 교체한 반복자를 복제 과정에서 실행해 [두 플랫폼에서 처음 실패](before.txt)했다. 내부 저장값과 변경 제한을 복사하도록 수정한 뒤 원본과 같은 값이 관측됐다.

[Rust 테스트](rust.txt)는 기존 세션 및 FFI 회귀 검사다. JS 헤더·본문은 별도의 실제 V8 실행에서 검사했다. 모바일 로그의 transport=absent는 요청·응답 객체만 설치된 상태를 뜻한다. 네트워크 전송이나 실기기 근거는 없다.
