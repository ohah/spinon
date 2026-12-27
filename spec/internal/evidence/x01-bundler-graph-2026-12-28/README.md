# X01·C02 실제 빌드 파일 대조

2026-12-28 KST에 [사전 입력](../../../../plan/x01-bundler-graph.md)과 [0105](../../0105-bundler-graph.md)를 기준으로 실행했다. Node 24.20.0, Bun 1.4.2, Vite 8.3.1, Rspack 2.2.7과 Rust 1.100.0을 사용했다. Android API 37 arm64-v8a 에뮬레이터와 iPhone 17 Pro iOS 26.2 시뮬레이터에서 같은 빌드 형식의 파일을 검사했다.

```sh
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384"
cargo build --release --locked -p spinon-graph --bin spinon-graph \
  --target aarch64-apple-ios-sim --target aarch64-linux-android --target aarch64-apple-darwin
cd spikes/css-bundler
bun install --frozen-lockfile --ignore-scripts
SPINON_GRAPH_BIN="$CARGO_TARGET_DIR/aarch64-apple-darwin/release/spinon-graph" node --test
node verify-local-graph.mjs "$CARGO_TARGET_DIR" "$DEVICE_SET" "$SIMULATOR" "$AVD"
```

실행 전 절대 경로 CARGO_TARGET_DIR, NDK 27.1.12297006의 Android API 29용 링커, 테스트 전용 기기 세트와 부팅한 시뮬레이터·AVD의 식별자를 설정한다. [Node 결과](node.txt)는 기존 회귀와 새 대조를 합쳐 167건 통과했다. [모바일 결과](reports.ndjson)는 각 빌드의 원래 기능·청크·모듈 대상과 동일했다. Vite에서 4개 청크와 10개 객체, Rspack에서 5개 청크와 12개 객체를 검증했다. 각 조합에서 다른 런타임·동일 길이 변조·누락·문자열 버전을 각각 거부했다. 매번 새 captureId로 생성하므로 스냅샷 이름은 달라진다.

실제 JS 실행, 네트워크 배포, 서명, 이미지·폰트 해석과 실기기 동작은 포함하지 않는다.
