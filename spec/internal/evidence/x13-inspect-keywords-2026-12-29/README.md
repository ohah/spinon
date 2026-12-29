# X13 · 개발 세션의 CSS 값 53개

2026-12-29 · [비교 계획](../../../../plan/x13-inspect-keywords.md) · [전송과 조회](../../0113-document-inspect.md#키워드와-글꼴-굵기) · [수집](../../../../packages/cli/scripts/check-rules.mjs)

macOS ARM64, Rust 1.100.0, Node 24.20.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7. HeadlessChrome 159, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 각 번들러로 앱을 실행했다. 앱에서 [문단](vite/App.jsx)을 직접 선택하고 [최초 CSS](vite/before.css)를 [다음 CSS](vite/after.css)로 바꾼 뒤 이전 변경 번호가 거부되는지 검사하고 다시 선택했다.

- 수정 전 7623dbb7e에 수집 입력을 적용한 결과를 before에 보관했다. [브라우저 기준](before/vite/web-1.json)의 53개 중 [Android](before/vite/android-1.json)와 [iOS](before/rspack/ios-1.json)를 포함한 개발 도구의 여섯 앱에서는 30개를 읽었다. 첫 비교 코드에서 앞의 30개 키를 택하면 브라우저 도구가 정렬한 순서에 따라 다른 항목을 고르게 됐다. 해당 시도를 제외하고 이름으로 비교했다.
- 변경 전후 각각 여섯 앱의 두 장면에서 CLI와 MCP의 노드별·선택별 조회가 일치했다. 변경 후 [Chrome](vite/web-1.json)에서 읽은 48개 개별 속성과 5개 축약형이 [Android](vite/android-1.json)와 [iOS](vite/ios-1.json)에서도 일치했다. [교체 뒤](rspack/ios-2.json)에는 글꼴 굵기 700에서 400, 네 변의 모양 solid dashed dotted solid에서 dotted solid로 바뀐다. 이전 30개도 같은 값이다.
- [트리 경계 검사](../../../../packages/cli/test/inspect-keywords.test.mjs)는 두 경로에서 누락과 잘못된 번호를 구별하며 큰 웹 보고에서 키워드만 생략되는지 확인한다. [모바일 한도](../../../../crates/spinon-ffi/src/runtime_gpu/ffi/inspect/tests.rs)에서는 기존 정보가 65,456바이트를 채울 때 규칙과 대기열, 컨트롤을 보존한다. 실기기, 픽셀 일치나 합성 시간, 모든 CSS 속성에 대한 판정은 포함하지 않는다.

저장된 두 묶음의 입력과 응답을 다시 대조한다.

```sh
node packages/cli/scripts/verify-resolved-style.mjs spec/internal/evidence/x13-inspect-keywords-2026-12-29 --extended
```
