# C18.7 · 정적 PNG의 픽셀 표현

기준 커밋 `1b0006d38`의 기본 HTML은 `image-rendering:pixelated` 선언을 만나면 장면을 만들지 않는다. [계약 0066](../spec/internal/0066-c18-3-object-fit-position.md)의 기본 HTML에서 사진과 픽셀 그림을 함께 그릴 수 있게 한다. C18.3과 C18.4의 전용 입력은 기존 제한을 유지한다.

## 비교 기준

- [같은 HTML](../tests/fixtures/css/c18/image-sampling.html)을 Chrome 159, 360 × 780 CSS px, DPR 1로 실행한다. [사전 측정](../tests/fixtures/css/references/image-sampling.json)에 상자, 원본 크기, 계산된 속성과 후속 막대의 좌표를 고정한다. 첫 줄 부모의 속성만 [변경](../tests/fixtures/css/c18/image-sampling-update.js)하면 첫 그림만 상속으로 바뀐다. 명시적인 두 형제와 다른 줄의 좌표·색은 그대로여야 한다.
- Chrome에서 8 × 8px 네 색 원본을 80, 76, 75, 20, 18, 13px로 확대하고 48 × 48px 원본을 31, 32px로 축소했다. `pixelated`와 `crisp-edges`는 매번 네 색을 유지했다. `auto`에서는 중간색이 생겼다. [CSS Images 3의 배율 처리](https://www.w3.org/TR/css-images-3/#the-image-rendering)의 소수 배율 2단계 처리는 이번 Chrome 결과와 차이가 있다. 제품 기본 경로는 측정한 Chrome의 최근접 샘플링에 맞춘다.
- 8 × 8px 원본은 (x + y)를 4로 나눈 나머지가 남색, 노랑, 청록, 빨강 순이다. 48 × 48px 원본은 3 × 3px씩 같은 색이다. 반투명 줄의 남색은 투명, 노랑은 알파 128이다. 좌표와 원색으로 예상값을 만들고 실제 화면을 비교한다. `cover` 줄은 80 × 80px 그림을 콘텐츠 원점에서 (−8, −32)px 옮겨 80 × 56px 영역으로 자른다.
- Rust에서 HTML → Stylo → 레이아웃 → 장면의 상자와 맞춤 좌표는 1/64 CSS px 이내, 모드와 이미지 수는 정확히 일치해야 한다. 같은 노드에서 샘플링만 바꾸면 디코드 버퍼를 재사용하되 GPU 캐시는 다른 샘플링을 구분해야 한다. 위치 변경, 상속 재계산, 초기값과 잘못된 값, 다른 속성의 오류가 사라지지 않는지도 확인한다.
- Chrome, Android API 37 ARM64 에뮬레이터와 iPhone 17 Pro iOS 26.2 시뮬레이터에서 초기·변경 화면을 각각 확인한다. 최근접 모드는 원본 픽셀 경계에서 물리 1px보다 먼 점에 올바른 색이 나와야 한다. 경계에서도 두 원색을 섞지 않는다. 불투명 내부와 배경은 RGB 채널별 2 이내, 반투명은 배경 위에 합성한 값으로 확인한다. `auto` 대조군에서는 중간색이 생겨야 한다. 테스트 입력이 기본 빌드에 남지 않는지 확인하고 원래 앱을 복원한다.
