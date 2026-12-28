#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
v8="${SPINON_V8_DIR:-$root/build/v8-source/v8}"
test "$(git -C "$v8" rev-parse HEAD)" = "$(cat "$root/tools/v8/v8-revision.txt")"
out="${1:?실험용 출력 디렉터리 필요}"
mkdir -p "$out"
sources=(-std=c++20 -O2 -fPIC -I"$v8/include" -I"$root/native/v8/include"
         "$root/native/v8/src/spinon_v8.cc")
ios_extra=()
android_extra=()
suffix=probe
if [[ "${2:-}" = --startup ]]; then
  suffix=startup
  node "$root/spikes/js-compat/startup/bundle.mjs" "$out/bundles"
  sources=(-std=c++20 -O2 -fPIC -I"$v8/include" -I"$out/bundles"
           "$root/spikes/js-compat/startup/main.cc")
elif [[ "${2:-}" = --isolates ]]; then
  suffix=isolates
  sources+=("$root/spikes/js-compat/isolates/main.cc")
elif [[ "${2:-}" = --body-pool ]]; then
  suffix=body-pool
  sources=(-std=c++20 -O2 -fPIC -I"$v8/include" "$root/spikes/js-compat/body-pool.cc")
elif [[ -n "${2:-}" ]]; then
  suffix=session
  if [[ "${3:-}" = --listener-gc ]]; then
    sources+=(-DSPINON_ENABLE_S03_DOM_GC_FIXTURE=1)
  fi
  sources+=(-I"$root/crates/spinon-ffi/include" "$root/spikes/js-compat/session.cc")
  ios_extra+=("$2/aarch64-apple-ios-sim/release/libspinon_ffi.a")
  android_extra+=("$2/aarch64-linux-android/release/libspinon_ffi.a")
else
  sources+=("$root/spikes/js-compat/engine.cc")
fi

ios="$v8/out/boson-ios-sim"
android="$v8/out/boson-android-mac"
for dir in "$ios" "$android"; do
  grep -qx 'v8_enable_i18n_support = false' "$dir/args.gn"
  grep -qx 'target_cpu = "arm64"' "$dir/args.gn"
done
cp "$ios/args.gn" "$out/ios.gn"
cp "$android/args.gn" "$out/android.gn"
xcrun --sdk iphonesimulator clang++ -target arm64-apple-ios18.0-simulator \
  -isysroot "$(xcrun --sdk iphonesimulator --show-sdk-path)" "${sources[@]}" \
  ${ios_extra[@]+"${ios_extra[@]}"} "$ios/obj/libv8_monolith.a" -framework CoreText -framework CoreGraphics -framework BrowserEngineCore -framework CoreFoundation -framework Foundation \
  -o "$out/ios-$suffix"

sdk="${ANDROID_SDK_ROOT:-${ANDROID_HOME:-$HOME/Library/Android/sdk}}"
ndk="$sdk/ndk/$(cat "$root/tools/android-ndk-version.txt")/toolchains/llvm/prebuilt/darwin-x86_64"
llvm="$v8/third_party/llvm-build/Release+Asserts/bin"
lib="$android/obj/buildtools/third_party"
"$llvm/clang++" --target=aarch64-linux-android29 --sysroot="$ndk/sysroot" \
  -fexperimental-relative-c++-abi-vtables -nostdinc++ \
  -D_LIBCPP_HARDENING_MODE=_LIBCPP_HARDENING_MODE_EXTENSIVE \
  -I"$v8/buildtools/third_party/libc++" \
  -isystem "$v8/third_party/libc++/src/include" \
  -isystem "$v8/third_party/libc++abi/src/include" "${sources[@]}" \
  ${android_extra[@]+"${android_extra[@]}"} "$android/obj/libv8_monolith.a" "$lib/libc++/libc++.a" "$lib/libc++abi/libc++abi.a" \
  "$ndk"/lib/clang/*/lib/linux/aarch64/libunwind.a "-fuse-ld=$llvm/ld.lld" \
  -Wl,--gc-sections -Wl,--exclude-libs,libunwind.a \
  -Wl,-z,max-page-size=16384 -Wl,-z,common-page-size=16384 \
  -nostdlib++ --unwindlib=none -landroid -llog -ldl -o "$out/android-$suffix"
