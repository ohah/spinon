# S06·S10 · 개발 카운터 비교

2026-12-28 · 0.1.0-draft · [계약](../../0136-css-counter.md) · [입력과 허용 오차](../../../../plan/s10-css-counter.md) · [수집](../../../../packages/cli/scripts/check-css-counter.mjs) · [재검사](../../../../packages/cli/scripts/verify-css-counter.mjs)

Node 24.20.0·React 19.2.8의 같은 문서 앱을 Chrome 159, Android 17 API 37 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 실행했다. 프로젝트를 새 경로에 복사하고 각 대상의 dev에서 보고한 JS 해시를 같은 입력의 별도 빌드와 대조했다. 모바일은 실제 기기와 분리한 전용 가상 기기다.

```sh
for bundler in vite rspack
do
  mkdir -p "$OUT/$bundler"
  node packages/cli/scripts/check-css-counter.mjs "$OUT/$bundler/web" "$bundler" web
  node packages/cli/scripts/check-css-counter.mjs "$OUT/$bundler/android" "$bundler" android "$AVD"
  node packages/cli/scripts/check-css-counter.mjs "$OUT/$bundler/ios" "$bundler" ios "$UDID" "$IDB_SOCKET"
done
node packages/cli/scripts/verify-css-counter.mjs "$OUT"
node packages/cli/scripts/verify-css-counter.mjs spec/internal/evidence/s10-css-counter-2026-12-28
```

|빌드|Chrome|Android|iOS|
|---|---|---|---|
|Vite 8.3.1|[빌드](vite/web/build.json) · [마지막 화면](vite/web/disabled.png)|[빌드](vite/android/build.json) · [마지막 화면](vite/android/disabled.png)|[빌드](vite/ios/build.json) · [마지막 화면](vite/ios/disabled.png)|
|Rspack 2.2.7|[빌드](rspack/web/build.json) · [마지막 화면](rspack/web/disabled.png)|[빌드](rspack/android/build.json) · [마지막 화면](rspack/android/disabled.png)|[빌드](rspack/ios/build.json) · [마지막 화면](rspack/ios/disabled.png)|

- 각 대상 폴더의 zero → one → two → disabled 순서로 JSON과 PNG를 남겼다. 가운데 좌표에 마우스 또는 OS 입력을 보내면 두 차례 문서 조회에 성공해 0 → 1 → 2로 바뀌었다. 마지막 비활성 입력에서는 모두 2를 유지했다. 모바일은 이 입력 후 추가 제출 결과가 관찰됐다. JS 상태 변경과 화면 제출 횟수는 일대일이 아니다.
- Chrome의 getBoundingClientRect 및 getComputedStyle과 조사 결과를 대조했다. 24단계에서 다섯 상자씩 총 120개, 배율 환산 후 각 좌표의 최대 절대 차이는 0 CSS px였다. Android의 배율은 2.625, iOS는 3이다. 글꼴 크기는 제목 22·횟수 20·버튼 18이고 글자색, 카드 여백, 제목 아래 간격과 버튼의 세 가지 배경색이 일치했다. 배경을 지정하지 않은 행의 조사 결과는 [Chrome](vite/web/zero.json)에서 투명 RGBA, [Android](vite/android/zero.json)와 [iOS](vite/ios/zero.json)에서 null이었다. 캡처의 픽셀 일치는 측정하지 않았다.
- 재검사는 대상별 독립 프로세스에서 앱 코드, 소스맵과 HTML을 다시 생성한다. 18개 파일의 크기·해시를 대조하고 각 대상에서 React DOM과 모바일 reconciler가 섞이지 않는지 확인했다. 최초 재검사에서 Rspack은 [실제 경로 순서](../../../../packages/cli/src/rspack.mjs)가 바뀌어 모듈 목록 순서가 달랐다. 보고서의 원래 순서를 보존하고, 재검사에서는 [프로젝트 경계 대조](../../../../packages/cli/scripts/framework-dependencies.mjs)처럼 정규 이름을 정렬해 중복까지 비교했다. 파일 해시와 화면 순서는 그대로 대조한다.
