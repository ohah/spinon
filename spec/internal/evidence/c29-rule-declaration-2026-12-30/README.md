# C29 · 규칙의 선언과 선택자 변경

2026-12-30 KST · 0.1.0-draft · [계획과 입력](../../../../plan/c29-rule-declaration.md) · [내부 계약](../../0161-stylesheet-list.md#규칙의-선언과-선택자) · [적합성 재검사](../x16-rule-declaration-2026-12-30/README.md)

## 앱에서의 변경

macOS arm64에서 Chrome 159 표준 모드, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7을 사용했다. 모바일은 Android 17 ARM64 AVD와 iOS 26.2 Simulator다.

- [앱의 16행](../../../../packages/cli/scripts/dom/rulestyle.js)을 배율 1, 2.625, 3의 [Chrome 기준](vite/chrome.json)과 비교했다. 722f794b2의 Vite 앱에서 웹은 두 번 일치했고 [Android](before/vite/android-run2.json)와 [iOS](before/vite/ios-run2.json)는 두 번 모두 규칙 선언 누락으로 실패했다. 변경 후 두 번들러의 세 플랫폼에서 실제 앱의 검사 버튼을 두 번씩 눌렀다.
- 마지막에 넣은 규칙으로 91px이던 상자가 width를 직접 쓰면 82px이 됐다. 선택자를 교체하면 128px, 다시 일치하면 82px, React가 클래스를 바꾸면 96px이었다. 중요 선언으로 67px, 제거하면 96px이었다. 클래스를 복원하며 rule.style에 문자열을 대입해 74px, cssText로 다시 바꿔 106px, 규칙을 삭제해 128px이 됐다. 모바일에서 읽은 너비는 제출 후의 getComputedStyle 결과다. style 요소 본문과 규칙 선언의 참조가 유지됐다.
- [앱 해시](payload.json)는 Android APK의 classes.dex와 libcounter.so, iOS 앱 실행 파일, 각 입력의 SHA-256이다. 모바일 실행 파일에서 app.js와 shell.html 원문을 한 번씩 확인했다. 변경 전후 Vite 앱은 설치 식별자를 제외한 빌드 기록이 같았다.

## 문서와 회귀 검사

- [문서 입력](../../../../tools/css-reference/cssom-sheets/declaration.js)은 같은 HTML과 JS를 제품 V8 세션에 전달한다. [변경 전](native-before.json) 두 모바일은 첫 행에서 style이 없었다. [변경 뒤](native.json)에는 연결·열거·삭제·인수 변환과 이름공간을 포함한 25행이 Chrome과 같았다. 별도의 [경계 입력](native-edges.json) 9행과 기존 [삽입·삭제](native-edit.json) 26행, [연결 수명](native-list.json) 26행, [번호 변환](native-reentry.json) 4행을 각각 두 번 확인했다. 이 세션은 화면을 제출하지 않는다.
- 삽입·삭제 15행, 시트 조회 13행, 인라인 선언 27행, 계산값 번호 27행도 같은 방식으로 앱을 빌드해 각 환경에서 두 번씩 실행했다. 브라우저 기준은 각 이전 결과와 바이트 단위로 같았다. 전체 일괄 입력의 새 실행은 포함하지 않는다.

## 재현

두 모바일의 c04-runtime-gpu 릴리스 라이브러리, V8·NDK와 agent-browser를 준비한다. SPINON_SIM_DEVICE_SET, CARGO_TARGET_DIR, SPINON_V8_DIR, ANDROID_SDK_ROOT를 지정하고, 실행마다 새 출력 경로를 사용한다. 앱은 vite와 rspack으로 반복한다. 변경 전 비교에는 722f794b2 제품과 현재 도구를 사용한다. Vite 앱에는 --before-declaration, 선언 문서에는 --declaration 뒤에 --before를 덧붙인다.

```sh
node packages/cli/scripts/check-dom.mjs "$appOut" "$android" "$ios" "$socket" vite rulestyle
node tools/css-reference/cssom-sheets/capture.mjs "$declarationOut" "$android" "$ios" --declaration
node tools/css-reference/cssom-sheets/capture.mjs "$edgesOut" "$android" "$ios" --declaration-edges
node tools/css-reference/cssom-sheets/capture.mjs "$editOut" "$android" "$ios" --edit
node tools/css-reference/cssom-sheets/capture.mjs "$listOut" "$android" "$ios"
node tools/css-reference/cssom-sheets/capture.mjs "$reentryOut" "$android" "$ios" --reentry
```

전체 체크아웃에서 기록을 재검사한다.

```sh
dir=spec/internal/evidence/c29-rule-declaration-2026-12-30
node tools/css-reference/cssom-sheets/verify-declaration.mjs "$dir"
node packages/cli/scripts/verify-dom.mjs "$dir" rulestyle
for kind in ruleedit sheets inline indices; do
  node packages/cli/scripts/verify-dom.mjs "$dir/$kind" "$kind"
done
```

## 변경 후 검토

- 처음 두 모바일에서 선언의 문자열 태그는 Object였다. Chrome에서 요소의 선언과 규칙의 선언, 계산값에 모두 CSSStyleDeclaration을 확인하고 태그를 수정했다. 초기 규칙에서 중요 선언이 뒤로 옮겨지는 문제도 발견했다. 기존 규칙을 읽을 때는 파서가 반환한 순서를 보존하고 전체 선언을 대입할 때는 새로 파싱한다.
- [파서](../../../../crates/spinon-style/src/stylesheet_registry/cssom.rs)에서 등록하지 않은 접두어와 뒤따르는 블록을 거부했다. 문자열 안의 중괄호와 중첩 부분을 구별했다. 부모 선언을 비우면 자식 규칙이 남았다. 삭제 뒤 처음 읽은 규칙의 선언도 읽을 수 있었다.
- [문서 조회](../../../../crates/spinon-runtime/src/host/document/query/sheet_tests.rs)에서 출력 버퍼 부족과 재시도, 잘못된 모드와 노드, 입력 크기 초과 뒤 문서와 사용량을 확인했다. [검사기 테스트](../../../../tools/conformance/check.test.mjs)는 모든 배율의 너비를 같이 바꾼 경우와 소유 관계, 초기 순서, 중첩 보존, 변경 전 실패, 기존 입력과 앱 해시의 변조를 구분한다.
- 생성자와 외부 시트, 중첩 규칙 객체의 직접 편집, 전체 CSS 직렬화, 대형 시트의 성능과 실기기 동작은 이번 판정 범위 밖이다.
