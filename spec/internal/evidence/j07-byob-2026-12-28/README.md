# J07 · HTTP 폼과 BYOB 읽기

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/j07-byob.md) · [계약](../../0126-byob.md) · [공통 입력](../../../../packages/cli/scripts/byob-input.js) · [앱과 시험 서버](../../../../packages/cli/scripts/check-network.mjs)

Vue 3.5.48의 프로덕션 앱에서 시작을 누르고 완료 문구를 확인했다. 아래 JSON은 실제 트리와 독립 HTTP 서버가 관찰한 요청·취소를 담는다. 같은 이름의 PNG에 각 화면을 보존했다.

| 빌드 | Chrome 159 | Android 37.1 ARM64 AVD | iOS 26.2 iPhone 17 Pro Simulator |
| --- | --- | --- | --- |
| Vite 8.3.1 | [41개](vite/web-result.json) | [48개](vite/android-result.json) · [복귀](vite/android-resume.json) | [48개](vite/ios-result.json) · [복귀](vite/ios-resume.json) |
| Rspack 2.2.7 | [41개](rspack/web-result.json) | [48개](rspack/android-result.json) · [복귀](rspack/android-resume.json) | [48개](rspack/ios-result.json) · [복귀](rspack/ios-resume.json) |

- 기존 [J06 전송 비교](../j06-network-2026-12-28/README.md) 15개와 모바일 21개에 각각 26개와 27개를 추가했다. 잠긴 본문과 잘못된 최소 길이, 부분 뷰 앞뒤 값, 분리한 버퍼, 독자 전환과 종료, 정렬 실패, 취소와 폼 해석을 확인했다.
- [처음 실패한 화면의 트리](initial-web-failure.json)는 28번 확인까지 진행했다. Uint16Array에 4개를 요청했을 때 남아 있는 2개와 완료 표시를 동시에 반환하는 상황이었다. File, Blob, Response에서 Chrome의 결과를 각각 확인해 구현과 기대값을 수정했다.
- HTTP 서버는 전송받은 multipart를 Node 24.20.0의 Response로 해석했다. tag 값 하나·둘의 순서와 테스트.bin의 application/octet-stream, 네 바이트 00 01 7f ff를 확인했다. 원본을 그대로 돌려주면 앱도 같은 폼·파일을 읽었다. Blob으로 보낸 네 바이트도 응답의 DataView로 대조했다. 모바일에서 1,048,577바이트 요청은 서버에 도달하지 않았다.
- 두 앱에서 홈 복귀 시 응답을 확인했다. 출처 설정을 지운 기본 빌드도 [Vite Android](vite/android-default.json), [Vite iOS](vite/ios-default.json), [Rspack Android](rspack/android-default.json), [Rspack iOS](rspack/ios-default.json)에서 전송을 노출하지 않았다.
- [별도 단위 검사](../../../../spikes/js-compat/byob.test.mjs) [4개](byob-tests.txt)로 196,623바이트 교차 읽기, 동시 요청, 해제 중 재진입, 가짜 뷰와 정렬 실패를 확인했다. [세션 실행 파일](runner-sha256.txt)에서 기존 [Android](android-session.txt), [iOS](ios-session.txt) 기본 독자·폼·바이너리 검사를 다시 실행했다. Android 기록에서는 임시 경로별 전송 로그를 생략했다. [웹의 실행 순서](web-session.txt)는 별도 세션 검사의 결과다.

```sh
node --test spikes/js-compat/byob.test.mjs
node packages/cli/scripts/check-network.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" vite
node packages/cli/scripts/check-network.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" rspack
bash spikes/js-compat/build-engine.sh "$OUT/bin" "$CARGO_TARGET_DIR"
node spikes/js-compat/run-session.mjs web
node spikes/js-compat/run-session.mjs android "$OUT/bin" "$AVD"
node spikes/js-compat/run-session.mjs ios "$OUT/bin" "$SIMULATOR"
```

전용 기기, SPINON_SIM_DEVICE_SET, 해당 기기의 idb, [세션 전용 기본 빌드](../j13-signed-2026-12-28/README.md#재현)와 JS 검사기의 고정 의존성을 사용한다. 로컬 HTTP에서 비교했다. 실기기, 원격 TLS, 응답을 모두 받기 전의 조각별 읽기와 실파일은 포함하지 않았다.
