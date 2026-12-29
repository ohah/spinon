# U08 · 빈 접근성 이름을 가진 문서 컨트롤

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/u08-control-names.md) · [요소별 이름](../../0109-document-controls.md#빈-이름과-대체-이름) · [시험 앱](../../../../packages/cli/scripts/control-names/App.jsx)

## 결과

macOS ARM64, Rust 1.100.0, Node 24.20.0, Vite 8.3.1과 Rspack 2.2.7의 프로덕션 앱이다. Chrome 159의 접근성 트리, Android 17 API 37.1 ARM64 AVD의 UI Automator, iPhone 17 Pro iOS 26.2 Simulator의 idb를 사용했다. 다음 버튼 세 번과 링크 한 번을 눌러 각 앱에서 다섯 단계씩 기록했다.

| aria-label | Chrome의 링크·그림·입력기 이름 | 변경 전 Android | 변경 전 iOS |
| --- | --- | --- | --- |
| [빈 문자열](before/web/0.png.txt) | 안내 보기 · 파란 그림 · 제목 검색 | 링크와 그림 누락, 입력기는 제목 검색 | 링크와 그림 누락, 입력기는 빈 이름 |
| [공백 세 칸](before/web/1.png.txt) | 안내 보기 · 파란 그림 · 제목 검색 | 모두 공백 | 모두 공백 |
| [명시적 이름](before/web/2.png.txt) | 상세 안내 · 작품 · 검색어 | 일치 | 일치 |
| [속성 제거](before/web/3.png.txt) | 안내 보기 · 파란 그림 · 제목 검색 | 일치 | 일치 |
| [링크 클릭 후](before/web/4.png.txt) | 이름 유지, 한 번 호출 | 일치 | 일치 |

- 변경 전 Vite의 [Android](before/android/run.json)와 [iOS](before/ios/run.json)에서 빈 속성값이 대체 후보를 가렸다. Android의 UI Automator 수집은 설명이 없을 때 text를 읽으므로 입력기에서 얻은 안내 문구를 명시적 이름으로 해석하지 않는다.
- 변경 후 Vite의 [Chrome](vite/web/run.json)·[Android](vite/android/run.json)·[iOS](vite/ios/run.json), Rspack의 [Chrome](rspack/web/run.json)·[Android](rspack/android/run.json)·[iOS](rspack/ios/run.json)에서 위 세 이름이 일치했다. 이름 변경 중 같은 앱의 영역은 그대로였다. Chrome 접근성 출력에 이름 없는 두 번째 그림이 있었고 모바일은 이 그림을 목록에서 제외했다. Android 링크의 UI Automator 역할은 TextView다. 링크의 텍스트 범위 활성화는 [별도 검증](../u08-android-link-2026-12-28/README.md)이다.
- 웹 이름은 단계별 PNG 옆의 txt에서 읽었다. run.json의 웹 label은 DOM 내용이므로 접근성 이름의 기준으로 쓰지 않는다. PNG는 보조 자료이며 서명만 검사한다. 모바일에서 공백 이름, 역할 바꿈, 위치 변화, 중복을 만든 16개 기록을 거절했다. 실제 화면 읽기 프로그램의 발화나 실기기 동작을 측정하지 않았다.

## 변경 전 iOS 첫 시도

[첫 캡처](first/0.png)에 앱이 그려졌지만 [필터를 거친 조회](first/run.json)에는 행이 없었다. 원본 전체 트리를 받지 못한 것인지 앱 또는 단계 필터에서 제외된 것인지는 알 수 없다. 이 표본은 실패로 유지한다. 같은 산출물을 새로 설치하고 첫 탭 없이 [1.7초](first/recheck-1700.json), [3.5초](first/recheck-3500.json), [6.5초](first/recheck-6500.json) 후 idb의 역할과 이름을 따로 기록했다. 세 경우 모두 앱, 단계 문구, 이름 없는 입력기와 다음 버튼을 읽었다. 원인은 미확정이다. 위 변경 전 비교에는 같은 입력으로 새로 빌드한 별도 다섯 단계를 사용했다.

## 재검사

기기에서 새로 수집하려면 [수집기](../../../../packages/cli/scripts/control-names/run.mjs)에 기존 폴더와 겹치지 않는 경로를 전달한다. 루트에서 다음과 같이 실행한다. 마지막 명령은 [저장된 기록만 검사](../../../../packages/cli/scripts/control-names/verify.mjs)한다.

```sh
set -eu
for b in vite rspack; do
  node packages/cli/scripts/control-names/run.mjs "$out/$b-web" "$b" web
  node packages/cli/scripts/control-names/run.mjs "$out/$b-android" "$b" android "$avd"
  node packages/cli/scripts/control-names/run.mjs "$out/$b-ios" "$b" ios "$simulator" "$socket"
done
node packages/cli/scripts/control-names/verify.mjs spec/internal/evidence/u08-control-names-2026-12-29
```
