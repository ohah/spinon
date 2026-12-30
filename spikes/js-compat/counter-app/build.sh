#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
root="$(cd ../../.. && pwd)"
out="${1:?새 출력 디렉터리 절대 경로 필요}"
target="${2:?Cargo 출력 디렉터리 절대 경로 필요}"
[[ "$out" = /* && "$target" = /* ]]
v8="${SPINON_V8_DIR:-$root/build/v8-source/v8}"
test "$(git -C "$v8" rev-parse HEAD)" = "$(cat "$root/tools/v8/v8-revision.txt")"
mode="${3:-counter}"
src="$PWD"
name=Counter
define=SPINON_ENABLE_S05_COUNTER_APP_FIXTURE_TEST
if [[ "$mode" = s08 || "$mode" = s08-life ]]; then
  [[ "${SPINON_ENABLE_S08_BLOCK_FIXTURE_TEST:-0}" = 1 && "${SPINON_CLI_PLATFORM:-both}" != both ]]
  src="$root/tools/css-reference/s08"
  if [[ "$mode" = s08-life ]]; then
    src="$src/lifecycle"
    mode=s08
  fi
  name=Spinon
  define=SPINON_ENABLE_S08_BLOCK_FIXTURE_TEST
elif [[ "$mode" = document ]]; then
  [[ "${SPINON_CLI_PLATFORM:-both}" != both ]]
  src="$root/packages/cli/native"
  name=Spinon
  define=SPINON_ENABLE_C04_RUNTIME_GPU
else
  [[ "$mode" = counter && "${SPINON_ENABLE_S05_COUNTER_APP_FIXTURE_TEST:-0}" = 1 ]]
fi
platform="${SPINON_CLI_PLATFORM:-both}"
[[ "$platform" = both || "$platform" = android || "$platform" = ios ]]
android_cancel="${SPINON_ENABLE_S08_ANDROID_CANCEL_FIXTURE_TEST:-0}"
if [[ "$android_cancel" = 1 ]]; then
  [[ "$platform" = android && "$mode" = document && "${SPINON_CLI_PREVIEW:-0}" = 1 ]]
  [[ "${SPINON_CLI_OTA:-0}" != 1 && "${SPINON_CLI_EMBED:-0}" != 1 && "${SPINON_CLI_FRAME_PROBE:-0}" = 1 ]]
  grep -Fxq '#define SPINON_CLI_FRAME_PROBE 1' "$SPINON_CLI_RENDERER"
fi
mkdir "$out"
if [[ "$mode" = counter ]]; then
  env -u IPHONEOS_DEPLOYMENT_TARGET xcrun --sdk macosx clang++ -std=c++20 -O2 check.cc -framework ImageIO -framework CoreFoundation -framework CoreGraphics -o "$out/check"
fi
app="$out/$name.app"
mkdir -p "$app" "$out/classes" "$out/lib/arm64-v8a"
# 경로 주석까지 세션 실행기와 동일하게 만들기 위해 같은 곳에서 빌드한다.
if [[ "$platform" = both ]]; then
  node bundle.mjs "$out/scripts" "${SPINON_COUNTER_MODE:-production}"
else
  [[ "$SPINON_CLI_ID" =~ ^dev\.spinon\.preview\.p[0-9a-f]{16}$ ]]
  mkdir "$out/scripts"
  if [[ "$mode" != s08 ]]; then cp "$SPINON_CLI_RENDERER" "$out/scripts/renderer.inc"; fi
fi
common=(-D"$define"=1 -I"$out/scripts" -std=c++20 -O2 -fPIC -I"$v8/include" -I"$root/native/v8/include"
  -I"$root/crates/spinon-ffi/include" "$root/native/v8/src/spinon_v8.cc")
if [[ "$mode" = s08 ]]; then
  common+=(-DSPINON_ENABLE_C04_RUNTIME_GPU=1 -DSPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1
    -DSPINON_ENABLE_C124_METAL_SURFACE_READBACK_FIXTURE_TEST=1)
fi
if [[ -n "${SPINON_CLI_EXTENSION:-}" ]]; then
  [[ "$mode" = document && "$platform" != both && "${SPINON_CLI_OTA:-0}" != 1 ]]
  cp "$SPINON_CLI_EXTENSION" "$out/scripts/extension.cpp"
  cp "$(dirname "$SPINON_CLI_EXTENSION")/extension_registry.h" "$out/scripts/"
  common+=(-DSPINON_NATIVE_MODULE=1 -I"$root/packages/platform/include" "$out/scripts/extension.cpp")
fi
camera="${SPINON_CLI_CAMERA:-}"
if [[ "${SPINON_CLI_FILE:-0}" = 1 || -n "$camera" || "${SPINON_CLI_HAPTIC:-0}" = 1 ]]; then
  [[ "$mode" = document && "$platform" != both && "${SPINON_CLI_OTA:-0}" != 1 ]]
  if [[ "${SPINON_CLI_HAPTIC:-0}" = 1 ]]; then common+=(-DSPINON_HAPTIC=1); fi
  if [[ "${SPINON_CLI_FILE:-0}" = 1 ]]; then common+=(-DSPINON_FILE_PICKER=1); fi
  if [[ -n "$camera" ]]; then common+=(-DSPINON_CAMERA=1); fi
fi
scheme="${SPINON_CLI_SCHEME:-}"
if [[ -n "$scheme" ]]; then
  [[ "$mode" = document && "$platform" != both && "$scheme" =~ ^spinon-[a-z][a-z0-9-]{0,39}$ ]]
  common+=(-DSPINON_LINKS=1)
fi
if [[ "${SPINON_CLI_PLATFORM_EVENTS:-0}" = 1 && "$mode" = document && "$platform" != both ]]; then
  common+=(-DSPINON_PLATFORM_EVENTS=1)
fi
if [[ "${SPINON_CLI_EXTERNAL:-0}" = 1 && "$mode" = document && "$platform" != both ]]; then
  common+=(-DSPINON_EXTERNAL_LINKS=1)
fi
if [[ "${SPINON_CLI_EMBED:-0}" = 1 && "$mode" = document && "$platform" != both ]]; then
  common+=(-DSPINON_EMBEDDED_GRAPH=1)
  if [[ "${SPINON_CLI_OTA:-0}" = 1 ]]; then
    common+=(-DSPINON_OTA_PREVIEW=1)
  fi
fi
if [[ "${SPINON_CLI_SETTINGS:-0}" = 1 && "$mode" = document && "$platform" != both ]]; then
  common+=(-DSPINON_SETTINGS_HOST=1)
fi
if [[ "${SPINON_CLI_NETWORK:-0}" = 1 && "$mode" = document && "$platform" != both ]]; then
  common+=(-DSPINON_NETWORK_HOST=1)
fi
if [[ "${SPINON_CLI_PREVIEW:-0}" = 1 && "$platform" != both ]]; then
  common+=(-DSPINON_CLI_PREVIEW=1 -I"$PWD")
fi
if [[ "${SPINON_CLI_INSPECTOR:-0}" = 1 ]]; then
  [[ "${SPINON_CLI_PREVIEW:-0}" = 1 && "$mode" = document && "${SPINON_CLI_EMBED:-0}" != 1 ]]
  common+=(-DSPINON_CLI_INSPECTOR=1)
fi
if [[ "$platform" != android ]]; then
  cp Info.plist "$app"
  if [[ "${SPINON_CLI_FILE:-0}" = 1 ]]; then common+=(-framework UniformTypeIdentifiers); fi
  if [[ "$mode" = document ]]; then
    common+=(-DSPINON_LOCAL_PAGE=1 -framework WebKit)
  fi
  if [[ -n "$camera" ]]; then
    plutil -insert NSCameraUsageDescription -string "$camera" "$app/Info.plist"
    common+=(-framework AVFoundation)
  fi
  if [[ "$mode" = document || "$mode" = s08 ]]; then
    if [[ -n "$scheme" ]]; then
      plutil -insert CFBundleURLTypes -json "[{\"CFBundleURLName\":\"$SPINON_CLI_ID\",\"CFBundleURLSchemes\":[\"$scheme\"]}]" "$app/Info.plist"
    fi
    plutil -replace CFBundleName -string 스피논 "$app/Info.plist"
    plutil -replace CFBundleExecutable -string "$name" "$app/Info.plist"
  fi
  if [[ "$platform" = ios ]]; then
    plutil -replace CFBundleIdentifier -string "$SPINON_CLI_ID" "$app/Info.plist"
  fi
  ios_source="$src/ios.mm"
  if [[ "${SPINON_ENABLE_S08_IOS_CANCEL_FIXTURE_TEST:-0}" = 1 ]]; then
    [[ "$platform" = ios && "$mode" = document && "${SPINON_CLI_PREVIEW:-0}" = 1 && "${SPINON_CLI_OTA:-0}" != 1 ]]
    ios_source="$root/packages/cli/scripts/burst/cancel/Touch.mm"
  fi
  xcrun --sdk iphonesimulator clang++ -target arm64-apple-ios18.0-simulator \
    -isysroot "$(xcrun --sdk iphonesimulator --show-sdk-path)" -fobjc-arc "${common[@]}" "$ios_source" \
    "$target/aarch64-apple-ios-sim/release/libspinon_ffi.a" "$v8/out/boson-ios-sim/obj/libv8_monolith.a" \
    -framework Metal -framework QuartzCore -framework UIKit -framework CoreText -framework CoreGraphics -framework BrowserEngineCore \
    -framework CoreFoundation -framework Foundation -o "$app/$name"
  codesign -s - "$app"
fi
if [[ "$platform" = ios ]]; then exit 0; fi
sdk="${ANDROID_SDK_ROOT:-${ANDROID_HOME:-$HOME/Library/Android/sdk}}"
ndk="$sdk/ndk/$(cat "$root/tools/android-ndk-version.txt")/toolchains/llvm/prebuilt/darwin-x86_64"
llvm="$v8/third_party/llvm-build/Release+Asserts/bin"
obj="$v8/out/boson-android-mac/obj"
lib="$obj/buildtools/third_party"
"$llvm/clang++" --target=aarch64-linux-android29 --sysroot="$ndk/sysroot" \
  -fexperimental-relative-c++-abi-vtables -nostdinc++ -shared -fvisibility=hidden \
  -D_LIBCPP_HARDENING_MODE=_LIBCPP_HARDENING_MODE_EXTENSIVE \
  -I"$v8/buildtools/third_party/libc++" -isystem "$v8/third_party/libc++/src/include" \
  -isystem "$v8/third_party/libc++abi/src/include" "${common[@]}" "$src/android.cc" \
  "$target/aarch64-linux-android/release/libspinon_ffi.a" "$obj/libv8_monolith.a" \
  "$lib/libc++/libc++.a" "$lib/libc++abi/libc++abi.a" \
  "$ndk"/lib/clang/*/lib/linux/aarch64/libunwind.a "-fuse-ld=$llvm/ld.lld" \
  -Wl,--gc-sections -Wl,--exclude-libs,ALL -Wl,--no-undefined -Wl,-s \
  -Wl,-z,max-page-size=16384 -Wl,-z,common-page-size=16384 \
  -nostdlib++ --unwindlib=none -landroid -llog -ldl -o "$out/lib/arm64-v8a/libcounter.so"
bt="$sdk/build-tools/36.0.0"
jar="$sdk/platforms/android-36/android.jar"
sources=("$src/${name}Activity.java")
if [[ "$mode" = document ]]; then sources+=("$src/SpinonEmoji.java" "$src/SpinonLocalPage.java" "$src/SpinonPendingTaps.java"); fi
if [[ "$android_cancel" = 1 ]]; then
  # 시험용 빌드에서도 터치 리스너 코드는 그대로 쓴다. 표면의 생성 지점 한 곳만 교체한다.
  [[ "$(grep -Fc 'SurfaceView surface = new SurfaceView(this);' "${sources[0]}")" = 1 ]]
  motion="${SPINON_ENABLE_S08_ANDROID_MOTION_FIXTURE_TEST:-0}"
  if [[ "$motion" = 1 || "$motion" = 2 ]]; then
    queue=false
    if [[ "$motion" = 2 ]]; then queue=true; fi
    factory="new MotionTestSurface(this, $queue, () -> new long[]{shownRevision, downRevision, tracking ? 1 : 0, waitingTaps.isEmpty() ? 0 : 1})"
    sources+=("$root/packages/cli/scripts/burst/motion/MotionTestSurface.java")
  else
    factory='new CancelTestSurface(this)'
    sources+=("$root/packages/cli/scripts/burst/cancel/CancelTestSurface.java")
  fi
  sed "s/SurfaceView surface = new SurfaceView(this);/SurfaceView surface = $factory;/" \
    "${sources[0]}" > "$out/SpinonActivity.java"
  sources[0]="$out/SpinonActivity.java"
fi
javac --release 17 -classpath "$jar" -d "$out/classes" "${sources[@]}"
"$bt/d8" --lib "$jar" --min-api 30 --output "$out" "$out"/classes/dev/spinon/counter/*.class
manifest=AndroidManifest.xml
if [[ "$platform" = android ]]; then
  manifest="$out/AndroidManifest.xml"
  label="스피논 카운터 시험"
  config=""
  if [[ "$mode" = document ]]; then
    label=스피논
    # 표면 크기는 SpinonActivity가 갱신하고 V8과 검색·편집 상태는 유지한다.
    config=' android:configChanges="orientation|screenSize|smallestScreenSize|screenLayout"'
  fi
  filter=""
  if [[ -n "$scheme" ]]; then
    filter='<intent-filter><action android:name="android.intent.action.VIEW"/><category android:name="android.intent.category.DEFAULT"/><category android:name="android.intent.category.BROWSABLE"/><data android:scheme="'$scheme'" android:host="app"/></intent-filter>'
  fi
  internet=""
  if [[ "${SPINON_CLI_NETWORK:-0}" = 1 && "$mode" = document ]]; then
    internet='<uses-permission android:name="android.permission.INTERNET"/>'
  fi
  if [[ -n "$camera" ]]; then
    internet+='<uses-permission android:name="android.permission.CAMERA"/><uses-feature android:name="android.hardware.camera" android:required="false"/>'
  fi
  sed -e "s|<application |$internet<application |" -e "s/package=\"dev.spinon.counter\"/package=\"$SPINON_CLI_ID\"/" \
    -e "s/name=\"\\.CounterActivity\"/name=\"dev.spinon.counter.${name}Activity\"$config/" \
    -e "s|</activity>|$filter</activity>|" -e "s/스피논 카운터 시험/$label/" AndroidManifest.xml > "$manifest"
else
  mkdir "$out/inspector"
  javac --release 17 -classpath "$jar" -d "$out/inspector" inspector/Inspector.java
  "$bt/d8" --lib "$jar" --min-api 30 --output "$out/inspector" "$out"/inspector/dev/spinon/counter/inspect/*.class
  "$bt/aapt" package -I "$jar" -M inspector/AndroidManifest.xml -F "$out/inspector/base.apk"
  (cd "$out/inspector" && "$bt/aapt" add base.apk classes.dex && "$bt/zipalign" -f 4 base.apk aligned.apk)
fi
"$bt/aapt" package -I "$jar" -M "$manifest" -F "$out/base.apk"
cd "$out"
"$bt/aapt" add base.apk classes.dex lib/arm64-v8a/libcounter.so
"$bt/zipalign" -f -p 4 base.apk aligned.apk
# 임시 시험용 서명은 이 디렉터리에서만 생성한다.
keytool -genkeypair -keystore test.p12 -alias temporary -keyalg RSA -keysize 2048 \
  -storepass android -validity 1 -dname CN=SpinonCounter
"$bt/apksigner" sign --ks test.p12 --ks-pass pass:android --out "$name.apk" aligned.apk
"$bt/apksigner" verify "$name.apk"
if [[ "$platform" != both ]]; then exit 0; fi
"$bt/apksigner" sign --ks test.p12 --ks-pass pass:android --out Inspector.apk inspector/aligned.apk
"$bt/apksigner" verify Inspector.apk
