# S05 카운터 시험 앱

[0099](../../../spec/internal/0099-counter-app.md)의 단일 버튼을 확인한다. macOS의 Xcode, JDK 17, Android SDK 36과 고정 NDK, 두 대상의 V8과 Rust 표준 라이브러리, Node 24, agent-browser, idb를 사용한다. [상위 실험](../)의 잠금 파일로 의존성을 미리 설치한다. `SPINON_V8_DIR`은 저장소에서 지정한 리비전의 V8 디렉터리다. Rust용 Android 링커는 모바일 빌드와 동일하게 지정한다.

저장소 루트에서 실행한다. `OUT`은 새로 만든 전용 디렉터리 절대 경로다.

```sh
set -eu
export CARGO_TARGET_DIR="$OUT/target"
app=spikes/js-compat/counter-app
mobile_build() {
    cargo build --locked -p spinon-ffi --release --target aarch64-apple-ios-sim --target aarch64-linux-android "$@"
}
mobile_build
for t in aarch64-apple-ios-sim aarch64-linux-android; do
    cp "$CARGO_TARGET_DIR/$t/release/libspinon_ffi.a" "$OUT/default-$t.a"
done
mobile_build --features s05-counter-app-fixture-test
python3 -I -S "$app/isolation.py" "$OUT" "$CARGO_TARGET_DIR"
SPINON_COUNTER_MODE=development SPINON_ENABLE_S05_COUNTER_APP_FIXTURE_TEST=1 "$app/build.sh" "$OUT/app" "$CARGO_TARGET_DIR"
node "$app/web.mjs" "$OUT/app/scripts"
```

세로 방향의 전용 Android 에뮬레이터와 iOS 시뮬레이터에서만 실행한다. iOS는 전용 기기 집합 경로 `SPINON_SIM_DEVICE_SET`, idb 실행 파일 `IDB`, 같은 기기에 연결된 소켓 경로 `IDB_SOCKET`을 내보낸다. 실행기는 기존 시험 앱이 있으면 중단하고, 새로 설치한 시험 앱은 종료 시 삭제한다. Android는 HOME, iOS는 설정 앱으로 전환한다. 캡처와 로그는 실행마다 새 경로를 쓴다.

```sh
python3 -I -S "$app/run.py" android "$ANDROID_SERIAL" "$OUT/app" "$OUT/android"
python3 -I -S "$app/run.py" ios "$SIM_UDID" "$OUT/app" "$OUT/ios"
```

[접근성 이름과 영역](../../../spec/internal/0100-counter-accessibility.md)도 함께 검사한다. Android 실행기는 별도 검사 패키지 `dev.spinon.counter.inspect`를 설치한 뒤 OS 활성 창을 읽고 종료 시 제거한다. `SPINON_ANDROID_ACCESSIBILITY_CLICK=1`을 설정하면 복귀 후 첫 입력을 UiAutomation의 ACTION_CLICK으로 실행한다. iOS는 idb로 접근성 트리를 조회하고 터치 입력을 사용한다.

[0101의 Vite 빌드](../../../spec/internal/0101-counter-build.md)에서 JS와 HTML만 만들려면 저장소 루트에서 다음을 실행한다. production 모드는 기존 빌드의 기본값이다. 출력은 매번 새 디렉터리를 지정한다.

```sh
node "$app/bundle.mjs" "$OUT/web-preview" development
node "$app/web.mjs" "$OUT/web-preview"
(cd spikes/js-compat && node --test)
```

macOS에서 저장된 [두 모드의 실행 자료](../../../spec/internal/evidence/s06-counter-build-2026-12-27/README.md)를 다시 확인하려면 저장소 루트에서 `python3 -I -S spikes/js-compat/counter-app/replay.py`를 실행한다. 이 명령은 원본 자료를 바꾸지 않고 로컬의 임시 경로에서 JS와 화면 검사기를 재빌드한다. 가상 기기·V8 라이브러리·브라우저를 실행하지 않는다.
