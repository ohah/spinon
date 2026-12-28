# C21·C06.6b · 안쪽 여백과 테두리, 상한과 하한

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/c21-content-box.md) · [내용 크기 결정](../../0157-container-size.md#여백과-크기-제약) · [입력](../../../../packages/cli/scripts/dom/containerbox.css) · [앱 안의 조회](../../../../packages/cli/scripts/dom/containers.js)

macOS ARM64, Node 24.20.0, Rust 1.100.0, React 19.2.8을 사용했다. Vite 8.3.1과 Rspack 2.2.7로 프로덕션 문서 앱을 빌드했다. HeadlessChrome 159의 [배율 1](vite/chrome.json), [2.625](vite/chrome-2.625.json), [3](vite/chrome-3.json)에서 얻은 결과를 각각 웹, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator와 비교했다.

| 상태 | 바깥 내용 영역 | 안쪽 테두리 영역 | 안쪽 내용 영역 | 마지막 자식 |
| --- | --- | --- | --- | --- |
| 처음 | 240×160 | 180×128 | 140×88 | 72×18 |
| 축소 | 200×120 | 160×100 | 124×64 | 35×12 |
| 복원 | 240×160 | 180×128 | 140×88 | 72×18 |

처음에는 최대 너비, 축소 후에는 최소 너비와 높이가 적용된다. 안쪽의 네 변 패딩은 12px에서 10px이 된다. 테두리는 8px이다. 첫 자식의 100cqw와 25cqh는 140×22에서 124×16으로 바뀐다. 마지막 자식의 너비·높이 조건과 배경색이 함께 바뀐다. 정확히 140px과 88px에서 초과 조건까지 일치하면 비교에 실패한다.

- 여섯 앱에서 검사 버튼을 두 번씩 눌렀다. 매회 여섯 상자와 세 시점의 18행, 행마다 위치와 크기 네 값, 계산한 너비·높이와 배경색이 일치했다. [앱 비교기](../../../../packages/cli/scripts/dom/layout.jsx)는 수치 오차를 0.00001까지 허용하고 문자열은 정확히 비교한다.
- [Vite 웹](vite/web-run2.json) · [Android](vite/android-run2.json) · [iOS](vite/ios-run2.json)와 [Rspack 웹](rspack/web-run2.json) · [Android](rspack/android-run2.json) · [iOS](rspack/ios-run2.json)는 마지막 복원 뒤의 보고다. [화면](rspack/ios-run2.png)은 제출 장면의 중간 계산값을 직접 측정하지 않는다.
- Rust에서 높이 비율과 최소·최대 충돌, 테두리에 가려지는 0 크기, 절대·고정 위치에서 잘못된 비율 기준 거부를 확인했다. 첫 격리 작업 경로에는 이전 색상 비교 파일이 빠져 테스트를 빌드하지 못했다. 기준 파일을 복원하고 스타일 검사 359개가 통과했다. [이전 예제](../c21-size-2026-12-29/README.md)도 여섯 앱에서 18행이 두 번씩 일치했다. Flex·Grid, 일반 조상의 자동 높이와 실기기는 미검증이다.

```sh
cargo test --locked -p spinon-style
for b in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$b" "$ANDROID" "$IOS" "$IDB_SOCKET" "$b" containerbox
done
node packages/cli/scripts/verify-dom.mjs "$OUT" containerbox
```

전용 Android 가상 기기와 SPINON_SIM_DEVICE_SET의 Simulator를 지정한다. OUT은 빈 기존 폴더다. 마지막 명령에서는 이 문서의 폴더로 기록만 재검사할 수 있다.
