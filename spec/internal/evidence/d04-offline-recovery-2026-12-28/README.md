# D02·D04 오프라인 시작 복구 확인

2026-12-28 KST에 [사전 계획](../../../../plan/d04-offline-recovery.md)과 [복구 계약](../../0107-offline-recovery.md)을 적용했다. Node 24.20.0의 Ed25519 키를 조합마다 새로 발급하고 Rust ring 0.17.14로 검증했다. 대상은 Android API 37 arm64-v8a 에뮬레이터와 iOS 26.2 iPhone 17 Pro 시뮬레이터다. V8 설정과 도구 준비는 [J13 기록](../j13-v8-modules-2026-12-28/README.md)과 같다.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --release -p spinon-ota -p spinon-graph -p spinon-ffi
node --test packages/cli/test/*.test.mjs packages/router/test/*.test.mjs packages/react/test/*.test.mjs
cargo build --locked --release -p spinon-ffi --target aarch64-apple-ios-sim --target aarch64-linux-android
bash spikes/js-compat/build-engine.sh "$OUT/bin" "$CARGO_TARGET_DIR"
node spikes/js-compat/verify-ota.mjs "$OUT/bin" "$DEVICE_SET" "$IOS_UDID" "$ANDROID_SERIAL"
node spikes/js-compat/verify-modules.mjs "$OUT/bin" "$DEVICE_SET" "$IOS_UDID" "$ANDROID_SERIAL"
```

[모바일 원본](mobile.txt)에는 Vite·Rspack을 두 플랫폼에서 실행한 네 조합이 있다. [실행 파일 SHA-256](runner-sha256.txt), [일반 모듈 회귀](js-modules.txt)와 [Rust 36건·JS 41건](tests.txt)도 보관했다.

1. [검증 도구](../../../../spikes/js-compat/verify-ota.mjs)는 내장 A와 CLI가 빌드한 React 앱 B, JS 예외 C, 무한 루프 D, 첫 프레임만 전달하는 E, 정상 업데이트 F를 만들었다. B의 실제 ID는 실행마다 다르다. [네이티브 실행기](../../../../spikes/js-compat/ota-checks.inc)는 서명이 훼손된 입력을 거부하고 B를 정상으로 확인했다.
2. C와 D는 각각 JS 예외와 1,500 ms 감시 시간 초과를 발생시켰다. 복구 순번은 4와 6이었다. C의 재설치를 거부했다. E의 첫 프레임 신호만 보낸 직후 소멸자를 실행하지 않고 프로세스를 종료했다.
3. B·C·D·E와 위조본의 원본 디렉터리를 지웠다. 새 프로세스에서 직전 B로 복구했고 순번은 8이었다. B로 복귀할 때마다 합성 버튼 이벤트로 지연 청크를 실행하고 문서의 B → B+ 변경을 확인했다. B에도 실패를 전달하자 내장 A로 전환됐고 순번은 8을 유지했다. 순번 9의 F는 다음 프로세스에서도 실행됐다.
4. 전송을 보류했던 실패 4건을 로컬 HTTP 서버에 보냈다. 첫 응답 503 뒤에 같은 항목을 재전송했으며 204를 받은 뒤에만 다음 건을 보냈다. 결과는 조합마다 수신 확인 4건, 남은 보고 0건이다. 별도 실행에서 상태 파일을 훼손하고 내장 A만 실행되는지, 훼손 파일을 덮어쓰지 않는지 확인했다.
5. [Rust 회귀](../../../../crates/spinon-ota/tests/recovery.rs)는 만료와 중복 순번, 승인 대상·데이터 호환 오류, 파일 손상, 다른 프로세스에 해당하는 두 번째 핸들, 초기화 중단·저장 실패를 검사했다. [서명 도구 검사](../../../../packages/cli/test/ota-release.test.mjs)는 두 원본과 순번, 대상과 기존 출력 보존을 확인했다.

첫 컴파일의 해시 출력 형식과 Clippy의 큰 열거형 경고를 수정하고 재실행했다. 네트워크 단절은 전송 콜백의 실패로 모사했다. 비행기 모드, 전원 차단, 실제 OS의 첫 프레임 표시, 터치, 앱 DB, 실기기 및 운영 서버 연결은 검증하지 않았다.
