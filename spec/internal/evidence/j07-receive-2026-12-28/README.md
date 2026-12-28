# J06·J07 · 응답을 받는 동안 서버와 다시 통신하기

2026-12-28 KST · 0.1.0-draft · [비교 계획](../../../../plan/j07-http-receive.md) · [API](../../../api/network.md) · [내부 수신 계약](../../0129-http-receive.md) · [번들 SHA-256](hashes.json)

[Vue 3.5.48 앱 입력](../../../../packages/cli/scripts/receive-input.js)과 [서버](../../../../packages/cli/scripts/check-network.mjs)를 함께 실행했다. 서버는 AB를 보낸 뒤 확인 요청을 받기 전에는 CDEF를 보내지 않는다. 길이 6을 미리 알린 경우와 chunked 응답을 구분했다. 두 경우 모두 원본의 첫 읽기와 확인 요청이 끝난 후에만 나머지를 받았다. 복제본도 ABCDEF를 읽었다. 제한 시간이 지나서 연결을 끊은 경우는 없었다.

| 빌드 | Chrome 159 | Android 37.1 ARM64 AVD | iPhone 17 Pro iOS 26.2 시뮬레이터 |
| --- | --- | --- | --- |
| Vite 8.3.1 | [84개](vite/web-result.json) | [95개](vite/android-result.json) · [복귀](vite/android-resume.json) | [95개](vite/ios-result.json) · [복귀](vite/ios-resume.json) |
| Rspack 2.2.7 | [84개](rspack/web-result.json) | [95개](rspack/android-result.json) · [복귀](rspack/android-resume.json) | [95개](rspack/ios-result.json) · [복귀](rspack/ios-resume.json) |

[직전 비교](../j07-response-2026-12-28/README.md)에 17개와 모바일 2개를 더했다. 각 result의 requests에서 첫 전송 레코드의 releasedBy가 후속 요청 경로다. abort와 cancel은 서버의 closed도 확인했다. broken은 헤더와 첫 데이터를 앱이 받은 뒤 연결이 끊겨 다음 읽기가 실패했다. 모바일은 길이가 선언되지 않은 응답이 1 MiB를 넘으면 읽기를 거절했다. 각 JSON과 같은 이름에 화면을 보존했다. 기본 빌드에서는 모바일의 fetch와 Android의 INTERNET 권한이 없었다.

[소유 스레드와 전송 5개](native.txt)는 [Rust 검사](../../../../crates/spinon-runtime/src/session/network/tests.rs)로 확인했다. 두 요청의 조각을 각각 4,096번 게시해 두 건으로 합쳐지고 취소된 요청만 사라지는지 검사했다. [JS 검사 22개](js.txt)에는 [수신 연결 6개](../../../../spikes/js-compat/live-bytes.test.mjs)가 포함된다. 일부만 도착한 BYOB 대기의 잠금 해제, 재읽기, 정상·비정상 종료와 늦은 신호를 확인했다. 실기기·실서버 TLS와 요청의 점진적 전송은 확인하지 않았다.

전용 SPINON_SIM_DEVICE_SET과 idb 소켓, AVD를 사용한다.

```sh
node packages/cli/scripts/check-network.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" vite
node packages/cli/scripts/check-network.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" rspack
cargo test --locked -p spinon-runtime --lib --features network-host session::network
node --test spikes/js-compat/byob.test.mjs spikes/js-compat/live-bytes.test.mjs spikes/js-compat/task-errors.test.mjs spikes/js-compat/user-timing.test.mjs
```
