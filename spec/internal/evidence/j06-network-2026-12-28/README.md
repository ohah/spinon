# J06 · 문서 앱의 HTTP 요청과 응답

2026-12-28 · [판정 기준](../../../../plan/j06-network-host.md) · [내부 계약](../../0123-network-host.md) · [JS API](../../../api/network.md) · [입력](../../../../packages/cli/scripts/network-input.js) · [서버와 실제 입력](../../../../packages/cli/scripts/check-network.mjs)

Chrome 159, Android API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 동일한 Vue 앱의 시작 버튼을 눌렀다. 각 JSON에 앱의 DOM 또는 OS 접근성 트리와 전용 서버의 요청 기록을 함께 남겼다. 같은 이름의 PNG가 화면 원본이다.

| 앱 | 웹 | Android | iOS | SHA-256 |
| --- | --- | --- | --- | --- |
| Vite 8.3.1 | [15개](vite/web-result.json) | [21개](vite/android-result.json) · [복귀](vite/android-resume.json) | [21개](vite/ios-result.json) · [복귀](vite/ios-resume.json) | [앱과 JS](vite/hashes.json) |
| Rspack 2.2.7 | [15개](rspack/web-result.json) | [21개](rspack/android-result.json) · [복귀](rspack/android-resume.json) | [21개](rspack/ios-result.json) · [복귀](rspack/ios-resume.json) | [앱과 JS](rspack/hashes.json) |

- 공통 검사는 GET과 주소 조각 제거, 응답 헤더의 읽기 전용 여부와 쿠키 비노출, 복제·재소비, HEAD, POST로 보낸 네 바이트와 echo, 404, 204, 리다이렉트 거절, 본문 절단, 전송 전·진행 중 취소 사유 및 후속 요청이다. 서버는 시작 전에 요청을 받지 않았다. 각 실행에서 대기 요청 한 건의 연결 종료를 확인했다.
- 모바일은 다른 출처와 PUT, Authorization, 1 MiB 초과 본문, 동시 요청 8건의 성공과 추가 한 건 거절을 검사했다. 허용하지 않은 경로와 두 번째 서버에는 요청이 없었다. 보류 버튼을 누르고 요청 직후 홈으로 나갔다. 1.5초 뒤 응답을 보내고 4.2초 뒤 앱으로 돌아왔다. 응답을 읽은 시각이 시작 뒤 3.6초 이상인 경우에만 복귀 성공을 표시했다. OS 자체의 프로세스 중단은 이 관찰로 분리할 수 없다. [큐 검사](../../../../crates/spinon-runtime/src/session/network/tests.rs)는 보류·취소·종료를 별도로 확인한다.
- Rspack으로 다시 만든 기본 [Android 앱](rspack/android-default.json)과 [iOS 앱](rspack/ios-default.json)은 fetch가 없었다. aapt로 [기본](rspack/android-default-permissions.json), [선택한 Android 앱](rspack/android-permissions.json)과 [Vite 앱](vite/android-permissions.json)의 권한을 대조했다.
- 처음에는 [HEAD의 body를 null로 예상한 검사](net1-web.json)가 Chrome에서 실패했다. HEAD와 204의 body를 별도로 읽어 Chrome에서는 ReadableStream, 모바일에서는 null임을 확인했다. text()는 모두 빈 문자열이다. 헤더 없이 끊은 요청은 Chrome에서 [GET](net2-web.json)과 [POST](net3-web.json) 모두 두 번 관찰됐다. 최종 검사는 Content-Length를 명시하고 첫 바이트 뒤에 끊어 본문 절단을 재현했다. 모바일은 fetch가 거절된다. 웹은 응답을 받은 뒤 읽는 단계에서도 실패할 수 있다.

```sh
node packages/cli/scripts/check-network.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" vite
node packages/cli/scripts/check-network.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" rspack
cargo test --locked -p spinon-runtime --features network-host --lib session::network::
node --test packages/cli/test/network.test.mjs
```

전용 가상 기기, SPINON_SIM_DEVICE_SET과 해당 기기의 idb 연결을 사용한다. 로컬 서버는 임시 포트 두 개만 쓰며 adb reverse의 기존 매핑을 덮어쓰지 않는다. Vite 원본은 설정을 생략한 앱의 대조를 추가하기 전에 수집했다. 서버는 로컬 HTTP로 한정했다. 운영 TLS 연결·인증서 오류, 실제 기기와 네트워크 전환 검증은 남아 있다.
