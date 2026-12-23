# C19.5 · 어두운 화면의 글자색

`color-scheme:dark`인 페이지는 바탕을 `#121212`로 칠하지만 색을 정하지 않은 글자를 검은색으로 그린다. 글자가 거의 보이지 않는다. [C19.4](c19-4-root-html-colors.md)에서 시스템 색을 Chrome과 비교하다가 찾았다.

## 구현 전 비교 모델

- Chrome 159에서 `<meta name="color-scheme">` 13가지와 `html`의 스타일 8가지, OS의 설정 2가지를 짝지은 [208개 페이지](../tests/fixtures/css/references/color-schemes.json)를 연다. 색을 정하지 않은 글자, `light-dark()`로 정한 글자, 안쪽에서 `color-scheme`을 바꾼 글자의 색과 페이지의 바탕색이 모두 같아야 한다.
- 모바일 화면은 [HTML](../tests/fixtures/css/c19/root-html-color-scheme.html)을 어두운 화면으로 열고 [V8 코드](../tests/fixtures/css/c19/root-html-color-scheme-update.js)로 밝은 화면으로 바꾼다. 상자는 움직이지 않고, 글자를 뺀 모든 픽셀이 같은 배율의 Chrome 화면과 같아야 한다.

## 구현 전 관찰

- Chrome은 `html`이 고른 화면에 맞춰 글자의 기본색을 검은색이나 흰색으로 정하고 물려준다. 안쪽 요소에서 `color-scheme`을 바꿔도 물려받은 글자색은 그대로다.
- `color-scheme`을 쓰지 않은 페이지는 OS가 어두운 화면이어도 밝다. 스타일 엔진은 이때 OS의 설정을 따르므로 바탕과 `light-dark()`의 결과가 어긋난다.
- `only`는 처음과 끝에 쓸 수 있고 고르는 화면을 바꾸지 않는다. 모르는 이름은 무시한다. `<meta>`의 값이 문법에 맞지 않으면 밝은 화면이다.

## 색을 정하는 규칙

- 기본 스타일시트의 `:root`에 문서가 받는 화면과 `color:light-dark(#000, #fff)`를 넣는다. 바탕과 글자가 항상 같은 화면을 따른다.
- 바탕색은 장면과 함께 계산한다. 환경을 정할 때 한 번만 계산하면 그 뒤에 스크립트가 바꾼 배경이 반영되지 않는다.

## 제외한 범위

- 요소에 `color-scheme:normal`을 직접 쓴 경우와 `color:initial`
- `ButtonFace` 같은 시스템 색의 값
- 실행 중에 `<meta name="color-scheme">`을 바꾸는 경우
