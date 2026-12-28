# J10·J11 · 속성 이름과 토글

2026-12-29 · 0.1.0-draft · [비교 계획](../../../../plan/j10-attribute-order.md) · [속성 목록](../../0154-dom-copy.md#속성-목록) · [앱 입력](../../../../packages/cli/scripts/dom/attributes.js)

## 수정 전후

Chrome 159는 title을 class보다 먼저 넣은 요소의 사본에서 title, class 순서로 읽었다. 수정 전 모바일 복제 경로에서는 키 순서인 class, title로 나왔다. 속성 256개가 있는 요소의 이름을 읽으려 하면 복제 한도에 걸려 거부됐다. 이름 열거와 토글 메서드도 없었다.

[문서 조회 검사](../../../../crates/spinon-runtime/src/host/document/query/structure_tests.rs)에서 수정 전 세 건이 실패했다. 수정한 뒤 네 건이 모두 통과했다. title의 값을 바꿀 때는 제자리에 남고 지웠다가 다시 넣으면 class 다음으로 이동한다. 같은 묶음의 마지막 요청이 잘못된 노드에 쓰면 순서와 문서 변경 번호 모두 유지된다. 순서만 달라진 요소끼리 구조 동등성이 유지된다. [모의 호스트](../../../../examples/bootstrap/editing.test.ts)에서 쓰기 없이 결과가 정해지는 경우와 거부 후 값 유지도 확인했다.

## 앱 실행

macOS ARM64, Node 24.20.0, React 19.2.8, Vite 8.3.1, Rspack 2.2.7 프로덕션. HeadlessChrome 159.0.8154.113의 표준 모드와 Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 앱 여섯 개의 초기 화면과 각 두 차례 버튼 입력을 확인했다. 모든 앱에서 [25개 항목](vite/chrome.json)이 일치했다. [Android](vite/android-run2.png)와 [iOS](rspack/ios-run2.png) 화면에 비교한 행 수와 실행 회차가 표시된다.

- 같은 값의 강제 유지, 거짓·참·undefined의 구별, 이름 변환 중 변경과 예외를 확인했다. 사용자 프로퍼티로 공개 메서드를 덮어써도 기존 속성을 조회하고 수정할 수 있다.
- 모바일 앱에서는 React가 작성한 버튼에서 쓰기 없는 요청만 성공하고 추가 시도는 InvalidCharacterError로 거부됐다. 속성이 256개인 요소는 전체 이름을 읽고 복제할 때 QuotaExceededError가 난 뒤에도 같은 길이를 유지했다.
- Chrome은 숫자로 시작하는 이름 등 모바일에서 거부하는 이름도 허용한다. 공통 검사에는 양쪽에서 지원하는 이름과 공백 오류만 넣었다. HTML 구문 분석 단계, 이름공간과 전체 NamedNodeMap, 실기기는 확인하지 않았다.

```sh
cargo test --locked -p spinon-runtime --lib structure_tests
bun run test:js
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-attribute-order-2026-12-29 attributes
```
