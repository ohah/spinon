# J05 주소와 쿼리 실행 근거

2026-12-27 · [내부 계약](../../0093-url.md) · [입력](../../../../spikes/js-compat/url.js) · [판정 코드](../../../../spikes/js-compat/run-session.mjs) · [해시](build.txt)

[Chrome 159](chrome.json)에서 같은 58행을 세 번 수집했다. [Node 24.20.0](node.json)과 대조하면 6행이 다르다. [Android API 37 에뮬레이터](android.txt)와 [iOS 26.2 시뮬레이터](ios.txt)의 ARM64 V8에서 각각 세 번 검사했다. 52행은 두 기준과 모두 일치했다. 나머지 행도 아래 기준으로 모든 필드를 비교했다. 실기기 검증은 포함하지 않는다.

| 0부터 센 행 | 관측과 판정 |
| --- | --- |
| 9 | 최초 모바일 파서의 file origin은 Node와 같은 null 문자열이었다. Chrome의 file://로 직렬화하도록 변경했다. |
| 16, 36, 37 | Chrome이 공백을 %20으로 바꾼 호스트를 받아들였다. 모바일은 [금지 문자 규칙](https://url.spec.whatwg.org/#forbidden-host-code-point)과 Node에 따라 생성에 실패하고 잘못된 hostname 대입 전 값을 보존한다. 이어진 href 대입 실패 뒤에도 기존 주소가 유지된다. |
| 39, 40 | Chrome이 search에 물음표 하나를 대입한 뒤 구분자를 없앴다. 모바일은 [빈 쿼리 대입 규칙](https://url.spec.whatwg.org/#dom-url-search)과 Node에 따라 href 끝의 물음표를 보존한다. |

따라서 Chrome 직접 일치는 53/58이다. [Rust 결과](rust.txt)는 주소 해석·쿼리·문자 변환과 관련 세션·호스트, FFI 라이브러리를 포함한다. 호스트 정책이나 URL 표준 전체의 적합성은 판정하지 않았다.
