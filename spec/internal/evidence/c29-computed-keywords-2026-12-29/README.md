# C29 · 계산한 키워드와 숫자의 조회

2026-12-29 · 0.1.0-draft · [사전 기준](../../../../plan/c29-computed-keywords.md) · [조회 계약](../../0142-layout-read.md#키워드와-숫자) · [앱 검사](../../../../packages/cli/scripts/dom/keywords.js) · [스타일](../../../../packages/cli/scripts/dom/keywords.css)

## 기준과 변경

Chrome 159 표준 모드에서 단일 Flex 요소의 계산 스타일을 한 번 얻고 같은 객체로 처음, 클래스 변경, 복원을 읽었다. 각 시점에서 개별 이름 24개의 값과 대문자 조회, JS 이름, 하이픈 표기, 공통 이름의 순서, 우선순위, 축약형, 쓰기 거부, 미지원 이름을 읽는 9행과 분리된 요소 1행으로 총 28행이다. 웹 전체의 속성 수나 절대 번호는 비교하지 않았다.

- [배율 1](vite/chrome.json), [2.625](vite/chrome-2.625.json), [3](vite/chrome-3.json)에서 z-index는 -3 → 0 → -3, font-weight는 700 → 400 → 700, border-style은 solid dashed dotted solid → dotted solid → solid dashed dotted solid였다. 축약형은 이름으로 읽고 순회에서는 제외했다. 두 쓰기는 NoModificationAllowedError를 던졌다.
- 변경 전 [JS 검사](../../../../examples/bootstrap/app.test.ts)에서 분리한 요소의 zIndex가 undefined였다. 계산 속성의 접근자를 추가하고 장면에 값이 없으면 빈 문자열을 반환하도록 했다. 문자열은 계산한 키워드와 범위를 제한한 숫자만 전달한다. 빈 값과 일부만 제공한 장면의 순서를 다시 검사했다.

## 앱에서 확인한 결과

macOS ARM64, Rust 1.100.0, Node 24.20.0, React 19.2.8에서 프로덕션 앱을 빌드했다. 웹은 Chrome 159, Android는 17 API 37.1 ARM64 AVD, iOS는 iPhone 17 Pro iOS 26.2 Simulator를 사용했다. 각 앱에서 두 번 눌러 28행이 일치함을 확인했다.

| 번들러 | 웹 | Android | iOS |
| --- | --- | --- | --- |
| Vite 8.3.1 | [두 번째 결과](vite/web-run2.json) | [두 번째 결과](vite/android-run2.json) | [두 번째 결과](vite/ios-run2.json) |
| Rspack 2.2.7 | [두 번째 결과](rspack/web-run2.json) | [두 번째 결과](rspack/android-run2.json) | [두 번째 결과](rspack/ios-run2.json) |

```sh
for b in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$b" "$ANDROID" "$IOS" "$IDB_SOCKET" "$b" keywords
done
node packages/cli/scripts/verify-dom.mjs "$OUT" keywords
```

OUT은 빈 폴더다. 새 실행은 전용 가상 기기와 SPINON_SIM_DEVICE_SET을 지정한다. 마지막 명령에 이 폴더를 지정하면 저장 기록을 검사한다. URL이 있는 커서, 모든 글꼴·복합 선언의 직렬화, 상속 조합 전체와 렌더링·실기기 결과는 별도다.
