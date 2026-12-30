# C29 · 중첩 규칙과 그룹의 조회·편집

2026-12-30 KST · 0.1.0-draft · [사전 비교](../../../../plan/c29-nested-rules.md) · [내부 계약](../../0161-stylesheet-list.md#중첩-규칙과-그룹) · [적합성 재검사](../x16-nested-rules-2026-12-30/README.md)

## 실제 입력과 관찰

macOS arm64, 표준 모드 Chrome 159, React 19.2.8, Vite 8.3.1, Rspack 2.2.7에서 실행했다. 모바일은 Android 17 ARM64 AVD와 iOS 26.2 Simulator다.

- [앱 입력](../../../../packages/cli/scripts/dom/nestedrules.js)의 [비교 결과](vite/chrome.json) 17행은 배율 1, 2.625, 3에서 같다. 26744ba5c에서는 Vite 웹만 두 번 일치했고 [Android](before/vite/android-run2.json)와 [iOS](before/vite/ios-run2.json)는 두 번 모두 중첩 규칙 누락으로 실패했다. 수정 후 두 번들러로 만든 세 플랫폼의 앱에서 검사 버튼을 두 번씩 눌러 비교했다.
- 부모의 90px에서 자식 규칙 추가로 78px, 선언 수정으로 73px이 됐다. 자식의 선택자가 일치하지 않으면 90px, React가 클래스를 바꾸면 다시 73px이었다. 그 뒤 매체 그룹 안에 규칙을 넣으면 57px, 그 선언을 바꾸면 62px, 지우면 73px이었다. 클래스를 복원하고 부모의 선택자를 바꿨다 복구할 때 90px, 128px, 73px을 확인했다. 자식을 지우고 그 선언을 수정하면 90px, 부모까지 지우면 원래 128px이었다. 너비는 모바일의 장면 제출 뒤 getComputedStyle로 읽었다.
- [설치 패키지 해시](payload.json)는 Android APK의 classes.dex와 libcounter.so, iOS 앱 실행 파일과 각 입력의 SHA-256이다. 두 모바일의 실행 파일에 app.js와 shell.html이 한 번씩 포함됐는지 확인했다. 변경 전후 Vite의 빌드 기록은 설치 식별자를 제외하면 같았다.

## 제품 문서 세션과 주변 동작

- [문서 입력](../../../../tools/css-reference/cssom-sheets/nested.js)을 제품 V8 세션에 전달했다. [변경 전](native-before.json) 두 모바일에서는 첫 행에서 cssRules가 없었다. [변경 뒤](native.json)에는 목록과 부모 참조, 상대 선택자, 중첩 선언, 삽입·삭제와 예외, 분리된 규칙의 수명 28행이 Chrome과 같았다. [추가 입력](../../../../tools/css-reference/cssom-sheets/nested-edges.js)의 [9행](native-edges.json)은 레이어·컨테이너·범위·시작 스타일과 접두어, 문자열 안의 &와 인수 변환 중 삭제를 확인한다.
- 이전의 [규칙 선언](native-declaration.json) 25행과 [선언 경계](native-declaration-edges.json) 9행, [규칙 편집](native-edit.json) 26행, [연결 수명](native-list.json) 26행, [번호 변환](native-reentry.json) 4행도 각각 두 번 실행했다. 기존 브라우저 원본의 결과와 일치했다. 이 문서 세션에서는 화면을 제출하지 않는다.
- 두 번들러에서 규칙 선언 16행, 삽입과 삭제 15행, 시트 목록 13행, 인라인 선언과 계산값 번호 각각 27행을 세 플랫폼의 앱에서 두 번씩 다시 실행했다. 브라우저 기준이 기존 파일과 바이트 단위로 일치했다. 전체 입력의 일괄 실행은 별도다.

## 재현

두 모바일용 c04-runtime-gpu 릴리스 라이브러리, V8·NDK 및 agent-browser가 필요하다. SPINON_SIM_DEVICE_SET, CARGO_TARGET_DIR, SPINON_V8_DIR, ANDROID_SDK_ROOT를 지정하고 실행마다 새 출력 경로를 사용한다. 앱은 vite와 rspack으로 각각 실행한다. 변경 전에는 26744ba5c의 제품에 현재 도구를 적용한다. Vite 앱에는 --before-nested, 문서의 --nested 뒤에는 --before를 붙인다.

```sh
node packages/cli/scripts/check-dom.mjs "$appOut" "$android" "$ios" "$socket" vite nestedrules
node tools/css-reference/cssom-sheets/capture.mjs "$nestedOut" "$android" "$ios" --nested
node tools/css-reference/cssom-sheets/capture.mjs "$edgesOut" "$android" "$ios" --nested-edges
```

이전 다섯 문서는 [선언 비교](../c29-rule-declaration-2026-12-30/README.md#재현)의 명령으로 실행한다. 전체 체크아웃에서 아래와 같이 보존한 기록을 검사한다.

```sh
dir=spec/internal/evidence/c29-nested-rules-2026-12-30
node tools/css-reference/cssom-sheets/verify-nested.mjs "$dir"
node packages/cli/scripts/verify-dom.mjs "$dir" nestedrules
for kind in rulestyle ruleedit sheets inline indices; do
  node packages/cli/scripts/verify-dom.mjs "$dir/$kind" "$kind"
done
```

## 구현 뒤 검토

- 두 모바일의 추가 문서에서 컨테이너 규칙을 읽지 못했다. [파서 검사](../../../../crates/spinon-style/src/stylesheet_registry/cssom/tree.rs)로 범위를 좁히니 6개 행 가운데 이름공간과 레이어만 남았다. 일반 파서에서 세 그룹의 설정이 꺼져 있었다. CSSOM이 시트를 읽고 쓸 때만 설정을 켜고 잠금을 풀기 전 이전 값으로 돌렸다. 수정 뒤 6개 행과 삽입 후보, 일반 파서의 설정 복원을 검사했다.
- [문서 조회](../../../../crates/spinon-runtime/src/host/document/query/sheet_tests.rs)는 깊이와 순서, 버퍼 크기 재협상, 잘못된 노드·문맥·번호와 요청 크기 초과를 확인한다. [모바일 구현](../../../../native/v8/src/spinon_dom_nested_rules.inc)은 후보를 먼저 직렬화하며 확정 전에 기존 목록을 바꾸지 않는다. [기록 변조 검사](../../../../tools/conformance/check.test.mjs)는 너비, 예외, 중첩 연결, 원본과 기존 입력의 해시를 바꾼 경우를 거부한다.
- 그룹 조건 자체의 수정과 키프레임 API, 모든 규칙의 렌더링, 대형 시트의 성능과 실기기 검증은 남아 있다.
