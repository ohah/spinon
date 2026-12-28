# J06·J07 · 서버가 요청 조각을 먼저 받았는지 확인하기

2026-12-28 KST · 0.1.0-draft · [계획](../../../../plan/j07-http-send.md) · [사용 예](../../../api/network.md#요청을-나누어-보내기) · [전송 규칙](../../0130-http-send.md) · [앱 JS 해시](hashes.json)

[Vue 3.5.48 앱](../../../../packages/cli/scripts/send-input.js), [서버](../../../../packages/cli/scripts/upload-server.mjs), [검사기](../../../../packages/cli/scripts/check-network.mjs)를 사용했다. 이전 [수신 검사](../j07-receive-2026-12-28/README.md)에 요청 생성·이동·복제·잠금 13개를 더했다. localhost HTTP/1 서버의 주소는 매 실행 정해지는 포트와 127.0.0.1을 썼다.

| 빌드 | Chrome 159 | Android 37.1 ARM64 AVD | iPhone 17 Pro iOS 26.2 시뮬레이터 |
| --- | --- | --- | --- |
| Vite 8.3.1 | [98개](vite/web-result.json) | [121개](vite/android-result.json) · [복귀](vite/android-resume.json) | [121개](vite/ios-result.json) · [복귀](vite/ios-resume.json) |
| Rspack 2.2.7 | [98개](rspack/web-result.json) | [121개](rspack/android-result.json) · [복귀](rspack/android-resume.json) | [121개](rspack/ios-result.json) · [복귀](rspack/ios-resume.json) |

Chrome은 교차 출처의 사전 요청 OPTIONS만 전송한 뒤 TypeError로 거절했다. 모바일 네 실행은 모두 POST에 chunked를 사용했다. 각 result의 uploads에서 정상 전송은 서버가 4142를 확인한 뒤 별도의 GET에 답했다. 앱이 그 답을 받고 빈 조각과 CDEF를 공급했다. 서버가 414243444546을 받은 뒤 정상 종료했고 앱도 같은 값을 읽었다. 신호 취소·조기 응답·1 MiB 초과·문자열 조각 전송은 모두 4142에서 끊기고 서버에서 정상 종료가 관찰되지 않았다. 헤더를 먼저 돌려준 경우에는 소켓 종료를 확인했다. 기본 설정에서 모바일 fetch와 Android의 INTERNET 권한은 없었다.

[첫 Android 관찰](android-first.json)에서 검사기가 완료 117을 기대했으나 실제 121이었다. 거절을 확인하는 검사 네 개도 합계에 들어간다. 조기 응답 때 요청 객체에 close가 기록되지 않아 해당 경우에는 서버 측 연결 소켓의 close를 직접 기록했다. 계산과 관찰을 수정하고 처음부터 다시 실행했다.

[전송 검사 8개](native.txt)와 [JS 검사 26개](js.txt)에 중복 신호와 지연된 신호, 빈 조각 4,096개, 채널 소멸과 명시적 종료 구분을 포함했다. 실기기·공개 서버 TLS·운영 배포는 이 실행에서 확인하지 않았다. 전용 SPINON_SIM_DEVICE_SET과 idb 소켓을 사용한다.

```sh
node packages/cli/scripts/check-network.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" vite
node packages/cli/scripts/check-network.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" rspack
cargo test --locked -p spinon-runtime --lib --features network-host session::network
node --test spikes/js-compat/byob.test.mjs spikes/js-compat/live-bytes.test.mjs spikes/js-compat/task-errors.test.mjs spikes/js-compat/user-timing.test.mjs
```
