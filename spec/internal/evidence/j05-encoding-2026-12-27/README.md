# J05 문자 변환 실행 근거

2026-12-27 · [내부 계약](../../0092-text-encoding.md) · [입력](../../../../spikes/js-compat/encoding.js) · [실행 방법](../../../../spikes/js-compat/README.md) · [해시](build.txt)

[Chrome 159](chrome.json)에서 세 번 추출한 131행이 바이트 단위로 같았다. [iOS 26.2 시뮬레이터](ios.txt)와 [Android API 37 에뮬레이터](android.txt)의 ARM64 V8 세션에서 각각 세 번 같은 입력을 평가했다. run-session.mjs는 각 행의 값과 순서를 대조하고 첫 차이에서 실패한다. 모두 codec=match였다. 12,000개 디코더를 생성하는 동안 유지한 분할 입력도 복원했다. 수거 시점이나 할당량은 측정하지 않았다.

[Rust 테스트](rust.txt)는 문자 변환 두 건과 관련 세션·호스트 테스트, FFI 라이브러리를 포함한다. 실기기·제품 배포 검증은 포함하지 않는다.
