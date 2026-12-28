# C21·C06.6b · 기준 상자가 바뀌는 문서 앱

2026-12-29 · [계획](../../../../plan/c21-container-size.md) · [0.1.0-draft 명세](../../0157-container-size.md) · [CSS](../../../../packages/cli/scripts/dom/containers.css) · [앱 안의 비교](../../../../packages/cli/scripts/dom/containers.js)

macOS ARM64, Rust 1.100.0, React 19.2.8, Node 24.20.0, Vite 8.3.1과 Rspack 2.2.7의 문서 앱을 프로덕션 모드로 빌드했다. HeadlessChrome 159에서 수집한 배율 [1](vite/chrome.json)·[2.625](vite/chrome-2.625.json)·[3](vite/chrome-3.json)을 각각 웹, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator와 대조했다. 두 번들러의 같은 배율 Chrome 결과는 같았다.

| 빌드 | 웹 | Android | iOS |
| --- | --- | --- | --- |
| Vite | [두 번째](vite/web-run2.json) | [두 번째](vite/android-run2.json) | [두 번째](vite/ios-run2.json) |
| Rspack | [두 번째](rspack/web-run2.json) | [두 번째](rspack/android-run2.json) | [두 번째](rspack/ios-run2.json) |

- 화면 버튼을 두 번씩 눌렀다. 매번 초기·변경·복원 세 시점, 여섯 상자 각각의 좌표와 크기 네 값, 계산한 너비·높이와 배경색을 비교했다. 여섯 앱에서 모두 18행이 두 번 일치했다. 숫자는 앱의 [비교기](../../../../packages/cli/scripts/dom/layout.jsx)에서 0.00001 이내, 문자열은 정확히 같았다. 중간 시점은 제출된 장면의 JS 조회에 해당한다. [화면 캡처](rspack/android-run2.png)는 버튼을 누른 뒤 복원된 시점이다.
- 바깥 상자의 너비와 높이 240×160에서 200×120으로 바꾸니 안쪽 너비는 120에서 100, 첫 자식은 60×32에서 50×24가 됐다. 변수와 calc를 쓴 세 번째 자식 너비는 28에서 24, 이름과 세로 크기 조건을 쓴 마지막 상자는 72×28에서 35×24로 바뀌었다. 안쪽 너비가 110 미만이 되면서 마지막 상자의 배경색이 바뀌었다. 복원 시 모든 값이 초기와 같았다.
- 최초 Rust 비교에서 축약형이 UnknownProperty로 거부돼 [파서](../../../../vendor/stylo/PATCHES.md)의 축약형 설정을 함께 연결했다. 이전에는 크기를 묻는 조건도 항상 거부한 회귀 검사를 수정했다. 조건의 대상이 없을 때 내부 규칙은 적용하지 않고, 미지원 스타일 조건은 계속 거부한다. [단위 검사](../../../../crates/spinon-style/src/stylo_dom/cascade/container_relative_units_tests.rs)에서는 적합한 축이 없는 경우, 중첩 조건과 활성화된 미지원 선언, 오류 뒤 복구와 숨김을 확인했다. 설정 범위를 일반 HTML로 좁힌 뒤 두 번들러에서 다시 실행한 자료를 수록했다. 실기기와 유동 크기의 배분은 미검증이다.

```sh
cargo test --locked -p spinon-style --lib
for b in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$b" "$ANDROID" "$IOS" "$IDB_SOCKET" "$b" containers
done
node packages/cli/scripts/verify-dom.mjs "$OUT" containers
```

전용 AVD와 SPINON_SIM_DEVICE_SET의 Simulator를 지정한다. OUT은 빈 기존 디렉터리다. 마지막 명령은 이 문서의 디렉터리를 지정해 기록만 재검사할 수 있다.
