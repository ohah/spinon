# D03·D04 · 변경 객체 전송과 오프라인 복구

2026-12-28 10:38 KST · [계획](../../../../plan/d04-stream.md) · [내부 계약](../../0118-ota-stream.md) · [명령](../../../api/cli.md#ota-변경-파일-전송)

## 실제 수신과 복구

[전송 실행](stream.txt)과 [기존 폴더 설치](direct.txt)는 동일한 [네이티브 실행 파일](runners.txt)을 쓴다. 아래 값은 최초로 React 앱 B를 설치할 때 사용한 전송 묶음의 크기다. 묶음마다 개발용 키를 생성하므로 다음 실행의 바이트와 ID는 달라질 수 있다.

| 장치 | Vite 8.3.1 | Rspack 2.2.7 |
| --- | ---: | ---: |
| Android 37.1 ARM64 16 KiB AVD | 99,074 | 114,200 |
| iPhone 17 Pro iOS 26.2 Simulator | 99,066 | 114,192 |

- 전송 실험은 장치 쪽에 내장 A와 공개 키만 두었다. [네이티브 읽기 콜백](../../../../spikes/js-compat/ota-stream.inc)은 로컬 HTTP 응답을 한 번에 최대 317바이트씩 넘긴다. Android는 adb reverse로 전용 서버에 연결한다. 64바이트 중 32바이트만 보낸 경우 -5, 잘못된 서명은 -8을 확인했다. 전체를 읽은 B만 실행했다.
- [재현 도구](../../../../spikes/js-compat/verify-ota.mjs)의 C 예외·재사용 거부, D 시간 초과, E 정상 확정 전 종료를 거쳐 B로 복귀했다. 매번 B의 합성 버튼 이벤트로 동적 청크를 실행해 B+를 확인했다. B도 실패시키자 A로 복귀했고 F를 설치한 다음 다시 시작했다. 실패 4건은 첫 503 응답 뒤 같은 첫 건을 재시도하고 204 응답을 받았을 때만 사라졌다. 손상된 상태 파일은 보존하고 내장만 실행했다.
- [개발 호스트 명령 검사](../../../../packages/cli/test/publisher.test.mjs)는 별도 React 예제에서 고정 청크와 변하는 청크를 함께 썼다. Vite는 객체 3개 중 1개, Rspack은 4개 중 3개를 재사용했다. 입력 그래프·서명·객체와 추출본 모든 파일의 바이트를 비교했다. 연결 중단·헤더 지연·본문 지연·압축 응답·부분 응답·잘못된 상태·리디렉션·크기·서명·기존 출력 보존을 확인했다.
- [결과 발췌](tests.txt)에서 Rust 그래프·OTA·FFI 45개, CLI·React·라우터·문서 110개, 프로덕션 React 22개가 통과했다. [전송 단위 대조](../../../../crates/spinon-ota/tests/recovery/stream.rs)에는 1바이트 분할, gzip 꼬리·다중 멤버, 고압축 원본 처리, 만료 시각 변화와 재실행이 있다.

## 재현

Node 24.20.0, Rust 1.100.0, NDK 27.1.12297006과 저장소의 V8 두 라이브러리를 사용했다. 전용 AVD를 만들 때 설정 파일이 android-0으로 생성되어 부팅되지 않았다. 설치된 이미지에 맞게 이 AVD의 target을 android-37.1로 바꿔 16,384바이트 페이지 부팅을 확인했다. iOS 링크 단계에서 일부 의존 객체의 26.2 빌드 대상이 실행기 최소 대상 18.0보다 높다는 경고가 있었다. 26.2에서만 실행했다.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked -p spinon-ota -p spinon-graph --features local-publisher --all-targets -- -D warnings
cargo test --locked -p spinon-ota -p spinon-graph -p spinon-ffi --features spinon-ota/local-publisher
node --test packages/cli/test/*.test.mjs packages/react/test/*.test.mjs packages/router/test/*.test.mjs packages/docs/*.test.mjs
NODE_ENV=production node --test packages/react/test/*.test.mjs
cargo build --locked --release -p spinon-ffi --target aarch64-apple-ios-sim --target aarch64-linux-android
bash spikes/js-compat/build-engine.sh "$OUT/bin" "$CARGO_TARGET_DIR"
node spikes/js-compat/verify-ota.mjs "$OUT/bin" "$DEVICE_SET" "$IOS_UDID" "$ANDROID_SERIAL" --stream
node spikes/js-compat/verify-ota.mjs "$OUT/bin" "$DEVICE_SET" "$IOS_UDID" "$ANDROID_SERIAL"
```

가상 기기의 네이티브 V8 실행이며 앱 표시 신호는 시험 호출이다. 실제 화면 표시, 사용자 터치, 물리 장치, 외부 HTTPS와 운영 서버 배포는 이 결과에 포함되지 않는다.
