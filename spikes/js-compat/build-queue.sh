#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
v8="${SPINON_V8_DIR:-$root/build/v8-source/v8}"
test "$(git -C "$v8" rev-parse HEAD)" = "$(cat tools/v8/v8-revision.txt)"
out="${1:?출력 경로 필요}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
export CARGO_PROFILE_RELEASE_PANIC=abort
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$out/target}"
sdk="${ANDROID_SDK_ROOT:-${ANDROID_HOME:-$HOME/Library/Android/sdk}}"
ndk="$sdk/ndk/$(cat tools/android-ndk-version.txt)/toolchains/llvm/prebuilt/darwin-x86_64"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ndk/bin/aarch64-linux-android29-clang"
export CC_aarch64_linux_android="$CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER"
export CXX_aarch64_linux_android="$ndk/bin/aarch64-linux-android29-clang++"
export AR_aarch64_linux_android="$ndk/bin/llvm-ar"
llvm="$v8/third_party/llvm-build/Release+Asserts/bin"
android="$v8/out/boson-android-mac/obj"
lib="$android/buildtools/third_party"
common=(-std=c++20 -O2 -fPIC -I"$v8/include" -Inative/v8/include -c native/v8/src/spinon_v8.cc)
# Cargo는 직접 전달한 링크 입력의 내용 변경을 추적하지 않는다.
native_version() {
  shasum -a 256 "$1" tools/v8/v8-revision.txt | shasum -a 256 | cut -d' ' -f1
}
rust=(cargo rustc --locked -p spinon-runtime --example confirmed_button --release --features s05-button-input-fixture-test)
xcrun --sdk iphonesimulator clang++ -target arm64-apple-ios18.0-simulator \
  -isysroot "$(xcrun --sdk iphonesimulator --show-sdk-path)" "${common[@]}" -o "$out/ios-queue.o"
export IPHONEOS_DEPLOYMENT_TARGET=18.0
"${rust[@]}" --target aarch64-apple-ios-sim -- -C "metadata=$(native_version "$out/ios-queue.o")" \
  -C "link-arg=$out/ios-queue.o" \
  -C "link-arg=$v8/out/boson-ios-sim/obj/libv8_monolith.a" -l c++ -l framework=BrowserEngineCore \
  -l framework=CoreText -l framework=CoreGraphics -l framework=Foundation
cp "$CARGO_TARGET_DIR/aarch64-apple-ios-sim/release/examples/confirmed_button" "$out/ios-queue"
"$llvm/clang++" --target=aarch64-linux-android29 --sysroot="$ndk/sysroot" \
  -fexperimental-relative-c++-abi-vtables -nostdinc++ \
  -D_LIBCPP_HARDENING_MODE=_LIBCPP_HARDENING_MODE_EXTENSIVE \
  -I"$v8/buildtools/third_party/libc++" -isystem "$v8/third_party/libc++/src/include" \
  -isystem "$v8/third_party/libc++abi/src/include" "${common[@]}" -o "$out/android-queue.o"
"${rust[@]}" --target aarch64-linux-android -- -C "metadata=$(native_version "$out/android-queue.o")" \
  -C "link-arg=--ld-path=$llvm/ld.lld" -C "link-arg=$out/android-queue.o" \
  -C "link-arg=$android/libv8_monolith.a" -C "link-arg=$lib/libc++/libc++.a" \
  -C "link-arg=$lib/libc++abi/libc++abi.a" \
  -C "link-arg=$("$CC_aarch64_linux_android" -print-libgcc-file-name)" -C link-arg=-landroid -C link-arg=-llog \
  -C link-arg=-ldl -C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384
cp "$CARGO_TARGET_DIR/aarch64-linux-android/release/examples/confirmed_button" "$out/android-queue"
