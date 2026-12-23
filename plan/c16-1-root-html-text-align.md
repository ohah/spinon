# C16.1 · 기본 HTML의 글자 정렬

기본 HTML 화면은 `text-align:start`만 받는다. 제목이나 버튼에 `text-align:center`를 지정하면 화면 전체가 오류가 된다. 버튼은 값을 지정하지 않아도 Chrome과 다르다. Chrome은 버튼의 글자를 가운데에 놓지만 Spinon은 왼쪽에 놓는다.

## 구현 전 비교 모델

- Chrome 159에서 [HTML](../tests/fixtures/css/c16/root-html-text-align.html)과 [변경 코드](../tests/fixtures/css/c16/root-html-text-align-update.js)를 사용한다. 화면은 360 × 780 CSS px, 글꼴은 고정한 Ahem과 Noto Sans KR이다.
- 제목의 정렬을 `start`에서 `center`로 바꾼다. 글자만 가운데로 옮겨지고 상자와 다른 글자는 그대로여야 한다.
- 내용 16종, 정렬 6종, `white-space` 4종, 쓰는 방향 2종의 모든 조합을 세 번씩 비교한다. 크기 9종과 부모 배치 7종은 돌려 가며 섞어 모두 2,304개다. 정렬을 넣은 무작위 문서 600개를 더한다. 절반은 Flex, 절반은 Grid가 중심이다.
- 2,904개 조건에서 상자와 줄의 기준선뿐 아니라 텍스트 노드가 줄마다 차지하는 왼쪽 끝과 너비도 Chrome과 0.1 CSS px 이내로 맞아야 한다. 오류로 끝나는 조건도 실패로 센다.
- 모바일 화면은 플랫폼 글꼴을 쓰므로 글자의 모양을 Chrome과 비교하지 않는다. 상자 안에서 글자의 왼쪽과 오른쪽에 남은 너비로 정렬을 확인하고, 글자가 없는 곳의 색은 Chrome과 비교한다.

## 구현 전 관찰

[두 상태의 좌표](../tests/fixtures/css/references/root-html-text-align.json)와 [조건별 결과](../tests/fixtures/css/references/root-html-text-align-cases.json)를 고정했다. 구현 전 제품 코드로 같은 조건을 배치한 결과는 다음과 같다.

| 조건 | 일치 | 좌표 불일치 | 오류 |
| --- | ---: | ---: | ---: |
| 내용·정렬·공백·방향 조합 2,304개 | 236 | 100 | 1,968 |
| 무작위 문서 600개 | 1 | 0 | 599 |

일치한 조건은 정렬이 `start`이고 왼쪽에서 오른쪽으로 쓰는 문단이다. 좌표가 다른 조건에는 `direction:rtl`인 문단과 버튼이 있다. 자동으로 줄을 바꾼 곳의 공백이 줄의 너비에 들어가 글자가 왼쪽으로 밀렸고, 최소 내용 너비도 넓어졌다.

## 줄을 놓는 규칙

- 상자의 너비에서 보이는 내용의 너비를 빼 남은 공간을 구한다. 자동으로 줄을 바꾼 곳의 공백은 내용에 넣지 않는다.
- 남은 공간이 없으면 정렬하지 않고 줄이 시작하는 쪽에 붙인다.
- `justify`는 자동으로 바꾼 줄에만 적용한다. 남은 공간을 띄어쓰기 뒤와 한자·가나의 양옆에 똑같이 나눈다.
- `button`에는 기본 스타일로 `text-align:center`를 준다.

## 제외한 범위

- `text-align-last`, `text-justify`, 블록까지 옮기는 `-webkit-center`
- 아랍 문자나 히브리 문자처럼 오른쪽에서 왼쪽으로 쓰는 글자. 이번에는 `direction:rtl`인 한글과 영문 문단만 비교한다.
