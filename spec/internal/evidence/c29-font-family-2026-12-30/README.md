# C29 · 글꼴 목록의 조회와 변경

2026-12-30 KST · 0.1.0-draft · [판정 기준](../../../../plan/c29-font-family.md) · [계산 목록](../../0142-layout-read.md#글꼴-목록) · [인라인 변경](../../0153-inline-style.md#글꼴-목록)

## 조건과 재현

macOS arm64, Chrome 159.0.8154.113, Android 17 ARM64 AVD와 iOS 26.2 Simulator에서 React 19.2.8 문서 앱을 실행했다. 배율은 각각 1, 2.625, 3이다. Vite 8.3.1과 Rspack 2.2.7의 프로덕션 출력에 [입력](../../../../packages/cli/scripts/dom/families.js)과 [스타일](../../../../packages/cli/scripts/dom/families.css)을 넣었다. 각 앱에서 처음 화면과 검사 버튼을 두 번 누른 결과를 남겼다. JSON은 브라우저 기준, 앱 입력·파일 해시와 기기 정보, 단계별 관찰값이다. PNG는 해당 단계의 화면이다.

- [변경 전 Vite](before/vite/chrome.json)는 df176d977에 비교 입력만 추가했다. 웹은 두 번 모두 일치했다. [Android](before/vite/android-run1.json)와 [iOS](before/vite/ios-run1.json)는 두 번 모두 첫 계산 목록에서 빈 문자열과 두 개의 undefined를 돌려줬다. JSON 배열에서는 undefined가 null로 남는다.
- [변경 후 Vite](vite/chrome.json)와 [Rspack](rspack/chrome.json)은 세 플랫폼에서 매번 35행이 일치했다. 상속, 변경, 복원과 2,075 UTF-16 단위 이름을 대조했다. 인용 안의 쉼표와 연속 공백, 한글·이모지, 이스케이프, 우선순위와 잘못된 대입 뒤의 값도 포함한다.
- [패키지 대조](payload.json)에서 변경 전후 Vite의 JS·소스 맵·HTML과 Android DEX의 해시가 같았다. 수집 시 Android 공유 라이브러리와 iOS 실행 파일에서 각 앱의 JS와 HTML이 정확히 한 번씩 들어 있는지 확인했다. 실행 파일 자체는 저장소에 넣지 않는다. 재검사에서는 기록한 해시를 빌드 내역과 대조한다.
- 인라인 선언 27행, 번호와 순회 27행, 키워드와 숫자 28행을 같은 두 번들러와 세 플랫폼에서 각각 두 번 재검사했다. 배율별 Chrome 기준은 12월 29일의 각 원본과 바이트 단위로 비교했다. 실제 기기, 글꼴 파일 선택과 글리프, 전체 CSSOM이나 미지정 초기 글꼴의 플랫폼 일치는 판정하지 않는다.

저장소 루트에서 실행한다. 앱 재실행에는 비어 있는 출력 경로와 Android 일련번호, iOS 시뮬레이터 식별자, idb 소켓이 필요하다. 마지막 인자는 families, inline, indices, keywords 중 하나다. 변경 전 비교에는 df176d977의 제품 코드에 현재 검사 입력과 스크립트를 두고 Vite에서 마지막에 `--before-families`를 덧붙인다.

```sh
node packages/cli/scripts/check-dom.mjs "$out" "$android" "$ios" "$socket" vite families
dir=spec/internal/evidence/c29-font-family-2026-12-30
node packages/cli/scripts/verify-dom.mjs "$dir" families
node packages/cli/scripts/dom/verify-families.mjs "$dir"
for kind in inline indices keywords; do
  node packages/cli/scripts/verify-dom.mjs "$dir/$kind" "$kind"
done
```
