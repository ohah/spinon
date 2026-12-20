# C14.10 · 이미지 너비와 높이의 계산식

[앞 단계](c14-9-image-math-limits.md)의 크기 제한과 함께 기본 HTML에서 디코드된 PNG의 `width`와 `height`를 계산한다. 기존 CSS 계산기를 사용해 길이와 백분율을 섞은 `calc()`, `min()`, `max()`, `clamp()`를 평가한다. 한 축만 정해지면 자연 비율과 지정 비율 중 선택한 값을 쓰고 두 축이 정해지면 각 축의 제한을 따로 적용한다. 퍼센트 기준이 달라질 때 저장한 계산식을 훼손하지 않고 다시 평가해야 한다.

## 구현 전 비교 모델

- 기준은 Chrome 159다. [장면](../tests/fixtures/css/c14/image-size-math.html)을 360 × 780 CSS px로 열고 PNG 디코드와 두 프레임을 기다린다. [변경 코드](../tests/fixtures/css/c14/image-size-math-update.js)로 240px 행의 첫 그림 너비을 `calc(40% - 24px)`에서 `calc(60% - 24px)`로 바꾼다. 2 대 1 그림은 72 × 36px에서 120 × 60px가 된다. 옆 그림 둘과 이후 행이 각각 48px, 24px 이동해야 한다.
- 변경 전후의 [좌표](../tests/fixtures/css/references/image-size-math.json), [크기 조합](../tests/fixtures/css/references/image-size-math-cases.json), [부모 조건](../tests/fixtures/css/references/image-size-math-parents.json)을 제품 변경 전에 측정한다. 고정된 부모 하나로만 비교하면 계산식을 상수로 접거나 화면 너비를 기준으로 삼은 오류를 놓칠 수 있다. 부모 콘텐츠와 Grid 영역, 미정 크기와 0, 백분율이 있는 높이의 순환, 연산 우선순위와 음수의 0 하한을 구분한다.
- 호스트 Rust에서 Block, Flex 네 방향, Flex 안의 Grid에 같은 입력을 적용한다. 각 축 크기는 기준과 1/64 CSS px 이내, 계산 비율과 부모별 크기·상대 위치는 정확히 일치해야 한다. 초기 → 변경 → 초기 문서의 좌표·그림 영역·터치 대상도 확인한다. 일반 요소와 이미지 미완료, 잘못된 계산식의 기존 오류 처리를 검토한다.
- Android API 37 ARM64 에뮬레이터와 iOS 26.2 iPhone 17 Pro 시뮬레이터를 순차 실행한다. 공통 장면의 HTML·V8 번들을 대조하고 같은 배율의 Chrome과 비교한다. 그림·테두리·하단 막대의 경계 오차는 1물리 픽셀 이내로 제한하고 사분면 내부 표본은 지정색과 RGB 채널별 2 이내인지 확인한다. 캡처 재사용과 계산식 변경 누락을 검출하고 기본 앱 복원 후 검사 자료가 섞이지 않았는지 확인한다.
