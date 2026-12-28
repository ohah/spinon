# X01 · 앱 내장 청크와 첫 탭

2026-12-28 · [계획](../../../../plan/x01-embedded.md) · [검증기 계약](../../0124-embedded-graph.md) · [재현 앱과 검사기](../../../../packages/cli/scripts/check-embedded.mjs)

React 19.2.8 문서 앱에서 PNG와 출석 기록, 초기 0, 열기 버튼을 표시했다. 실제 탭 한 번으로 같은 모듈을 두 번 불렀다. 두 네임스페이스가 같은 객체이고 최상위 코드가 한 번 실행된 경우 기록 1을 표시한다. 모바일은 홈으로 나갔다가 돌아온 결과도 남겼다.

| 환경 | Vite 8.3.1 · 2청크 | Rspack 2.2.7 · 3청크 |
| --- | --- | --- |
| Chrome 159 | [처음](vite/web-initial.json) · [탭](vite/web-tap.json) | [처음](rspack/web-initial.json) · [탭](rspack/web-tap.json) |
| Android 37.1 ARM64 AVD | [처음](vite/android-initial.json) · [탭](vite/android-tap.json) · [복귀](vite/android-resumed.json) | [처음](rspack/android-initial.json) · [탭](rspack/android-tap.json) · [복귀](rspack/android-resumed.json) |
| iPhone 17 Pro iOS 26.2 Simulator | [처음](vite/ios-initial.json) · [탭](vite/ios-tap.json) · [복귀](vite/ios-resumed.json) | [처음](rspack/ios-initial.json) · [탭](rspack/ios-tap.json) · [복귀](rspack/ios-resumed.json) |

각 트리와 같은 이름의 PNG는 화면 원본이다. 기존 웹 단일 빌드는 입력에 있는 동적 청크를 거절했다. build --chunks에서 모듈을 HTTP로 제공하고 탭 뒤 요청이 하나 더 생기는지 검사했다. 두 웹 실행 모두 추가 요청을 기록했다.

모바일에서는 디스크의 매니페스트와 객체를 읽어 앱에 넣을 문자열을 다시 만들었다. 해당 바이트와 기대 대상이 APK의 ARM64 공유 라이브러리와 iOS 실행 파일에 포함된 것을 확인한 뒤 실행했다. 각 관찰에 매니페스트, 내장 데이터와 바이너리의 SHA-256을 남겼다. [Vite Android](vite/android-manifest.json), [Vite iOS](vite/ios-manifest.json), [Rspack Android](rspack/android-manifest.json), [Rspack iOS](rspack/ios-manifest.json)의 매니페스트를 보존했다.

```sh
node packages/cli/scripts/check-embedded.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" vite
node packages/cli/scripts/check-embedded.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" rspack
cargo test --locked -p spinon-ffi --features embedded-graph,network-host,cli-document-preview --lib
node --test packages/cli/test/document.test.mjs packages/cli/test/graph.test.mjs
```

전용 기기와 SPINON_SIM_DEVICE_SET을 사용한다. [Rust 검사](../../../../crates/spinon-ffi/src/runtime_gpu/ffi/embedded.rs)는 서로 다른 호스트·런타임·OS, 같은 길이의 다른 원문, 매니페스트 변경, 누락·여분·중복을 거부했다. 모바일의 부팅은 모든 바이트를 포함한 앱에서 확인했다. 실기기와 원격 설치본을 검증한 결과는 아니다.
