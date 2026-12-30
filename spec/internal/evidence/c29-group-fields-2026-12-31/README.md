# C29 · 컨테이너 조건과 범위, 선언의 보존

2026-12-31 KST · 0.1.0-draft · [변경 전 비교](../../../../plan/c29-group-fields.md) · [시트 계약](../../0161-stylesheet-list.md#컨테이너-조건과-범위의-세부-조회) · [적합성 검사](../x16-group-fields-2026-12-31/README.md)

## 조건과 기준

macOS arm64의 표준 모드 Chrome 159, Android 17 ARM64 AVD와 iOS 26.2 Simulator에서 확인했다. 앱은 React 19.2.8과 Vite 8.3.1, Rspack 2.2.7을 사용했다. 브라우저에서 배율 1, 2.625, 3으로 실행했다. 문서 입력은 렌더러 없이 두 플랫폼의 V8 세션에서 실행했다. 앱은 실제 검사 버튼을 눌러 장면 제출 뒤의 getComputedStyle을 대조했다.

- 2dcbf0131의 [문서 입력](native-before.json)은 두 모바일에서 첫 행이 거짓이었다. Vite 앱에서 웹은 16행을 두 번 통과했고 [Android](before/vite/android-run2.json)와 [iOS](before/vite/ios-run2.json)는 두 번씩 그룹 세부 조회 누락으로 중단됐다.
- 그룹 조회를 연결한 직후에는 [앱](../../../../packages/cli/scripts/dom/groupfields.js)의 확대 단계에서 자식이 128px에 머물렀다. 두 모바일에서 부모의 계산 너비는 220px, 패딩을 더한 상자는 268px, 자식에 적용할 규칙의 너비는 63px이었다. [분리한 입력](native-container-before.json)에서 width만 바꿔도 기준 상자의 이름과 종류가 유지되지 않았다. [단위 검사](../../../../crates/spinon-style/src/inline_style/tests.rs)도 원래 container와 height가 사라지고 width만 남는 것을 재현했다.
- 시트의 규칙을 읽는 파서는 컨테이너 문법을 켰지만 속성 편집은 기존 본문을 그 문법이 꺼진 상태에서 다시 읽었다. [선언 파서](../../../../crates/spinon-style/src/inline_style.rs)도 같은 설정을 사용하고 종료할 때 복원하도록 수정했다. [선언 11행](native-container.json)에서 규칙과 요소, 이름 제거와 우선순위, 잘못된 단일 값과 상대 단위를 대조했다.

## 구현 뒤 확인

[브라우저 16행](vite/chrome.json)과 [Rspack의 같은 입력](rspack/chrome.json)에서 폭을 아래 순서로 비교했다. 두 번들러의 웹·Android·iOS에서 두 번씩 일치했다. [Android](rspack/android-run2.json)와 [iOS](vite/ios-run2.json)의 기록은 앱 안에서 모든 행을 대조한 뒤 얻은 결과다.

| 시점 | 자식의 계산 너비 |
|---|---|
| 생성 시트 적용 전과 적용 뒤 | 128px → 76px |
| conditions 항목의 이름·질의를 바꾼 다음 자식 선언 변경 | 63px |
| 부모를 180px로 축소한 뒤 220px로 확대 | 128px → 63px |
| React 클래스 변경과 복원 | 50px → 63px |
| 그룹 규칙 삭제 | 128px |

- [그룹 조회 29행](native.json)과 [중첩 삽입 11행](native-edges.json)에서 조건의 순서, 이스케이프한 이름, 경계 생략과 함수 안 쉼표, 잘못된 수신자와 읽기 전용 속성, 삽입 오류와 분리 뒤 참조를 확인했다. 같은 규칙의 목록은 고정되고 항목의 수정은 화면 계산에 영향을 주지 않았다.
- [설치 파일 해시](payload.json)는 APK 안의 classes.dex와 libcounter.so, iOS 실행 파일, 각 실행 파일에서 한 번씩 확인한 app.js와 shell.html을 구분한다. Vite 앱의 변경 전후 입력은 같았다.
- [직전 시트 비교](../c29-element-media-2026-12-31/README.md)의 문서 입력 12종 224행을 두 모바일에서 두 번씩 다시 검사했다. 요소 매체, 생성 시트, 중첩 규칙, 규칙 선언과 인라인 선언 앱을 두 번들러로 만들어 세 플랫폼에서 두 번씩 비교했다.
- [변조 검사](../../../../tools/conformance/check.test.mjs)는 원본을 같은 오답으로 덮은 경우와 조건 목록·경계·너비·분리·기준 선언·실패 기록·설치 파일 정보가 변한 경우를 검사한다.
- 범위 선택자의 화면 적용과 모든 컨테이너 문법, 실기기 성능은 확인하지 않았다. 모바일 결과를 기기 전체나 버전 전체로 확대하지 않는다.

## 재현

모바일 릴리스용 c04-runtime-gpu, V8과 NDK, agent-browser를 준비한다. SPINON_SIM_DEVICE_SET, CARGO_TARGET_DIR, SPINON_V8_DIR, ANDROID_SDK_ROOT를 지정하고 각 실행에 새 경로를 사용한다. 2dcbf0131 제품에 현재 입력을 붙여 실행할 때는 group-fields 뒤에 --before, Vite의 groupfields 뒤에 --before-group-fields를 붙인다. 선언 손실은 조회를 연결한 뒤 inline_style.rs의 파서 설정만 2dcbf0131과 같은 상태에서 group-declaration 뒤에 --before를 붙여 재현한다.

```sh
for kind in group-fields group-fields-edges group-declaration; do
  node tools/css-reference/cssom-sheets/capture.mjs "$out/$kind" "$android" "$ios" "--$kind"
done
for kind in groupfields elementmedia constructed nestedrules rulestyle inline; do
  for bundler in vite rspack; do
    node packages/cli/scripts/check-dom.mjs "$out/$kind-$bundler" "$android" "$ios" "$socket" "$bundler" "$kind"
  done
done
```

기존 문서 입력은 [요소 매체 재현](../c29-element-media-2026-12-31/README.md#재현)을 따른다. 전체 체크아웃에서 아래 명령으로 원본을 재검사한다.

```sh
dir=spec/internal/evidence/c29-group-fields-2026-12-31
node tools/css-reference/cssom-sheets/verify-group-fields.mjs "$dir"
node packages/cli/scripts/verify-dom.mjs "$dir" groupfields
for kind in elementmedia constructed nestedrules rulestyle inline; do
  node packages/cli/scripts/verify-dom.mjs "$dir/$kind" "$kind"
done
```
