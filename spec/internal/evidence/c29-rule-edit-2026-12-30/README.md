# C29 · 최상위 규칙 편집과 시트 비활성화

2026-12-30 KST · 0.1.0-draft · [구현 전 기준](../../../../plan/c29-rule-edit.md) · [내부 명세](../../0161-stylesheet-list.md#규칙-편집과-비활성화) · [적합성 재검사](../x16-rule-edit-2026-12-30/README.md)

## 실행 환경과 관찰

macOS arm64, Chrome 159 표준 모드, React 19.2.8, Vite 8.3.1, Rspack 2.2.7로 실행했다. 모바일은 Android 17 ARM64 AVD와 iOS 26.2 Simulator를 사용했다.

- [앱 입력](../../../../packages/cli/scripts/dom/ruleedit.js)의 [기준](vite/chrome.json)은 배율 1, 2.625, 3에서 같다. fbf47bb2c에서 Vite의 웹은 두 번 일치했고 [Android](before/vite/android-run2.json)와 [iOS](before/vite/ios-run2.json)는 두 번 모두 규칙 편집 누락으로 실패했다. 변경 뒤에는 두 번들러에서 웹과 두 모바일 앱의 검사 버튼을 두 번씩 눌러 각각 15행을 대조했다.
- 초기 너비는 128px이었다. 끝에 규칙을 넣고 그 앞에도 규칙을 넣으면 두 번 모두 93px이었다. 뒤의 규칙을 지우면 87px, React가 클래스를 바꾸면 96px, 복원하면 87px, 새 규칙을 모두 지우면 다시 128px이었다. 모바일의 너비는 화면 제출 뒤 getComputedStyle로 읽었다. 검사 도중 시트·목록 참조와 style 본문은 유지됐다.
- [패키지별 해시](payload.json)는 APK의 classes.dex와 libcounter.so, iOS 앱 실행 파일과 각 입력의 SHA-256이다. 각 모바일 실행 파일에 app.js와 shell.html의 원문이 한 번씩 들어 있는지 확인했다. 변경 전후 Vite 기록에서 설치 식별자를 제외한 빌드 내역이 일치했다.
- [DOM 소유 문서](../../../../tools/css-reference/cssom-sheets/edit.js)는 제품 V8 세션에 같은 HTML과 JS를 전달했다. [변경 전](native-before.json)에는 두 모바일 모두 첫 행에서 편집 API가 없었다. [변경 뒤](native.json)에는 두 번 모두 26행이 Chrome과 같았다. [번호 변환 도중의 변경](native-reentry.json) 4행과 [기존 연결 수명](native-list.json) 26행도 두 번씩 대조했다. 이 세 문서는 화면을 제출하지 않는다.
- 두 번들러에서 문서 시트 목록 13행, 인라인 선언 27행, 계산값 번호 27행, 복제 31행을 세 플랫폼별로 두 번 더 실행했다. 각 브라우저 기준이 기존 원본과 일치했다. 복제는 배율 하나를 사용한다. 전체 41종의 일괄 실행은 별도다.

## 재현

두 모바일용 c04-runtime-gpu 릴리스 라이브러리, V8·NDK, SPINON_SIM_DEVICE_SET, CARGO_TARGET_DIR, SPINON_V8_DIR, ANDROID_SDK_ROOT 및 agent-browser를 사용한다. Android 일련번호와 iOS 기기 식별자, idb 소켓과 각 실행마다 새 출력 디렉터리를 지정한다. 앱은 vite와 rspack으로 반복한다. 변경 전 비교는 fbf47bb2c의 제품과 이 비교 도구를 사용한다. Vite 앱에는 --before-edit, 편집 문서에는 --edit 뒤에 --before를 붙인다.

```sh
node packages/cli/scripts/check-dom.mjs "$appOut" "$android" "$ios" "$socket" vite ruleedit
node tools/css-reference/cssom-sheets/capture.mjs "$sessionOut" "$android" "$ios" --edit
node tools/css-reference/cssom-sheets/capture.mjs "$indexOut" "$android" "$ios" --reentry
node tools/css-reference/cssom-sheets/capture.mjs "$listOut" "$android" "$ios"
```

전체 체크아웃에서 아래 명령으로 기록을 검사한다.

```sh
dir=spec/internal/evidence/c29-rule-edit-2026-12-30
node tools/css-reference/cssom-sheets/verify-edit.mjs "$dir"
node packages/cli/scripts/verify-dom.mjs "$dir" ruleedit
for kind in sheets inline indices clone; do
  node packages/cli/scripts/verify-dom.mjs "$dir/$kind" "$kind"
done
```

## 변경 후 검토

- [단일 규칙 파서](../../../../crates/spinon-style/src/stylesheet_registry/cssom.rs)에서 잘못된 번호의 우선순위, 두 규칙, 주석, 선택자 안의 중괄호와 이름공간 순서를 확인했다. @charset 삽입은 Chrome에 맞춰 SyntaxError로 처리했다. 일반 규칙이 남은 상태에서 이름공간 삭제를 거절해도 목록과 참조를 유지한다.
- [번호 변환 입력](../../../../tools/css-reference/cssom-sheets/reentry.js)에서 item을 호출한 뒤 번호로 변환하는 도중 첫 규칙이 삭제될 수 있다. 처음에는 두 모바일에서 모두 삭제된 규칙을 반환했다. 목록을 읽는 순서를 수정해 변환 뒤 현재 목록의 같은 번호에 있는 규칙을 반환한다. 시트 자체가 교체될 때는 과거 시트의 편집이 새 시트로 넘어가지 않는다.
- [문서 검사](../../../../crates/spinon-runtime/src/host/document/query/sheet_tests.rs)에서 연결 번호 불일치, 같은 본문 대입과 이동, 실패한 일괄 변경과 문서 총량 초과를 확인했다. [계산 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/author_stylesheets_edge_tests.rs)에서 비활성화와 재활성화, 빈 규칙 목록과 원문 복원에 따른 너비를 확인했다. [기록 검사](../../../../tools/conformance/check.test.mjs)는 너비와 오류 유형, 소유 관계, 변환 중 변경, 수정 전 실패나 입력 해시가 바뀌면 거절한다.
- 삽입 요청 JSON과 쓰기 명령은 각각 UTF-16 코드 단위 1,048,576개 이내여야 한다. 규칙 전체를 직렬화하는 비용과 파서의 공백 정규화가 있다. 생성자, 선언·선택자 쓰기, 중첩 규칙의 직접 편집, 외부 시트, 실기기 성능과 공식 릴리스는 이번 판정에서 제외한다.
