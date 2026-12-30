#!/usr/bin/env bash
# 저장소 루트에서 실행한다. 두 대상의 spinon-ffi 릴리스와 입력 헤더를 먼저 준비한다.
set -euo pipefail
out=$1
v8=${SPINON_V8_DIR:?}
target=${CARGO_TARGET_DIR:?}
sdk=${ANDROID_SDK_ROOT:?}
ndk="$sdk/ndk/$(cat tools/android-ndk-version.txt)/toolchains/llvm/prebuilt/darwin-x86_64"
llvm="$v8/third_party/llvm-build/Release+Asserts/bin"
obj="$v8/out/boson-android-mac/obj"
lib="$obj/buildtools/third_party"
common=(-I"$out" -std=c++20 -O2 -fPIC -I"$v8/include" -Inative/v8/include -Icrates/spinon-ffi/include
  native/v8/src/spinon_v8.cc tools/css-reference/cssom-sheets/check.cc)
"$llvm/clang++" --target=aarch64-linux-android29 --sysroot="$ndk/sysroot" \
  -fexperimental-relative-c++-abi-vtables -nostdinc++ -fvisibility=hidden \
  -D_LIBCPP_HARDENING_MODE=_LIBCPP_HARDENING_MODE_EXTENSIVE \
  -I"$v8/buildtools/third_party/libc++" -isystem "$v8/third_party/libc++/src/include" \
  -isystem "$v8/third_party/libc++abi/src/include" "${common[@]}" \
  "$target/aarch64-linux-android/release/libspinon_ffi.a" "$obj/libv8_monolith.a" \
  "$lib/libc++/libc++.a" "$lib/libc++abi/libc++abi.a" \
  "$ndk"/lib/clang/*/lib/linux/aarch64/libunwind.a "-fuse-ld=$llvm/ld.lld" \
  -Wl,--gc-sections -Wl,--exclude-libs,ALL -Wl,--no-undefined -Wl,-s \
  -Wl,-z,max-page-size=16384 -Wl,-z,common-page-size=16384 \
  -nostdlib++ --unwindlib=none -landroid -llog -ldl -o "$out/android"
xcrun --sdk iphonesimulator clang++ -target arm64-apple-ios18.0-simulator \
  -isysroot "$(xcrun --sdk iphonesimulator --show-sdk-path)" "${common[@]}" \
  "$target/aarch64-apple-ios-sim/release/libspinon_ffi.a" "$v8/out/boson-ios-sim/obj/libv8_monolith.a" \
  -framework Metal -framework QuartzCore -framework UIKit -framework CoreText -framework CoreGraphics \
  -framework BrowserEngineCore -framework CoreFoundation -framework Foundation -o "$out/ios"
codesign --force --sign - "$out/ios"
