# J14 · 권한 거절과 선택 촉각

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/j14-platform-actions.md) · [API](../../../api/platform.md#선택-촉각과-카메라-권한) · [검사기](../../../../packages/cli/scripts/check-actions.mjs)

전용 Chrome 159, Android 17 API 37 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator를 사용했다. Node 24.20.0, React 19.2.8, Vite 8.3.1 또는 Rspack 2.2.7에서 같은 [앱](../../../../packages/cli/scripts/actions-input.jsx)을 매번 새로 빌드하고 별도 식별자로 설치한다. OS 시험기는 한 번에 하나만 실행한다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-actions.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" both
done
node packages/cli/scripts/check-actions.mjs "$OUT/none" "$AVD" "$UDID" "$IDB_SOCKET" vite none
node packages/cli/scripts/check-actions.mjs "$OUT/haptic" "$AVD" "$UDID" "$IDB_SOCKET" rspack haptic
node --test packages/platform/test/actions.test.mjs packages/cli/test/platform.test.mjs
cargo test --locked --lib -p spinon-ffi --features cli-document-preview,ota-preview
```

각 폴더의 build JSON에는 기기 정보와 앱 파일 해시, 모바일에 실제로 포함된 권한 또는 용도 설명이 있다. 단계마다 화면 트리 JSON과 같은 이름의 PNG를 남겼다. 다섯 단계는 최초 대기, 함수 직접 호출, 촉각, 카메라, 다시 촉각이다. OS 요청창이 있으면 거절 직전도 기록한다.

|실행|실제 입력과 반환|
|---|---|
|[Vite 웹](vite/web-camera.json) · [Rspack 웹](rspack/web-camera.json)|네 호출 모두 unavailable|
|[Vite Android](vite/android-prompt.json) · [Rspack Android](rspack/android-prompt.json)|직접 호출 unavailable, 촉각 requested, 시스템 창에서 거절 뒤 denied, 다음 촉각 requested|
|[Vite iOS](vite/ios-prompt.json) · [Rspack iOS](rspack/ios-prompt.json)|동일한 순서와 결과. 한국어 용도 설명과 거절 버튼 확인|
|기능 미설정 [Android](none/android-build.json) · [iOS](none/ios-build.json)|카메라 선언 생략, 모든 작업 unavailable|
|촉각만 설정 [Android](haptic/android-build.json) · [iOS](haptic/ios-build.json)|카메라 선언 생략, 촉각만 requested|

[최초 Android 검사](initial/android-prompt.json)에서는 거절 버튼이 활성화되어도 검사기가 인식하지 못해 누르기 전에 중단했다. [실제 버튼](vite/android-prompt.json)의 패키지는 com.google.android.permissioncontroller이고 리소스 식별자는 com.android.permissioncontroller로 시작했다. 두 이름을 각각 검사하고 앱과 권한 문구, 거절 버튼 문구, 활성 상태와 클릭 가능 여부를 함께 확인했다. iOS는 용도 설명과 앱 이름, 카메라 문구와 거절 버튼을 확인했다.

[Android 거절 직전](vite/android-prompt.png) · [거절 후](vite/android-camera.png) · [다음 입력](vite/android-again.png) · [iOS 거절 직전](rspack/ios-prompt.png) · [거절 후](rspack/ios-camera.png) · [다음 입력](rspack/ios-again.png)

실기기 촉각과 카메라 장치, 허용 뒤 동작, 시스템 정책 제한, 여러 창과 프로세스 종료, 실제 보조 기술 입력은 검증하지 않았다. 이번 검사에서 권한을 허용하거나 촬영하지 않았다.
