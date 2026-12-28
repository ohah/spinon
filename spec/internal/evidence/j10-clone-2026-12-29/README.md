# J10 · 분리 복제와 구조 비교 결과

2026-12-29 · [사전 판정](../../../../plan/j10-clone.md) · [내부 계약](../../0154-dom-copy.md) · [공통 입력](../../../../packages/cli/scripts/dom/clone.js)

macOS ARM64, Node 24.20.0, Bun 1.4.2, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7에서 CLI 프로덕션 앱을 빌드했다. Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator와 HeadlessChrome 159를 사용했다. [Vite 기준](vite/chrome.json)과 [Rspack 기준](rspack/chrome.json)의 관찰값 31행이 같았다.

| 빌드 | 첫 검사 | 다시 검사 | 화면 |
| --- | --- | --- | --- |
| [vite web](vite/web-build.json) | [값](vite/web-run1.json) | [값](vite/web-run2.json) | [캡처](vite/web-run2.png) |
| [vite android](vite/android-build.json) | [값](vite/android-run1.json) | [값](vite/android-run2.json) | [캡처](vite/android-run2.png) |
| [vite ios](vite/ios-build.json) | [값](vite/ios-run1.json) | [값](vite/ios-run2.json) | [캡처](vite/ios-run2.png) |
| [rspack web](rspack/web-build.json) | [값](rspack/web-run1.json) | [값](rspack/web-run2.json) | [캡처](rspack/web-run2.png) |
| [rspack android](rspack/android-build.json) | [값](rspack/android-run1.json) | [값](rspack/android-run2.json) | [캡처](rspack/android-run2.png) |
| [rspack ios](rspack/ios-build.json) | [값](rspack/ios-run1.json) | [값](rspack/ios-run2.json) | [캡처](rspack/ios-run2.png) |

- 여섯 앱에서 초기 상태와 두 번의 실제 버튼 입력을 확인했다. 원본의 클래스와 글이 복사본 수정 뒤에도 남았다. 복사본에서 보낸 이벤트는 원본 리스너를 호출하지 않았다. 속성 추가 순서가 다른 노드는 같았고 글을 쪼갠 두 Text는 합치기 전까지 하나의 Text와 달랐다. 고립된 서로게이트, 덮어쓴 JS getter, 다음 작업에서의 객체 동일성도 대조했다.
- [Rust 검사](../../../../crates/spinon-runtime/src/host/document/query/structure_tests.rs)는 이름 조회 버퍼 재협상, UTF-16 차이, ID 소진과 거부 후 재사용을 확인했다. [Bun 모의 호스트](../../../../examples/bootstrap/editing.test.ts)에서 깊이 128, 256연산, 문자열 합계 한도와 각 초과를 구별했다. 등록 충돌, 변경 거부, 문서 복제 오류를 확인했다. 첫 격리 빌드에는 경로 의존성과 환경 fixture가 빠져 해당 원본을 복사한 뒤 재실행했다. Rust 문서 테스트 60개, Bun 19개와 기존 편집 입력 38행의 여섯 앱 재실행이 통과했다.
- 분리된 일반 요소·Text에 대한 비교다. 화면의 일치 문구는 내장된 JS가 기준과 비교한 결과다. 실제 폼 값 복사, 웹 전체 문서 복제나 특수 요소, 실기기 적합성을 판정하지 않는다.

전용 AVD와 Simulator를 준비하고 SPINON_SIM_DEVICE_SET과 IDB_SOCKET을 지정한다. 새 출력 폴더를 사용한다.

```sh
for b in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$out/$b" "$avd" "$sim" "$IDB_SOCKET" "$b" clone
done
node packages/cli/scripts/verify-dom.mjs "$out" clone
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-clone-2026-12-29 clone
cargo test --locked -p spinon-runtime --lib -- host::document::
bun run test:js
```
