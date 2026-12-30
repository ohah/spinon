# C29 · HTML style의 매체 조건과 시트의 편집

2026-12-31 KST · 0.1.0-draft · [변경 전 비교](../../../../plan/c29-element-media.md) · [시트 계약](../../0161-stylesheet-list.md#요소-시트의-매체-목록) · [적합성 검사](../x16-element-media-2026-12-31/README.md)

## 변경 전과 후

macOS arm64의 표준 모드 Chrome 159, Android 17 ARM64 AVD와 iOS 26.2 Simulator를 사용했다. 앱은 React 19.2.8, Vite 8.3.1과 Rspack 2.2.7로 만들었다. 비교 배율은 1, 2.625, 3이다.

- cca69c392의 [문서 세션](native-before.json)에서는 두 모바일에서 요소 시트의 media 제공이 거짓이었다. 첫 앱은 렌더러가 소유한 head에 DOM으로 자식을 추가하다가 Android에서 HierarchyRequestError가 발생했다. 권한을 유지하고 [검사 입력](../../../../packages/cli/scripts/dom/elementmedia.js)을 기존 시트의 CSSOM 편집으로 바꿨다. 변경 전 Vite 웹이 19행을 두 번 통과하고 [Android](before/vite/android-run2.json)와 [iOS](before/vite/ios-run2.json)는 두 번씩 요소 매체 누락으로 중단됐다.
- 변경 후 [Vite](vite/chrome.json)와 [Rspack](rspack/chrome.json) 각각 웹·Android·iOS에서 검사 버튼을 두 번 눌렀다. [설치 파일 기록](payload.json)에는 APK의 classes.dex, libcounter.so, iOS 실행 파일 및 앱 입력의 SHA-256이 있다. 두 모바일 실행 파일에 app.js와 shell.html이 한 번씩 포함됐다. Vite의 변경 전후 앱 입력은 같았다.
- 앱에서 기존 ID 규칙과 별도 시트의 클래스 규칙에 서로 다른 너비를 지정했다. 매체 조건을 바꾸고 장면 제출 후 getComputedStyle로 읽었다. [Android](rspack/android-run2.json)와 [iOS](vite/ios-run2.json)에서 확인한 값은 아래와 같다. 앱에 표시된 일치 행 수와 계산값을 대조하며 글리프나 프레임 표시 시간을 비교하지 않는다.

| 동작 | 너비 변화 (CSS px) |
|---|---|
| 초기, 인쇄 전용, 화면 추가와 삭제 | 128 → 76 → 128 → 76 |
| 인쇄 중 규칙 편집, 화면이 10px 이상, 10px 이하, 조건 비우기 | 76 → 82 → 76 → 82 |
| 비활성 중 인쇄로 변경, 활성화, 화면 추가 | 76 → 76 → 82 |
| React 클래스 변경, 잘못된 조건, all, 클래스 복귀 | 96 → 48 → 96 → 82 |
| 인쇄 중 원래 선언 복원, 조건 비우기, 별도 시트 제거 | 76 → 128 → 128 |

## 구현 후 검토

- [요소 시트 19행](native.json)과 [변환·복제·토글 10행](native-edges.json)은 DOM 소유 문서에서 실행했다. 소문자로 정규화된 목록과 HTML 속성의 대소문자를 구별한다. 같은 속성 재대입, 없는 속성 삭제, 원문 재대입, 분리 후의 이전 참조와 복제한 요소를 대조했다. 변환 중 원문을 바꾸면 이전 시트만 편집되고, 속성을 쓰고 예외를 던지면 완료된 속성 변경만 남는다. 문서 세션은 장면을 제출하지 않는다.
- [런타임 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/author_stylesheets_edge_tests.rs)는 한 스냅샷에서 화면 너비가 301px과 300px일 때 시트 적용이 달라지고 이전 계산은 보존되는지 확인한다. 중괄호와 주석이 섞인 조건은 다른 시트나 CSS 본문으로 전달하지 않는다. [호스트 검사](../../../../crates/spinon-runtime/src/host/document/query/sheet_tests.rs)는 발신자, 혼합 명령과 잘못된 UTF-16, 버퍼 길이 재요청, 잘못된 연결과 용량 거부, 원문 교체 시 사용량을 확인한다.
- [이전 입력](../c29-constructed-sheets-2026-12-31/README.md) 10종 195행은 양쪽 모바일의 문서 세션에서 두 번씩 다시 실행했다. 기존 생성 시트, 중첩 규칙, 규칙 선언, 규칙 편집, 시트 목록, 인라인 선언과 복제 앱도 두 번들러로 만들어 세 플랫폼에서 두 번씩 대조했다.
- [변조 검사](../../../../tools/conformance/check.test.mjs)는 브라우저 원본을 모두 같은 오답으로 바꾼 경우와 속성·복제·분리 후 참조, 변경 전 실패, 입력 해시 및 설치 파일 기록의 손상을 구별한다.
- 검사한 매체 조건과 입력에 한정한다. 전체 CSS 문법, 모든 장치 환경, 외부 링크, 인쇄 결과와 실기기 성능은 별도다.

## 재현

두 모바일의 c04-runtime-gpu 릴리스 라이브러리와 V8, NDK, agent-browser가 필요하다. SPINON_SIM_DEVICE_SET, CARGO_TARGET_DIR, SPINON_V8_DIR, ANDROID_SDK_ROOT를 지정하고 매번 빈 경로를 사용한다. 변경 전 실행은 cca69c392의 제품과 현재 입력으로 Vite 앱 뒤에 --before-element-media, 문서의 --element-media 뒤에 --before를 붙인다.

```sh
for bundler in vite rspack; do
  node packages/cli/scripts/check-dom.mjs "$out/$bundler" "$android" "$ios" "$socket" "$bundler" elementmedia
done
for kind in element-media element-media-edges; do
  node tools/css-reference/cssom-sheets/capture.mjs "$out/$kind" "$android" "$ios" "--$kind"
done
```

기존 입력은 [생성 시트 재현](../c29-constructed-sheets-2026-12-31/README.md#재현)을 따른다. 전체 체크아웃에서 다음 명령으로 판정과 원본을 대조한다.

```sh
dir=spec/internal/evidence/c29-element-media-2026-12-31
node tools/css-reference/cssom-sheets/verify-element-media.mjs "$dir"
node packages/cli/scripts/verify-dom.mjs "$dir" elementmedia
for kind in constructed nestedrules rulestyle ruleedit sheets inline clone; do
  node packages/cli/scripts/verify-dom.mjs "$dir/$kind" "$kind"
done
```
