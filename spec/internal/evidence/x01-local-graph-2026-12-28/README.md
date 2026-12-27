# X01·D02 로컬 그래프 검사

2026-12-28 KST, Rust 1.100.0, Node 24.20.0, Android API 37 arm64-v8a 16KB 에뮬레이터, iPhone 17 Pro iOS 26.2 시뮬레이터에서 [사전 기준](../../../../plan/x01-local-graph.md)과 [0103](../../0103-local-graph.md)을 대조했다.

[입력 생성기](../../../../crates/spinon-graph/tests/fixtures/build.mjs)가 R15 예제를 읽고 실제 원본 바이트로 객체 목록을 만든다. 이미지와 폰트는 바이트 검사 전용 표본이다. [Rust 통합 테스트](../../../../crates/spinon-graph/tests/local.rs)는 두 기능과 순환·공유·동적 참조를 확인한다. 잘못된 버전과 그래프는 저장소 콜백 이전에 거부한다. 마지막 객체의 누락·잘림·추가·같은 길이 변조가 발생해도 이전 바이트와 ID를 유지한다.

```sh
node crates/spinon-graph/tests/fixtures/build.mjs
cargo test --locked -p spinon-graph
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384"
cargo test --release --locked --no-run -p spinon-graph --test local \
  --target aarch64-apple-ios-sim --target aarch64-linux-android
```

Android 링커는 NDK 27.1.12297006의 aarch64-linux-android29-clang을 사용했다. 생성한 두 테스트 실행 파일에 `--test-threads 1`을 전달해 각각 adb shell과 simctl spawn에서 실행했다. [Android](android.txt)와 [iOS](ios.txt)에서 각각 5건 통과했다. 최초 Android 실행은 [4KB 정렬](android-4k.txt)로 테스트 출력 없이 종료 코드 139를 반환했다. 같은 코드에 기존 Android 세션 러너의 [16KB 정렬](android-16k.txt)을 적용해 다시 빌드한 결과다. 제품 앱, 실기기, V8의 모듈 실행과 OTA 서버는 검증하지 않았다.
