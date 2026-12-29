# HTML 속성의 이름공간과 정확한 철자

2026-12-29 · 0.1.0-draft · [사전 기준](../../../../plan/j10-attribute-namespace.md) · [조회와 제거](../../0154-dom-copy.md#이름공간으로-속성-조회와-제거) · [공통 입력](../../../../packages/cli/scripts/dom/attrspace.js)

## 한 요소에서 확인한 동작

macOS ARM64에서 Chrome 159.0.8154.113으로 먼저 얻은 결과와 번들러마다 별도로 수집한 [Vite 기준](vite/chrome.json), [Rspack 기준](rspack/chrome.json)의 28개 행이 같다. 세 플랫폼의 앱에서 버튼을 두 번씩 눌러 각각 첫 실행과 다음 실행 모두 일치했다.

| 두 번째 실행 | 웹 | Android 17 AVD | iOS 26.2 Simulator |
| --- | --- | --- | --- |
| Vite 8.3.1 | [28개](vite/web-run2.png) | [28개](vite/android-run2.png) | [28개](vite/ios-run2.png) |
| Rspack 2.2.7 | [28개](rspack/web-run2.png) | [28개](rspack/android-run2.png) | [28개](rspack/ios-run2.png) |

- HTML 요소에서 일반 setAttribute로 TITLE을 쓰면 title로 저장된다. getAttributeNS로 찾을 때는 title만 일치했다. 이름공간에 빈 문자열, null, undefined를 주면 모두 일치했고 HTML의 URI와 별표는 일치하지 않았다. a:b는 콜론을 포함한 채로 조회됐다.
- 빈 값은 빈 문자열로 읽고 없는 값은 null로 읽었다. 인수 변환 중 생긴 변경을 반영했고 변환이 예외로 끝나면 삭제하지 않았다. 이름이 1,024자일 때 조회와 삭제에 성공했고 한 글자를 덧붙인 이름은 원본을 지우지 않았다.
- 이름공간으로 속성을 제거했을 때 dataset, classList, ariaLabel, style도 변경됐다. 미리 복제한 노드의 값은 유지됐다. 다시 넣은 속성은 속성 목록의 마지막에 왔다.

## 실패와 수정

처음에는 모바일 문서의 프로토타입에 메서드가 없었다. [호스트 모형](../../../../examples/bootstrap/editing.test.ts)에서 두 테스트가 실패했다. 구현 후 Node 24.20.0에서 통과했지만 [첫 Android 실행](before/android-initial.png)은 [문서 텍스트가 없는 상태](before/android-initial.json)로 끝났다. [내장 V8 오류](before/v8.log)는 [초기 코드](before/attribute.inc.txt)의 유니코드 속성 정규식을 파싱하지 못한 위치를 가리켰다. [첫 빌드](before/android-build.json)와 [수정 후 빌드](vite/android-build.json)의 입력, 앱 JS와 소스맵, HTML 파일 지문은 같았다.

문자 범위를 명시해 고쳤다. Rust 1.100.0의 char::is_whitespace와 널 문자를 기준으로 유니코드 스칼라 값 1,112,064개에서 새 정규식이 일치시키는 값 26개를 독립 비교했다. 이 전수 비교는 호스트 Node에서 했고 모바일에서 실행한 입력은 위의 28개 행이다. 모형은 혼합 대소문자 키, 긴 이름과 UTF-16 경계, 쓰기 거절과 명령 수를 검사한다.

## 주변 동작과 재검사

[속성 순서와 변경](attributes/vite/chrome.json) 25개, [접근성 문자열](aria/vite/chrome.json) 53개, [이름공간으로 자손 검색](namespaces/vite/chrome.json) 25개를 같은 구현으로 다시 실행했다. 네 입력을 합쳐 앱 24개에서 탭 48회와 화면 72개를 수집했다. 빌드 기록의 파일 길이와 SHA-256을 실제 파일과 비교했다.

기록 사본에서 Chrome 행의 누락·중복·순서 변경, 소스와 입력 지문 교체, 결과 삭제, PNG 표식 손상과 파일 누락 18건을 검출한 뒤 복원본을 다시 확인했다. 보관 자료 재검사는 전체 픽셀 대조나 앱의 재실행을 포함하지 않는다. 이름공간이 있는 속성의 생성과 실기기 검증은 남아 있다.

```sh
d=spec/internal/evidence/j10-attribute-namespace-2026-12-29
node packages/cli/scripts/verify-dom.mjs "$d" attrspace
for kind in attributes aria namespaces
do
  node packages/cli/scripts/verify-dom.mjs "$d/$kind" "$kind" || exit 1
done
```
