#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
out="${1:?새 출력 디렉터리 필요}"
mkdir -m 700 "$out"
out="$(cd "$out" && pwd)"
v8="${SPINON_V8_DIR:-$PWD/build/v8-source/v8}"
test "$(git -C "$v8" rev-parse HEAD)" = "$(cat tools/v8/v8-revision.txt)"
sdk="${ANDROID_SDK_ROOT:-$HOME/Library/Android/sdk}"
ndk="$sdk/ndk/$(cat tools/android-ndk-version.txt)/toolchains/llvm/prebuilt/darwin-x86_64"
llvm="$v8/third_party/llvm-build/Release+Asserts/bin"
obj="$v8/out/boson-android-mac/obj"
lib="$obj/buildtools/third_party"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$out/target}"
export IPHONEOS_DEPLOYMENT_TARGET=18.0 CARGO_PROFILE_RELEASE_PANIC=abort
export CC_aarch64_linux_android="$ndk/bin/aarch64-linux-android29-clang"
export CXX_aarch64_linux_android="$CC_aarch64_linux_android++"
export AR_aarch64_linux_android="$ndk/bin/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
common=(-std=c++20 -O2 -fPIC -I"$v8/include" -Inative/v8/include -Icrates/spinon-ffi/include
  native/v8/src/spinon_v8.cc spikes/js-compat/weighted/main.cc)
cargo build --locked -p spinon-ffi --release --target aarch64-apple-ios-sim --target aarch64-linux-android
xcrun --sdk iphonesimulator clang++ -target arm64-apple-ios18.0-simulator \
  -isysroot "$(xcrun --sdk iphonesimulator --show-sdk-path)" "${common[@]}" \
  "$CARGO_TARGET_DIR/aarch64-apple-ios-sim/release/libspinon_ffi.a" "$v8/out/boson-ios-sim/obj/libv8_monolith.a" \
  -framework CoreText -framework CoreGraphics -framework BrowserEngineCore -framework Foundation -o "$out/ios"
"$llvm/clang++" --target=aarch64-linux-android29 --sysroot="$ndk/sysroot" \
  -fexperimental-relative-c++-abi-vtables -nostdinc++ \
  -D_LIBCPP_HARDENING_MODE=_LIBCPP_HARDENING_MODE_EXTENSIVE \
  -I"$v8/buildtools/third_party/libc++" -isystem "$v8/third_party/libc++/src/include" \
  -isystem "$v8/third_party/libc++abi/src/include" "${common[@]}" \
  "$CARGO_TARGET_DIR/aarch64-linux-android/release/libspinon_ffi.a" "$obj/libv8_monolith.a" \
  "$lib/libc++/libc++.a" "$lib/libc++abi/libc++abi.a" \
  "$ndk"/lib/clang/*/lib/linux/aarch64/libunwind.a "-fuse-ld=$llvm/ld.lld" \
  -Wl,--gc-sections -Wl,--exclude-libs,ALL -Wl,--no-undefined -Wl,-s \
  -Wl,-z,max-page-size=16384 -Wl,-z,common-page-size=16384 \
  -nostdlib++ --unwindlib=none -landroid -llog -ldl -o "$out/android"
