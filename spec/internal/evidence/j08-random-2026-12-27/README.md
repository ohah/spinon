# J08 플랫폼 난수 실행 근거

2026-12-27 · [내부 계약](../../0096-platform-random.md) · [공통 입력](../../../../spikes/js-compat/crypto.js) · [해시](build.txt) · [실행 파일의 플랫폼 심볼](imports.txt)

로컬 루프백의 보안 컨텍스트를 확인한 [Chrome 159](chrome.json), [Android API 37 에뮬레이터](android.txt), [iOS 26.2 시뮬레이터](ios.txt)에서 각 세 번, 19개 관측을 대조했다. 정수형 뷰 아홉 종류, 범위 밖 보존, 65,536바이트 경계, 실패한 쓰기 보존, 잘못된 수신자를 포함한다. 실행당 UUID 256개의 형식과 표본 내 중복 여부를 확인했다. 원본 난수와 UUID는 보관하지 않았다.

Android NDK 27.1.12297006과 iPhoneSimulator 26.2 SDK의 선언 및 두 실행 파일의 arc4random_buf 참조를 확인했다. 표본 결과는 난수의 보안성이나 실기기 동작을 입증하지 않는다.
