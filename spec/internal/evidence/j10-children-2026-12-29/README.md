# J10 · 문자열과 자식의 일괄 편집 비교

2026-12-29 · [계획](../../../../plan/j10-child-methods.md) · [0.1.0-draft 내부 명세](../../0156-dom-children.md) · [실행 입력](../../../../packages/cli/scripts/dom/children.js)

macOS ARM64, Node 24.20.0, Bun 1.4.2, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7에서 프로덕션 앱을 빌드했다. Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator와 HeadlessChrome 159를 사용했다. [Vite 기준](vite/chrome.json)과 [Rspack 기준](rspack/chrome.json)은 별도 표준 모드 문서에서 수집한 34행이 동일했다.

| 빌드 | 웹 | Android | iOS |
| --- | --- | --- | --- |
| Vite | [두 번째](vite/web-run2.json) | [두 번째](vite/android-run2.json) | [두 번째](vite/ios-run2.json) |
| Rspack | [두 번째](rspack/web-run2.json) | [두 번째](rspack/android-run2.json) | [두 번째](rspack/ios-run2.json) |

- 초기 화면과 두 번의 버튼 입력으로 앱 여섯 개에서 [화면 18개](rspack/ios-run2.png)를 수집했다. 변환 중 부모 변경, 중복된 노드와 자신의 위치, 자손의 이동, 빈 문자열 경계, 실시간·정적 목록과 다음 작업의 리스너까지 확인했다.
- 첫 Chrome 기준 실행은 일부러 가린 nodeType을 검사기가 다시 읽어 중단됐다. 결과를 확인할 때 textContent와 첫째·마지막 자식 참조를 읽도록 수정했다. 이어서 [Android 첫 차이](initial/2/android-run1.json)에서는 Document 전역이 없어 TypeError 자리에 ReferenceError를 받았다. 전역을 추가한 [다음 실행](initial/3/android-run1.json)에서는 문서 생성자가 [Chrome](initial/3/chrome.json)과 달랐다. 앱 문서가 Document를 상속하는 HTMLDocument가 되도록 고치고 상속 관계와 무단 생성을 추가로 검사했다.
- 모바일에서 문자열 128개와 합계 1,048,576 UTF-16 단위는 성공했다. 129개와 합계 한 단위 초과, 여러 노드 중 순환을 만드는 인수는 변경 번호 두 개와 기존 자식 관계를 보존했다. 이 거부 검사는 모바일에서만 실행한다. [Bun 대역 검사](../../../../examples/bootstrap/editing.test.ts)로 기준점, 제출 연산, 예약 부재, 단일 루트와 중간 거부를 구분했다. 실기기와 다른 브라우저는 검증하지 않았다.

```sh
for b in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$b" "$ANDROID" "$IOS" "$IDB_SOCKET" "$b" children
done
node packages/cli/scripts/verify-dom.mjs "$OUT" children
bun run test:js
```

두 기기는 전용 AVD와 SPINON_SIM_DEVICE_SET의 Simulator다. OUT은 비어 있는 기존 디렉터리다. 기록 재검사에는 OUT 대신 이 문서의 디렉터리를 지정한다.
