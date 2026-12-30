# C29 · 생성한 시트의 교체와 문서 적용

2026-12-31 KST · 0.1.0-draft · [비교 계획](../../../../plan/c29-constructed-sheets.md) · [내부 계약](../../0161-stylesheet-list.md#생성한-시트와-문서-적용) · [적합성 재검사](../x16-constructed-sheets-2026-12-31/README.md)

## 변경 전과 후

macOS arm64, 표준 모드 Chrome 159, Android 17 ARM64 AVD, iOS 26.2 Simulator에서 대조했다. 앱은 React 19.2.8, Vite 8.3.1과 Rspack 2.2.7로 만들었다.

- 4a3110577의 [문서 기록](native-before.json)에서는 두 모바일이 첫 행에서 CSSStyleSheet 생성 실패를 보고했다. 같은 [앱 입력](../../../../packages/cli/scripts/dom/constructed.js)으로 Vite 웹은 31행을 두 번 통과했다. [Android](before/vite/android-run2.json)와 [iOS](before/vite/ios-run2.json)는 두 번 모두 생성 시트 누락으로 중단됐다.
- 변경 후 [Vite](vite/chrome.json)와 [Rspack](rspack/chrome.json)의 웹과 두 모바일 앱에서 검사 버튼을 두 번씩 눌렀다. 기준 배율은 1, 2.625, 3이다. [설치 파일 기록](payload.json)은 APK의 classes.dex, libcounter.so와 iOS 실행 파일 및 앱 입력의 SHA-256이다. 두 모바일의 실행 파일에 app.js와 shell.html이 한 번씩 포함됐고 Vite의 변경 전후 앱 입력이 같았다. 모바일의 설치 식별자는 실행마다 다르다.
- replace가 반환된 직후 새 규칙을 읽었다. Promise는 같은 시트로 이행했다. 요소 시트, 빠진 인수, Symbol, 잘못된 수신자, 사용자 변환 중단의 오류는 모두 Promise가 거부될 때 받았다.
- [Android](vite/android-run2.json)와 [iOS](rspack/ios-run2.json)에서 장면 제출 후 getComputedStyle로 읽은 너비를 비교했다. 연결 전 128px, 시트 적용 88px, 뒤에 추가 61px, 순서 교체 88px, 중복 61px, 중복 정지 88px이었다. 선언과 시트를 교체하면 각각 81px과 77px이었다. React 클래스 변경과 중첩 선언 교체 뒤 71px과 64px, 복귀와 중복 해제 뒤 각각 77px이었다. 시트를 차례로 빼면 61px과 128px이었다. 인쇄 조건에서는 128px, 화면 조건은 54px, 비운 뒤 128px이었다. style 원문과 document.styleSheets의 길이는 그대로였다. 화면 캡처에는 전체 검사 결과가 표시된다.

## 모바일 문서와 경계 확인

- [생성·교체 23행](native.json)은 이전 규칙의 분리, 같은 원문 대입, 사용자 변환 중 재진입과 예외를 검사했다. [문서에 적용하는 배열 28행](native-adoption.json)은 중복, 번호와 길이 제어, 반복, 잘못된 원소의 종류에 따라 보존되는 범위를 구별했다. [매체 조건 17행](native-media.json)은 복사와 정규화, 추가·삭제와 CSSMediaRule의 동기화를 확인했다. 각 문서 세션에서 같은 입력을 두 번 실행했다. 문서 입력은 화면을 제출하지 않는다.
- [모바일 한도 검사](../../../../tools/css-reference/cssom-sheets/adoption.js)는 Chrome과 대조한 배열 입력 뒤에 실행했다. 시트 하나를 128번 연결한 뒤 긴 규칙, 선언, 매체, 배열과 재활성화가 기존 묶음 한도를 넘으면 QuotaExceededError가 발생하고 직전 상태가 유지됐다. 1,048,577 단위의 단일 요청도 거절됐다.
- 이전 중첩 규칙 28행과 그룹 경계 9행, 규칙 선언 25행과 경계 9행, 삽입·삭제 26행, 시트 목록 26행, 변환 재진입 4행을 양쪽 문서 세션에서 다시 실행했다. [이전 자료](../c29-nested-rules-2026-12-30/README.md)의 브라우저 기준, 입력 해시와 일치했다. 앱은 중첩 규칙 17행, 규칙 선언 16행, 삽입·삭제 15행, 시트 목록 13행, 인라인 선언과 계산값 번호 각각 27행을 두 번들러와 세 플랫폼에서 두 번씩 다시 비교했다.

## 구현 뒤 검토

- 생성 시트에 일반 규칙 뒤로 @import를 넣으면 처음에는 두 모바일에서 HierarchyRequestError가 발생했다. Chrome은 SyntaxError를 반환했다. [파서](../../../../crates/spinon-style/src/stylesheet_registry/cssom.rs)에 생성 시트의 문맥을 전달해 번호를 먼저 검사하고 import 토큰을 거절했다. 범위 밖 번호에는 기존 IndexSizeError가 유지된다.
- [문서 변경 검사](../../../../crates/spinon-core/src/document/adopted_tests.rs)는 마지막 변경, 실패한 묶음과 이전 사본을 비교했다. [호스트 검사](../../../../crates/spinon-runtime/src/host/document/query/adopted_tests.rs)는 발신자, 문자열 계수, 수집, UTF-16, 출력 버퍼 재요청과 거절 후 상태를 확인했다. [스타일 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/author_stylesheets_edge_tests.rs)는 순서만 달라져도 전체 재계산이 일어나고 다른 시트와 구문이 섞이지 않는지 확인했다.
- [자료 변조 검사](../../../../tools/conformance/check.test.mjs)는 브라우저 기준, 문서 참조와 예외, 입력 해시, 실행 결과, 변경 전 화면과 설치 파일 기록에 잘못된 값을 주입한다.
- HTML style의 media 속성과 요소 시트의 매체 목록 편집, 외부 시트, Shadow DOM, 전체 CSS 문법과 실기기 성능에는 이 결과를 적용하지 않는다.

## 재현

두 모바일의 c04-runtime-gpu 릴리스 라이브러리와 V8, NDK, agent-browser가 필요하다. SPINON_SIM_DEVICE_SET, CARGO_TARGET_DIR, SPINON_V8_DIR, ANDROID_SDK_ROOT를 설정하고 실행마다 빈 출력 경로를 사용한다. 변경 전에는 4a3110577의 제품과 현재 검사 입력을 사용한다. Vite 앱에는 --before-constructed, 문서의 --constructed 뒤에는 --before를 붙인다.

```sh
for bundler in vite rspack; do
  node packages/cli/scripts/check-dom.mjs "$out/$bundler" "$android" "$ios" "$socket" "$bundler" constructed
done
for kind in constructed adoption media; do
  node tools/css-reference/cssom-sheets/capture.mjs "$out/$kind" "$android" "$ios" "--$kind"
done
```

이전 입력은 [중첩 규칙 재현](../c29-nested-rules-2026-12-30/README.md#재현)을 따른다. 전체 체크아웃에서는 아래 명령으로 원본과 판정값을 대조한다.

```sh
dir=spec/internal/evidence/c29-constructed-sheets-2026-12-31
node tools/css-reference/cssom-sheets/verify-constructed.mjs "$dir"
node packages/cli/scripts/verify-dom.mjs "$dir" constructed
for kind in nestedrules rulestyle ruleedit sheets inline indices; do
  node packages/cli/scripts/verify-dom.mjs "$dir/$kind" "$kind"
done
```
