# C23.4 · 도형으로 자른 상자

[CSS Masking 1](https://www.w3.org/TR/css-masking-1/#the-clip-path)과 [CSS Shapes 1](https://www.w3.org/TR/css-shapes-1/#basic-shape-functions)에 따라 `clip-path`가 칠하는 영역과 입력 대상에 미치는 영향을 확인한다. 기준은 Chrome 159다.

- [문서](../tests/fixtures/css/c23/root-html-clip-path.html)의 테두리 상자를 기준으로 `inset()`과 둥근 모서리, `circle()`, `ellipse()`를 비교한다. 백분율과 계산식, 가장 가깝거나 먼 변, 옮긴 중심, 빈 영역, 부모와 자식이 각각 자른 영역, `none`으로 복귀하는 경우를 포함한다.
- [변경 전후](../tests/fixtures/css/c23/root-html-clip-path-update.js)의 12개 상자가 같은 자리에 있는지 확인한다. 정해 둔 63개 점에서 주위 2px 안쪽의 입력 대상도 모두 같은 지점만 색과 입력 판정에 쓴다. 도형의 경계에 걸친 점은 브라우저에서 먼저 제외한다. 각 상자마다 적어도 24점을 남긴다.
- Chrome과 Rust의 입력 대상은 같아야 한다. 바깥 상자와 안쪽 두 요소의 색을 구별한다. 두 상태에서 Android와 iOS의 RGB도 같은 지점에서 비교하며 채널 차이는 3 이하로 제한한다.
- 위치를 정하는 기준이나 상자 크기는 달라지지 않는다. 쌓임 맥락을 만들고 절대 위치 자손도 함께 자른다. 기존 `overflow`와 변환에 의한 잘림이 사라지지 않는지 확인한다. 다각형과 SVG 경로, 글줄의 일부만 차지하는 인라인 등 지원할 수 없는 조합을 적용한 것으로 간주하지 않는다.

## 구현 전 관찰값

[Chrome 159의 기준 파일](../tests/fixtures/css/references/root-html-clip-path.json)은 바깥 상자를 `o`, 안쪽 상자를 `a`, 그 자식을 `d`, 제외하는 경계점을 `-`로 적는다. 처음은 각각 318, 226, 133점으로 677점이고, 변경 후는 279, 236, 137점으로 652점이다. 10번째 견본은 처음 63점 모두 바깥이 보이다가 변경하면 안쪽과 자식이 보인다. 12번째 견본은 반대다.
