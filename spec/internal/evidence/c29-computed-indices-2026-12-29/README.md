# C29 · 계산 스타일의 이름과 번호

2026-12-29 · 0.1.0-draft · [실행 기준](../../../../plan/c29-computed-indices.md) · [지원하는 이름](../../0142-layout-read.md#이름과-번호-조회) · [앱 입력](../../../../packages/cli/scripts/dom/indices.js) · [스타일](../../../../packages/cli/scripts/dom/computed.css)

## 이름을 나열하는 범위

표준 모드 HeadlessChrome 159에서 [독립 입력](index-oracle.mjs)을 두 번 실행해 [같은 목록과 서술자](chromium.json)를 얻었다. 이 웹 입력에서 전체 길이는 480이다. 인라인 선언은 5개, 문서에 붙이지 않은 요소의 계산 스타일은 0개였다. 번호에 대입하거나 값을 다시 정의하면 성공을 반환하더라도 스타일의 이름은 그대로다. 존재하는 번호의 삭제는 거부됐다.

모바일은 CSSOM 조회로 제공하던 28개 이름 중 축약형 4개를 제외한 개별 이름 24개를 이 상자에서 열거한다. 앱은 웹에서도 28개에 해당하는 항목만 골라 순서와 값을 비교한다. 전체 번호 목록에서 length와 이름 개수의 일치, 번호의 포함 여부, item과 동일성 및 서술자를 따로 확인한다. [추가 JS 검사](../../../../examples/bootstrap/app.test.ts)에서 이름이 일부만 있는 장면과 대기·분리·복원 상태를 확인했다.

## 문서 앱 비교

macOS ARM64에서 Node 24.20.0, React 19.2.8로 Vite 8.3.1과 Rspack 2.2.7 프로덕션 앱을 각각 빌드했다. Chrome 159의 배율 [1](vite/chrome.json), [2.625](vite/chrome-2.625.json), [3](vite/chrome-3.json)을 웹, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator와 비교했다.

- [Vite 웹](vite/web-run2.json) · [Android](vite/android-run2.json) · [iOS](vite/ios-run2.json)와 [Rspack 웹](rspack/web-run2.json) · [Android](rspack/android-run2.json) · [iOS](rspack/ios-run2.json)에서 27행이 앱마다 두 번 일치했다. 같은 계산 객체를 유지한 채 초기·변경·복원 때 각 7행, 인수·분리·인라인 선언의 순회와 제거 등 6행이다.
- 이전에는 계산 스타일의 length와 item에 빈 목록을 썼다. 새 목록은 한 번의 열거 요청마다 장면에 값이 있는지 검사하고 이름을 정렬한 순서로 읽는다. 값이 없는 여백도 빈 문자열을 반환하게 했다. 인라인 선언은 속성을 추가한 순서를 유지한다. 읽는 도중 선언을 제거했을 때 반복자가 현재 길이에서 끝나는지도 확인했다.
- 브라우저가 열거한 나머지 개별 속성, 사용자 지정 속성, 스타일시트 변경, 고빈도 순회의 비용과 실기기는 확인하지 않았다.

```sh
p=spec/internal/evidence/c29-computed-indices-2026-12-29
node "$p/index-oracle.mjs" "$OUT/chromium.json"
for b in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$b" "$ANDROID" "$IOS" "$IDB_SOCKET" "$b" indices
done
node packages/cli/scripts/verify-dom.mjs "$OUT" indices
```

OUT은 빈 폴더다. 새로 실행할 때는 전용 가상 기기와 SPINON_SIM_DEVICE_SET을 지정한다. 마지막 명령에 이 문서의 폴더를 지정하면 저장 기록을 재검사한다.
