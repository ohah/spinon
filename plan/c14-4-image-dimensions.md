# C14.4 · HTML 이미지의 너비와 높이

기본 앱에서 HTML `img`의 `width`와 `height`를 Stylo의 표시 힌트로 전달한다. CSS로 해당 축을 지정하면 CSS가 이긴다. 두 길이가 만드는 비율은 원본을 알 수 없을 때의 후보이므로 디코드한 PNG의 자연 크기를 덮어쓰지 않는다.

## 비교 기준

- [HTML 크기 파싱](https://html.spec.whatwg.org/multipage/common-microsyntaxes.html#rules-for-parsing-dimension-values)과 [이미지 표시 규칙](https://html.spec.whatwg.org/multipage/rendering.html#images-3)을 기준으로 Chrome 159에서 원본 24 × 16px의 PNG를 측정한다. 예비 비교에서 너비 72, 높이 30을 같이 주면 72 × 30px, 계산 비율은 `auto 72 / 30`이다. CSS로 높이만 `auto`로 바꾸면 72 × 48px이다. 더하기 기호, 빼기 기호 또는 점으로 시작하는 값은 무시하고, `7.%`는 7%, `2 %`는 2px가 된다.
- [공통 HTML](../tests/fixtures/css/c14/image-dimensions.html)의 블록·Flex·Grid에 단일 축, 두 축, 백분율, 숨김, 0, 소수, 테두리, CSS 덮어쓰기와 잘못된 속성을 함께 넣는다. 360 × 780 CSS px, DPR 1에서 디코드 후 상자와 계산된 비율을 기록하고 첫 이미지의 너비를 변경 후 복원한다. 고정한 두 입력의 각 상자와 원본 크기를 Rust에서 대조한다. 경계는 1/64 CSS px 이내, 비율 문자열과 이미지 수는 정확히 일치해야 한다.
- Android API 37 ARM64 에뮬레이터와 iOS 26.2 시뮬레이터에서 공통 입력을 각각 기본 앱의 루트 HTML로 실행한다. 각 그림과 후속 막대의 좌표를 화면 배율과 원점에 맞게 바꿔 물리 1px 이내로 비교한다. 단색 부분은 RGB 채널별 2까지 허용한다. 기본 앱을 복원하고 비교 입력이 포함되지 않았는지 점검한다.
- 파싱 실패, 다른 요소·이름공간으로의 누출, 속성에서 추가 CSS 선언이 생성되는 경우, 작성자 규칙에 대한 우선순위 역전, 형제 간 값 재사용 및 속성 변경 뒤의 잔존 여부를 점검한다. 양 축이 있어도 손상된 이미지와 지원하지 않는 자원을 허용하지 않는다. 크기 속성을 DOM의 `style` 문자열이나 이미지 리소스 크기로 복사하지 않는다.
- [속성 변경 스크립트](../tests/fixtures/css/c14/image-dimensions-update.js)로 같은 HTML에서 첫 이미지의 높이를 30으로 설정하고 너비를 108로 바꾼 뒤 높이를 삭제한다. 원본 비율에 따라 108 × 72px로 그려지고 뒤의 행은 24px 이동해야 한다. 모바일에서는 각각의 최종 상태를 비교한다.
- 원격 이미지, 반응형 소스 선택, 디코드 전 배치와 `HTMLImageElement` 전용 JavaScript 속성은 별도 작업이다. 기존 레이아웃의 CSS 지원 범위와 비율 제약은 유지한다.
