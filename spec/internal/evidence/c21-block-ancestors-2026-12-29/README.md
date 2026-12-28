# C21·C06.6b · 일반 블록 안의 기준 상자

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/c21-block-ancestors.md) · [비율의 기준과 단위의 기준](../../0157-container-size.md#일반-블록을-거친-계산) · [문서 앱 CSS](../../../../packages/cli/scripts/dom/containerflow.css)

macOS ARM64, Node 24.20.0, Rust 1.100.0, React 19.2.8 환경이다. Vite 8.3.1과 Rspack 2.2.7로 프로덕션 앱을 빌드했다. HeadlessChrome 159의 배율 [1](vite/chrome.json), [2.625](vite/chrome-2.625.json), [3](vite/chrome-3.json) 기준으로 웹, Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator를 대조했다.

| 위치와 크기 | 처음 | 축소 | 복원 |
| --- | --- | --- | --- |
| 일반 블록의 내용 너비 | 240 | 200 | 240 |
| 기준 상자의 테두리 너비·높이 | 192×120 | 160×96 | 192×120 |
| 기준 상자의 내용 너비·높이 | 152×80 | 124×60 | 152×80 |
| 첫 자식의 너비·높이 | 152×20 | 124×15 | 152×20 |
| 마지막 자식의 너비 | 72 | 35 | 72 |

- 바깥의 일반 블록이 안쪽 상자의 비율 기준이다. 바깥 블록을 크기 조건 대상에도 등록하면 안쪽의 5% 패딩이 사라져 일치하지 않는다. 안쪽 상자의 너비가 150px을 넘는지에 따라 마지막 자식의 너비가 바뀐다. 높이가 80px인 조건으로 세 번째 자식의 배경색도 바뀐다.
- [Vite 웹](vite/web-run2.json) · [Android](vite/android-run2.json) · [iOS](vite/ios-run2.json) 및 [Rspack 웹](rspack/web-run2.json) · [Android](rspack/android-run2.json) · [iOS](rspack/ios-run2.json)에서 검사 버튼을 두 번씩 눌러 각각 18행이 일치했다. [대조 코드](../../../../packages/cli/scripts/dom/containers.js)에서 모든 상자의 위치와 크기는 오차 0.00001까지, 계산 스타일의 너비·높이와 배경색 문자열은 정확히 비교했다. [화면](vite/android-run2.png)은 복원 후 상태다.
- 변경 전 Rust 검사에서 일반 블록을 거친 비율과 문서 루트의 초기 크기 두 사례가 거부됐다. [수정 뒤](../../../../crates/spinon-style/src/stylo_dom/cascade/container_relative_units_tests.rs) 크기 단위 17개와 이를 포함한 스타일 361개가 통과했다. 조각의 바깥 크기, 자동 높이, Flex와 Grid에서 근거가 없는 크기는 거부한다. 웹만 실행하는 임시 경로에 새 입력이 빠져 처음에는 명령이 거부됐다. 입력을 포함한 동일한 복사본으로 다시 실행했다.
- 기존 기준 상자 18행, 테두리 상자 18행, 교차 여백 42행도 두 번들러와 세 환경에서 각각 두 번 통과했다. 글꼴·스크롤바에 따른 경계, 일반 내재 크기와 실기기는 미검증이다.

```sh
cargo test --locked -p spinon-style
for b in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$b" "$ANDROID" "$IOS" "$IDB_SOCKET" "$b" containerflow
done
node packages/cli/scripts/verify-dom.mjs "$OUT" containerflow
```

새로 실행할 때는 전용 가상 기기와 SPINON_SIM_DEVICE_SET, 빈 OUT 폴더를 사용한다. 저장된 기록만 확인하려면 마지막 명령에서 OUT에 이 문서의 폴더를 지정한다.
