# J12 · 관찰자별 뷰포트 여백

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/j12-viewport-margin.md) · [명세](../../0145-layout-observers.md#뷰포트-여백) · [비교 코드](../../../../packages/cli/scripts/dom/margins.js) · [상자 배치](../../../../packages/cli/scripts/dom/margins.css)

## 비교 기준과 실행

macOS ARM64에서 [독립 입력](reference.mjs)을 HeadlessChrome 159의 [배율 1](oracle-margin-1.json), [2.625](oracle-margin-2.625.json), [3](oracle-margin-3.json)에서 두 번 실행해 같은 기록을 얻었다. 단위 없는 0과 다섯 값은 SyntaxError 12다. 음수 -1.5px는 -2px다. 기본 1280×633 화면의 위쪽 10%는 배율 1에서 63px, 배율 2.625에서 약 63.238px로 나타났다. 1e20px 같은 큰 수는 Chrome이 범위를 제한하지만 모바일은 거부한다.

- Node 24.20.0, React 19.2.8, Vite 8.3.1·Rspack 2.2.7의 프로덕션 문서 앱이다. 문법 18행과 관찰자 여덟 개의 처음·이동·복원 24행을 [배율별 Chrome](vite/chrome-2.625.json)에 대조했다. 각 관찰자에는 바깥 상자와 안쪽 자식을 차례로 등록했다. 뷰포트 크기에 따라 달라지는 값은 기본 뷰포트와의 차이를 소수 둘째 자리까지 비교했다. 다른 수치 허용 오차는 0.00001이다.
- 바깥 상자를 왼쪽으로 24px 내보냈다. 자식의 가로 영역은 -40~40px이고 조상 창은 -24~96px이다. 여백을 64px 늘리면 자식의 교차 영역은 -24~40px이다. 이때 80%가 보인다. 왼쪽을 40px 줄이면 너비 0인 접촉으로 판정하고 41px 줄이면 교차하지 않는다.
- [Vite 웹](vite/web-run2.json) · [Android](vite/android-run2.json) · [iOS](vite/ios-run2.json)와 [Rspack 웹](rspack/web-run2.json) · [Android](rspack/android-run2.json) · [iOS](rspack/ios-run2.json)에서 각 42행이 두 번 일치했다. Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator를 사용했다.
- 기존 중첩 스크롤을 개발용 검사 앱으로 다시 실행했다. [여섯 앱의 72단계와 색상 표본 29,808점](clip/results.jsonl)을 대조했다. 처음 세 행은 [이전 수정 전 기록](../j12-nested-intersection-2026-12-29/README.md)이다. 스크롤 중 같은 임계 구간에 머물 때 마지막 알림이 최종 위치와 다를 수 있다. [해제 후 재등록](clip/rspack/ios/stage-11.json)으로 75%를 확인했다.

## 실패와 재검사

[첫 Android 앱](before/android-run1.png)의 [19번 비교](before/android-run1.json)에서 바깥 영역은 넓어졌지만 자식의 교차 너비가 40px로 남았다. Rust가 조상 창을 뷰포트 안으로 먼저 잘라 전달하면 JS가 음수 영역을 복원할 수 없다. 이 실행에서 공용 빌드 경로의 Android Rust 정적 라이브러리는 직전 작업의 06시 58분 14초 산출물이었다. 변경한 소스의 파일 시각은 그보다 앞선 06시 55분 27초였다.

동일한 Rust 소스와 앱 입력에서 컴파일을 다시 실행해 07시 03분 31초에 다른 라이브러리가 생성된 뒤 [64px](vite/android-run1.json)로 일치했다. Android 라이브러리의 SHA-256은 3c568d7febc6a40368d7a1e399db2b673432af87cc9457c76d769931b53ef2c6에서 f25f770002bf0a3644f9df547ea26c22b85f16afd1f82c351c253e4c81f26d83으로 바뀌었다. 작업 복사본을 전환할 때 기존 빌드 결과와 섞이지 않도록 독립된 Cargo 출력 경로를 사용할 수 있다.

Rust의 조상 창과 장면 조회 3개, JS 25개를 통과했다. 기존 1px 거부 검사를 유효한 1px와 잘못된 1em으로 구분했다. 화면을 32×16으로 줄인 모의 장면에서는 높이도 줄어 50% 경계를 한 번 통과하는 것으로 기대값을 고쳤다. 명시한 루트, 스크롤 여백 변경, 둥근 잘림, 실기기와 장기 성능은 남아 있다.

## 재현

빈 폴더 두 개를 REFERENCE와 OUT에 지정한다. 새로 실행할 때는 전용 AVD와 SPINON_SIM_DEVICE_SET의 Simulator를 사용한다.

```sh
p=spec/internal/evidence/j12-viewport-margin-2026-12-29
node "$p/reference.mjs" "$REFERENCE"
for b in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$b" "$ANDROID" "$IOS" "$IDB_SOCKET" "$b" margins
done
node packages/cli/scripts/verify-dom.mjs "$OUT" margins
node packages/cli/scripts/verify-dom.mjs "$p" margins
tmp=$(mktemp -d)
cp -R "$p/clip/." "$tmp/"
cp -R spec/internal/evidence/j12-nested-intersection-2026-12-29/before "$tmp/"
node packages/cli/scripts/clip/verify.mjs "$tmp" | cmp - "$p/clip/results.jsonl"
```
