# J10 · 한 문서 안에서 복사하고 다시 연결하기

2026-12-29 · 0.1.0-draft · [사전 기준](../../../../plan/j10-document-nodes.md) · [동작과 한도](../../0154-dom-copy.md) · [비교 입력](../../../../packages/cli/scripts/dom/owners.js)

## 비교한 동작

- 메서드가 없던 모바일 구현에서 [모의 호스트](../../../../examples/bootstrap/editing.test.ts)의 신규 두 검사가 실패했다. 추가 뒤 기존 검사와 합해 37개가 통과했다. 묶음 한도를 넘으면 제출하지 않고, 제출이 거부되면 새 사본의 루트 등록을 해제한다. 기존 자식을 떼어 내는 요청은 추가 번호를 예약하지 않는다.
- Chrome 159에서 importNode의 두 번째 인수를 생략하면 자식을 복사하지 않는다. null과 빈 객체는 자식까지 복사한다. 옵션의 customElementRegistry를 selfOnly보다 먼저 읽는다. 순서, 예외와 읽는 도중 생긴 변경을 비교했다. 복사본에 원본 리스너와 JS 전용 값이 없고, 텍스트·스타일·속성을 바꿔도 원본이 유지됐다.
- adoptNode는 기존 객체, 자손과 리스너를 보존했다. 부모의 자식 목록과 형제 관계가 즉시 바뀌고 재삽입 뒤에도 원래 객체를 얻었다. 덮어쓴 removeChild와 cloneNode는 실행하지 않았다. 문서 자체, 인수가 빠진 호출과 잘못된 수신자의 예외도 대조했다.

## 실행 환경

macOS ARM64, Node 24.20.0, Bun 1.4.2와 React 19.2.8을 사용했다. Vite 8.3.1과 Rspack 2.2.7의 웹, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator 앱 여섯 개에서 23행씩 두 번 확인했다. [사전 브라우저 결과](vite/chrome.json)는 두 번들러에서 따로 수집한 기준과 동일하다. [Android](vite/android-run2.json) · [iOS](rspack/ios-run2.json) · [웹](rspack/web-run2.json)

```sh
bun run test:js
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-document-nodes-2026-12-29 owners
```

다른 문서·실행 환경의 노드, 사용자 정의 요소 레지스트리와 문서 조각, 프레임워크 소유 트리의 동시 변경 및 실기기는 확인 범위 밖이다.
