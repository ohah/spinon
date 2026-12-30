# C02 · 선택자 안의 로컬 클래스와 전역 클래스

2026-12-30 · [비교 계획](../../../../plan/c02-style-scope.md) · [계약](../../0134-style-import.md#선택자-안의-전역-클래스)

macOS ARM64, Node 24.20.0, Vite 8.3.1, Rspack 2.2.7, Lightning CSS 1.33.0을 사용했다. [변환 비교](comparison.json)에서 ed4240a79는 12개 입력을 모두 거부했다. card.module.css의 고정 이름 패턴은 spm_4_card_[local]이다. 지원하는 여섯 입력은 Vite preprocessCSS와 내보내기와 CSS가 같았다. 나머지 여섯 입력은 모두 BUILD였다. 전역 선택자만 있는 경우와 괄호 생략, 여러 클래스가 하나의 인자에 들어간 경우는 Vite가 받아도 거절한다.

[독립 HTML과 브라우저의 실행 결과](observation.json)에서 첫 번째와 두 번째 요소는 각기 다른 모듈의 tag를, 세 번째는 문서의 tag를 사용했다. Chrome 159에서 부모와 두 번째 요소의 open을 각각 껐다가 부모만 켜기, 둘 다 켜기, 두 번째만 켜기, 둘 다 끄기 순서로 바꿨다. 부모가 열리면 첫 번째만 왼쪽 여백이 9px 늘고 빨강이 초록으로 바뀌었다. 두 번째가 열리면 해당 요소만 여백이 20px 늘었다. 세 번째는 계속 왼쪽 8px, 보라색이었다. 양쪽 웹 청크가 5단계에서 세 요소의 위치·크기·색·내용과 일치했다.

Android와 iOS는 두 번들러의 스타일 자원 3개씩과 JS에서 가져온 키를 웹과 대조했다. 기기에서의 실행과 상태 변화는 검증하지 않았다.

## 재현

```sh
node --test packages/cli/test/css-classes.test.mjs
node tools/css-reference/script-styles.mjs --scope
```
