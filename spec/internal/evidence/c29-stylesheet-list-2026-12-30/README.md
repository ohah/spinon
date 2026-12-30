# C29 · 시트의 순서와 규칙의 수명

2026-12-30 KST · 0.1.0-draft · [판정 기준](../../../../plan/c29-stylesheet-list.md) · [내부 명세](../../0161-stylesheet-list.md) · [적합성 재검사](../x16-stylesheet-list-2026-12-30/README.md)

## 실제 입력과 관찰

macOS arm64, 표준 모드 Chrome 159, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7에서 실행했다. 모바일은 Android 17 ARM64 AVD, iOS 26.2 Simulator다.

- [앱](../../../../packages/cli/scripts/dom/sheets.js)은 배율 1, 2.625, 3의 [기준](vite/chrome.json)과 비교한다. d093853db에서 웹은 두 번 일치했고 [Android](before/vite/android-run2.json)와 [iOS](before/vite/ios-run2.json)는 두 번 모두 시트 목록 누락으로 실패했다. 변경 뒤 두 번들러의 세 플랫폼에서 실제 검사 버튼을 두 번씩 눌러 13행을 확인했다. 클래스 변경과 복원에 따라 너비는 96px과 128px로 바뀌고 시트와 규칙은 같은 객체였다.
- [패키지 내역](payload.json)은 Android APK의 classes.dex와 libcounter.so, iOS 앱 실행 파일의 SHA-256이다. 모바일 실행 파일에 app.js와 shell.html 원문이 한 번씩 들어 있는지 확인했다. 변경 전후 Vite의 입력·출력 기록은 설치 식별자를 제외하고 같았다.
- [DOM 소유 문서](../../../../tools/css-reference/cssom-sheets/lifecycle.js)는 별도 실행 파일에서 제품 V8 세션에 HTML과 JS를 전달한다. [변경 전](native-before.json)에는 첫 행에서 두 모바일 모두 실패했다. [변경 뒤](native.json) 같은 문서에 차례로 두 번 실행해 Chrome의 26행과 대조했다. 이 실행은 화면을 제출하거나 버튼을 누르지 않는다.
- 두 번들러로 인라인 선언 27행과 계산값 열거 27행, 복제 31행도 세 플랫폼에서 두 번씩 실행했다. 기존 브라우저 원본과 일치했다. 복제 입력에는 기준 배율 하나만 있다. 전체 41종을 새로 실행한 결과와 구분한다.

## 재현

기존 앱 검증 환경에서 Android 일련번호와 iOS 기기 식별자, idb 소켓, 각 실행마다 새 출력 경로를 지정한다. 두 플랫폼의 c04-runtime-gpu 릴리스 라이브러리와 V8·NDK, SPINON_SIM_DEVICE_SET, CARGO_TARGET_DIR, SPINON_V8_DIR, ANDROID_SDK_ROOT가 필요하다. 웹 비교에는 agent-browser를 사용한다. 변경 전에는 d093853db 제품에 현재 비교 도구를 적용하고 Vite 앱에 --before-sheets, 문서 비교에 --before를 각각 마지막 인자로 붙인다.

```sh
node packages/cli/scripts/check-dom.mjs "$appOut" "$android" "$ios" "$socket" vite sheets
node tools/css-reference/cssom-sheets/capture.mjs "$sessionOut" "$android" "$ios"
```

기록은 전체 체크아웃에서 아래와 같이 확인한다.

```sh
dir=spec/internal/evidence/c29-stylesheet-list-2026-12-30
node packages/cli/scripts/verify-dom.mjs "$dir" sheets
node tools/css-reference/cssom-sheets/verify.mjs "$dir"
for kind in inline indices clone; do
  node packages/cli/scripts/verify-dom.mjs "$dir/$kind" "$kind"
done
```

## 변경 후 검토

- [파서](../../../../crates/spinon-style/src/stylesheet_registry/cssom.rs)에서 문자열 안의 중괄호와 세미콜론, 주석, 선택자 목록과 중첩 블록을 확인했다. [문서 조회](../../../../crates/spinon-runtime/src/host/document/query/sheet_tests.rs)에서 400개 규칙의 끝, 잘못된 조회와 거절된 변경, 같은 버전에서의 교체와 분리 후 재연결을 확인했다.
- 브라우저와 두 모바일에서 번호의 범위·변환, 잘못된 수신자, 타입과 열거, 분리·복제·조상 이동, 같은 데이터와 타입 재대입, 무관한 속성 변경, 예전 규칙의 소유 관계를 비교했다. [기준 자체가 변조된 경우](../../../../tools/conformance/check.test.mjs)도 별도로 검사했다.
- 편집 API와 외부 시트, MIME 매개변수 추가 시 호환, 실기기 성능은 이번 통과 범위에 포함하지 않는다.
