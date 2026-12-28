# X07 · macOS 변경 알림 지연과 입력 복구

2026-12-28 · 0.1.0-draft · [동작](../../0141-macos-watch.md) · [계획과 기준](../../../../plan/x07-macos-watch.md) · [검사 요약](tests.json)

## 변경 전

- Node 24.20.0, Vite 8.3.1·Rspack 2.2.7에서 기본 JS 검사 229/230, 동시성 2의 검사 228/230이었다. [문서 개발 서버](../../../../packages/cli/test/document-dev.test.mjs)만 반복한 첫 두 실행은 성공했고 세 번째는 두 번들러 모두 실패했다. tests.json에는 해당 검사명과 기대한 알림, 그때까지 받은 이벤트의 종류·세대·오류 코드만 골라 남겼다.
- [별도 계측](trace-before.mjs.txt)은 변경 전 소스에만 적용한 Node 로드 훅이다. 진단 실행에서만 대기를 1,000회로 늘렸다. [기록](trace.ndjson)의 열은 Unix 시각 ms, PID, 구간 이름과 구간별 인수다. wait는 이벤트·세대·반복 번호이고 signal은 실제 감시 알림과 파일 이름이다. begin, end, failed는 빌드 경계이고 got은 테스트가 수신한 이벤트다. 세 번씩 실행한 여섯 세션에서 250번째 대기까지 이어진 사례가 일곱 번 있었다. 첫 CSS 변경은 알림까지 13,928ms, 알림부터 오류 수신까지 143ms였다. 이 수치는 특정 실행의 관찰값이다. 운영체제 내부 원인과 빈도를 판정하지 않는다.

## 알림 차단 검사

[전용 모듈](../../../../packages/cli/scripts/watch/silent.mjs)은 해당 CLI 자식 프로세스에서만 fsevents 콜백 전달을 차단한다. 변경 전 두 번들러 모두 첫 CSS 오류가 전달되지 않았다. 변경 후 원래 대기 제한으로 두 번들러의 React·Vue·Svelte 6개 검사가 통과했다. [감시 설정과 동작](../../../../packages/cli/test/watch-project.test.mjs) 두 검사와 일반 JS 232개, 프로덕션 47개도 통과했다.

```sh
NODE_OPTIONS="--import=$PWD/packages/cli/scripts/watch/silent.mjs" node --test packages/cli/test/document-dev.test.mjs packages/cli/test/framework-dev.test.mjs
node --test packages/cli/test/watch-project.test.mjs
node packages/cli/src/main.mjs preview-host --platform android --out "$OUT/host-android"
node packages/cli/src/main.mjs preview-host --platform ios --out "$OUT/host-ios"
NODE_OPTIONS="--import=$PWD/packages/cli/scripts/watch/silent.mjs" node packages/cli/scripts/check-preview.mjs "$OUT/screens" "$AVD" "$UDID" "$IDB_SOCKET" "$OUT/host"
```

[미리보기 검사](../../../../packages/cli/scripts/check-preview.mjs)는 Android 17 API 37 ARM64 AVD의 [Vite](android-vite.json)·[Rspack](android-rspack.json), iPhone 17 Pro iOS 26.2 Simulator의 [Vite](ios-vite.json)·[Rspack](ios-rspack.json)에서 실행했다. 플랫폼별로 동일한 사전 빌드 앱을 재사용해 초기·탭·교체·빌드 오류·복구·실행 오류·복구 7단계의 버튼 또는 오류 문구, 화면 PNG, 앱 제거와 서버 종료를 확인했다. PNG 28개를 각 JSON의 SHA-256과 대조했다. 실기기, Windows와 Linux의 파일 감시 동작은 검증하지 않았다.
