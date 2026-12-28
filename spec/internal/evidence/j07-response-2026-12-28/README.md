# J07 · 앱이 생산한 응답 스트림

2026-12-28 KST · 0.1.0-draft · [비교 계획](../../../../plan/j07-response-stream.md) · [응답 수명](../../0128-response-stream.md) · [입력](../../../../packages/cli/scripts/response-input.js) · [번들과 실행기 SHA-256](hashes.json)

[실행기](../../../../packages/cli/scripts/check-network.mjs)가 Vue 3.5.48 문서 앱을 빌드하고 시작 버튼을 눌러 확인한 값이다. [이전 전송과 BYOB 검사](../j07-byob-2026-12-28/README.md)에 웹 26개, 모바일 28개를 추가했다. 원본과 나중에 도착하는 조각을 직접 읽고 UTF-8과 JSON, 폼, 일괄 읽기, 복제, 취소를 확인했다. 모바일에서는 한도 1 MiB 성공과 1바이트 초과 거절도 확인했다.

| 빌드 | Chrome 159 | Android 37.1 ARM64 AVD | iPhone 17 Pro iOS 26.2 시뮬레이터 |
| --- | --- | --- | --- |
| Vite 8.3.1 | [67개](vite/web-result.json) | [76개](vite/android-result.json) · [복귀](vite/android-resume.json) | [76개](vite/ios-result.json) · [복귀](vite/ios-resume.json) |
| Rspack 2.2.7 | [67개](rspack/web-result.json) | [76개](rspack/android-result.json) · [복귀](rspack/android-resume.json) | [76개](rspack/ios-result.json) · [복귀](rspack/ios-resume.json) |

전용 AVD와 SPINON_SIM_DEVICE_SET, idb를 사용했다. 각 빌드의 result에는 화면 트리와 로컬 서버 요청이 있으며 PNG는 같은 이름으로 저장했다. 기본 빌드에서 모바일의 fetch가 없고 Android에는 INTERNET 권한이 없었다. 실제 파일 접근, HTTP 수신 도중의 읽기와 실기기는 검증하지 않았다.

```sh
node packages/cli/scripts/check-network.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" vite
node packages/cli/scripts/check-network.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" rspack
node --test spikes/js-compat/byob.test.mjs
```

[별도 입력](difference.js)으로 [Chrome](chrome.json)과 [Node 24.20.0](node.json)의 차이를 확인했다. 모바일은 Chrome처럼 복제본의 바이트를 분리한다. 생산자가 던진 사유를 읽기 실패에 그대로 쓰는 동작은 Node와 같다.

처음 두 빌드의 앱 검사는 통과했으나 [Android 세션의 기존 입력 29번](android-before.txt)에서 경계가 지정되지 않은 multipart 응답의 bodyUsed가 true로 바뀌었다. 경계를 먼저 검사하도록 수정했다. 본문 스트림과 메모리 양쪽에 [회귀 검사](../../../../spikes/js-compat/byob.test.mjs)를 추가하고 [11개](tests.txt)와 [Android](android-session.txt), [iOS](ios-session.txt) 세션을 재실행했다. 세션 출력 중 복사 경로와 전송 로그를 생략했다. 표에는 수정 뒤 다시 빌드한 앱의 결과만 포함했다.
