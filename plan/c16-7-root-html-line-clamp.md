# C16.7 · 글의 줄 수 정하기

소식이나 상품의 설명을 두세 줄만 보이고 나머지를 `…`로 줄이는 화면이 많다. 이때 쓰는 `display:-webkit-box`와 `-webkit-line-clamp`를 스타일 엔진이 모르고 버려서 지금은 글이 모두 보인다. Chrome과 같은 줄까지만 보이게 한다. Chrome은 이 상자를 `display:flow-root`로 배치하므로 이 값도 함께 받는다.

## 구현 전 비교 모델

- [카드 489가지](../tests/fixtures/css/references/line-clamp.json)의 픽셀과 입력을 받는 요소를 Chrome 159와 비교한다. 줄 수를 정한 카드가 399가지, `flow-root`와 보통 블록을 겹쳐 놓은 카드가 90가지다. [배율 2.625](../tests/fixtures/css/references/line-clamp-2.625.json)에서는 80가지의 픽셀을 비교한다.
- [HTML](../tests/fixtures/css/c16/root-html-line-clamp.html)과 [변경 코드](../tests/fixtures/css/c16/root-html-line-clamp-update.js)를 사용한다. 두 줄만 보이던 첫 소식을 펼치면 네 줄이 모두 보이고 아래의 소식이 그만큼 내려가야 한다.

## 구현 전 관찰

- `-webkit-line-clamp`는 `display:-webkit-box`와 `-webkit-box-orient:vertical`(또는 `block-axis`)이 함께 있을 때만 효과가 있다. 이때 `display`의 계산값은 `flow-root`가 된다. `-webkit-box-pack`과 `-webkit-box-align`은 효과가 없다.
- 값은 1 이상의 정수다. `0`과 음수, 소수, `auto`는 없는 선언으로 본다. `calc()`의 결과는 반올림하고 1보다 작으면 1로 본다. 자손에게 이어지지 않는다.
- 높이에는 정한 수만큼의 줄만 넣는다. 나머지 줄도 그대로 놓이므로 `overflow:hidden`이 없거나 높이가 남으면 보인다. 문서를 스크롤할 수 있는 범위에도 들어간다.
- 줄이 더 있으면 마지막으로 보이는 줄에 `…`를 놓는다. 자리가 남으면 글의 바로 뒤에 놓고, 모자라면 `text-overflow`와 같은 방법으로 자른다. `text-overflow`에 다른 글을 정해도 이 줄에는 `…`를 놓는다.
- 줄임표의 자리는 줄을 정렬하기 전에 정한다. 그래서 가운데나 오른쪽으로 정렬한 줄에서는 줄임표가 상자의 밖으로 나가기도 한다.
- 줄바꿈으로 끝난 줄에서는 줄바꿈이 있던 자리에 놓는다. 줄바꿈을 품은 요소가 있으면 그 여백의 앞이다.
- 안에 블록이 있으면 블록 안의 줄까지 이어서 센다. 글 사이에 놓은 상자 안의 줄은 세지 않는다.
- 줄 수를 `none`으로 되돌리면 `-webkit-box`가 그대로 남는다. 글만 있으면 보통 블록과 같은 모양이지만 `text-overflow`의 효과가 없고, 바깥의 줄에는 마지막 줄 대신 첫 줄을 맞춘다.
- `flow-root`는 자식의 위아래 여백을 상자 안에 가둔다. 비어 있어도 자신의 위아래 여백을 합치지 않는다.

## 그리는 방법

- 스타일 엔진이 읽기 전에 CSS 원문에서 모르는 선언만 아는 이름으로 바꾼다. `display:-webkit-box`는 `list-item`을 빌리고 바로 앞에 표식을 적어 진짜 목록 항목과 구별한다. 나머지는 사용자 지정 속성으로 읽는다. 우선순위와 `!important`, `var()`는 엔진이 정한다. 오류의 자리는 원문의 자리로 되돌려 알린다.
- 문단에 높이로 셀 줄의 수를 넘기고, 줄은 끝까지 배치한다. 기준선도 셀 줄에서만 찾는다.
- 줄임표는 넘친 글을 줄이는 코드를 함께 쓴다.

## 포함하지 않는 것

- 안에 블록이나 표가 있는 상자의 줄 세기, 버튼의 줄 수
- 자식을 늘어놓는 옛 Flex 상자로서의 `display:-webkit-box`와 `-webkit-inline-box`
- 접두사가 없는 `line-clamp`. Chrome 159도 모른다.
