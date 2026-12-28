# X18 · 사전 빌드 앱과 로컬 개발 URL

2026-12-28 · 0.1.0-draft · [사전 계획](../../../../plan/x18-preview-host.md) · [사용법과 오류](../../../api/preview.md) · [실행기](../../../../packages/cli/scripts/check-preview.mjs) · [거부 테스트](../../../../packages/cli/test/preview.test.mjs)

## 실행

Apple Silicon macOS에서 Node 24.20.0, React 19.2.8, Vite 8.3.1, Rspack 2.2.7, Android 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 ARM64 시뮬레이터를 사용했다. 전용 기기의 SPINON_SIM_DEVICE_SET과 idb 연결을 준비한 뒤 실행한다.

```sh
node packages/cli/src/main.mjs preview-host --platform android --out "$OUT/host-android"
node packages/cli/src/main.mjs preview-host --platform ios --out "$OUT/host-ios"
node packages/cli/scripts/check-preview.mjs "$OUT/screens" "$AVD" "$UDID" "$IDB_SOCKET" "$OUT/host"
node --test packages/cli/test/preview.test.mjs
```

두 빌드 뒤에는 서버와 클라이언트의 SPINON_V8_DIR을 존재하지 않는 경로로 지정했다. 플랫폼별로 두 실행의 hostInfo 전체를 비교한다. SHA-256은 설치 자료의 파일 이름·해시와 preview.json을 포함한다. 경로, 소스나 URL이 담긴 오류 문자열을 보존하지 않는다.

|플랫폼|두 결과의 동일한 해시 앞 16자리|첫 번째 앱|두 번째 앱|
|---|---|---|---|
|Android|add80270cf645b3a|[Vite](android-vite.json)|[Rspack](android-rspack.json)|
|iOS|60f150ecf8574635|[Vite](ios-vite.json)|[Rspack](ios-rspack.json)|

각 결과에서 세대 1은 설치 또는 다른 앱이라는 버튼에 0이 보이고 실제 탭 뒤 1이 된다. 세대 2는 교체 0으로 초기화한다. 세대 3은 빌드 오류 안내, 4는 복구 0, 5는 실행 오류 안내, 6은 완료 0이다. 두 안내에 예외의 비공개 표식이나 URL이 없어야 한다. 매번 OS 트리·버튼 크기와 위치 또는 오류 이름, 화면 SHA-256을 남겼다. 탭, 두 오류, 마지막 화면의 캡처를 함께 보존했다. 정상 종료 후 해당 앱이 목록에 없고 같은 개발 URL로 다시 연결할 수 없는지 확인했다.

## 실패와 한계

- 첫 Android 시도는 앱 전용 경로에 쓰지 못했다. 같은 APK를 별도 설치하고 실행 직전에 run-as로 확인하니 cache와 code_cache만 있고 files가 없었다. 설치 뒤 첫 앱 실행 전에 전용 폴더를 준비하도록 바꾸고 두 플랫폼의 호스트를 새로 빌드해 위 시험을 진행했다.
- 잘못된 스키마·엔진·대상·ABI·네이티브 API, 손상·누락·이전 세대, 설치 자료 변경과 링크, 잘못된 URL·Origin·리다이렉트·초과 길이와 전송 취소는 Node 테스트다. OS 단계는 정상 세대의 앱 설치와 코드 변경, 오류 안내, 복구 및 자원 정리를 다룬다. 실기기, 사내망 접속, 외부 발행자 인증, 앱 스토어 설치와 업데이트를 검증하지 않았다.
