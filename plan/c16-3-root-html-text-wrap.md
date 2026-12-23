# C16.3 · 기본 HTML의 줄바꿈

기본 HTML 화면은 `overflow-wrap:anywhere`, `word-break:keep-all`, `white-space:pre-wrap`을 받지 않는다. 긴 주소가 상자를 넘지 않게 하거나 한국어를 띄어쓰기에서만 나누려고 하면 화면 전체가 오류가 된다. 속성을 지정하지 않아도 Chrome과 다른 곳에서 줄을 나누는 글자가 있다. Chrome은 `HHH/HHH`를 나누지 않지만 Spinon은 `/` 뒤에서 나누고, Chrome은 `한“글`을 따옴표 앞에서 나누지만 Spinon은 나누지 않는다.

## 구현 전 비교 모델

- Chrome 159에서 [HTML](../tests/fixtures/css/c16/root-html-text-wrap.html)과 [변경 코드](../tests/fixtures/css/c16/root-html-text-wrap-update.js)를 사용한다. 화면은 360 × 780 CSS px, 글꼴은 고정한 Ahem과 Noto Sans KR이다.
- 너비가 144px인 상자에 긴 주소를 쓰고 `overflow-wrap`을 `normal`에서 `anywhere`로 바꾼다. 상자 밖으로 넘치던 주소가 상자의 너비에서 나뉘고, 상자의 크기와 다른 글자는 그대로여야 한다.
- 내용 20종, `overflow-wrap` 3종, `word-break` 3종, `white-space` 6종의 모든 조합을 세 번씩 비교한다. 정렬, 쓰는 방향, 크기와 부모 배치는 돌려 가며 섞어 모두 3,240개다. 줄바꿈 속성을 넣은 무작위 문서 600개를 더한다. 절반은 Flex, 절반은 Grid가 중심이다.
- 3,840개 조건에서 상자와 줄의 기준선, 텍스트 노드가 줄마다 차지하는 왼쪽 끝과 너비, 낱말마다의 왼쪽 끝과 너비가 Chrome과 0.1 CSS px 이내로 맞아야 한다. 오류로 끝나는 조건도 실패로 센다.
- 글자 두 개 사이에서 줄이 나뉘는지는 따로 잰다. ASCII와 한글, 한자, 가나, 문장 부호, 단위 기호 등 101자를 두 글자씩 짝짓고, 앞뒤 글자 3종과 `word-break` 3종 및 `line-break:strict`를 곱해 모두 121,200쌍이다.
- 모바일 화면은 플랫폼 글꼴을 쓰므로 줄이 바뀌는 글자를 Chrome과 비교하지 않는다. 글자가 상자 안에 있는지와 줄의 수로 확인하고, 글자가 없는 곳의 색은 Chrome과 비교한다.

## 구현 전 관찰

[두 상태의 좌표](../tests/fixtures/css/references/root-html-text-wrap.json), [조건별 결과](../tests/fixtures/css/references/root-html-text-wrap-cases.json)와 [글자 쌍의 결과](../tests/fixtures/css/references/line-breaks.txt)를 고정했다. 구현 전 제품 코드로 같은 조건을 배치한 결과는 다음과 같다.

| 조건 | 일치 | 불일치 | 오류 |
| --- | ---: | ---: | ---: |
| 내용·줄바꿈 속성 조합 3,240개 | 460 | 20 | 2,760 |
| 무작위 문서 600개 | 15 | 0 | 585 |
| 글자 쌍 121,200개 | 113,803 | 7,397 | 0 |

## 줄을 나누는 규칙

- ASCII 글자 두 개 사이는 Chromium이 쓰는 표를 따른다. `/`, `?`, `%` 뒤에서 나눌 수 있는지가 여기에서 정해진다.
- 나머지는 [UAX #14](https://www.unicode.org/reports/tr14/)를 따르는 Parley의 결과를 쓴다. 따옴표가 한글이나 한자와 만나는 곳과 단위 기호가 괄호와 만나는 곳은 Parley의 자료가 Chrome보다 오래되어 직접 정한다.
- `word-break:keep-all`은 기본 규칙에서 글자와 숫자 사이를 나누는 자리만 뺀다. `break-all`은 기본 규칙에 영문과 숫자 사이를 나누는 자리를 더한다.
- `overflow-wrap:anywhere`는 최소 너비를 정할 때도 글자 사이를 나누고, `break-word`는 줄을 놓을 때만 나눈다.
- `pre-wrap`은 줄 끝의 공백을 상자 밖에 매단다. `break-spaces`는 공백도 글자처럼 자리를 차지하고 넘치면 다음 줄로 보낸다.

## 제외한 범위

- `line-break`. Chrome의 결과가 글의 언어에 따라 다르다. `lang="ko"`에서는 `strict`를 지정해도 바뀌지 않고, `zh`에서는 `auto`에서도 따옴표 앞뒤를 나눈다. 기본 HTML은 아직 글의 언어를 문단에 넘기지 않으므로 지금처럼 오류로 보고한다.
- `word-break:break-word`. 스타일 엔진이 읽지 못한다. `overflow-wrap:anywhere`가 같은 결과를 낸다.
- 보존한 공백을 `direction:rtl`인 문단에 놓는 규칙
- 보존한 탭 문자와 `span`에 따로 지정한 줄바꿈 속성
