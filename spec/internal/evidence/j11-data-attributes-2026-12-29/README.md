# J11·R01 · 사용자 데이터 속성의 변경과 화면 반영

2026-12-29 · 0.1.0-draft · [비교 계획](../../../../plan/j11-data-attributes.md) · [범위와 오류](../../0158-dom-dataset.md) · [실행 입력](../../../../packages/cli/scripts/dom/dataset.js)

## 프레임워크 어댑터

macOS ARM64, Node 24.20.0에서 [React](../../../../packages/react/test/document.test.mjs), [Vue](../../../../packages/vue/test/document.test.mjs), [Svelte](../../../../packages/svelte/test/document.test.mjs) 각각 p 요소의 data-user-id를 전달했다. 변경 전에는 세 경우 모두 지원하지 않는 속성이라는 TypeError로 실패했다. 입력 범위를 넓힌 뒤 같은 노드의 값 변경과 제거, data-spinon-source 거부를 포함해 문서 검사 46개가 통과했다. React에서는 이전 플랫폼·도구용 이름과 잘못된 값, 길이 초과도 거부했다. Svelte는 실제 컴파일러를 거쳤다. 호스트가 받은 변경 묶음을 읽은 결과다.

[모의 문서](../../../../examples/bootstrap/editing.test.ts)는 구현 전 dataset이 undefined여서 실패했다. 구현 후 기록한 대입과 삭제, 잘못된 키와 쓰기 거부 뒤의 값 유지, 설정 불가 요청 거부를 확인했다.

## 웹·모바일 React 앱

React 19.2.8, Vite 8.3.1과 Rspack 2.2.7 프로덕션 빌드에서 HeadlessChrome 159.0.8154.113, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator의 여섯 앱을 실행했다. 배율 [1](vite/chrome.json), [2.625](vite/chrome-2.625.json), [3](vite/chrome-3.json) 각각에서 기준을 수집했다. 앱마다 두 번 실행해 24개 항목이 일치했다. [Android 화면](vite/android-run2.png) · [iOS 화면](rspack/ios-run2.png)

- 분리한 요소에서 연속 하이픈과 숫자·빈 키, 대문자 변환, 상속 프로퍼티와 같은 이름, 심벌, 값 변환 중 예외와 재진입, 복제와 삭제를 비교했다. 선언의 순서와 참조 동일성도 포함한다.
- React가 작성한 요소는 처음 얻은 dataset 객체에서 start→next→start로 바뀌고 data-active가 추가됐다가 삭제됐다. 속성 선택자에 따라 조회한 상자의 너비와 계산값은 128→96→128 CSS px였다. 모바일에서는 DOM에서 직접 값을 바꾸거나 제거하려 할 때 InvalidCharacterError가 발생하고 원래 값이 유지됐다.
- Chrome에서 명시적으로 configurable을 false로 둔 속성 정의는 일반 문자열 속성으로 반영됐다. 모바일은 해당 정의를 거부한다. 이 차이는 공통 24개 항목에서 제외했다. Vue·Svelte의 OS 입력, 실제 기기와 모든 브라우저의 특수 프로퍼티 규칙은 확인하지 않았다.

```sh
node --test packages/react/test/document.test.mjs packages/vue/test/document.test.mjs packages/svelte/test/document.test.mjs
bun run test:js
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j11-data-attributes-2026-12-29 dataset
```

## 전체 시나리오 재검사

[비동기 앱 재수집](../j11-data-async-2026-12-29/README.md)을 포함해 13개 시나리오에서 2313개 파일과 검사 41건을 대조했다. [재현](replay.json)은 성공했고 [엄격 검사](strict.json)는 종료 코드 2다. 모바일 기본 글꼴 두 건과 웹의 기본 탭 대체 한 건이 달라 통과 27, 실패 3, 부분 3, 차단 5, 해당 없음 1이다.
