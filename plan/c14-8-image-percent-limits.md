# C14.8 · 이미지의 백분율 최소·최대 크기

기준 커밋 `cb7a44e6e`의 [이미지 비율과 길이 제한](c14-7-image-ratio-limits.md)에서 거부하는 백분율 제한을 기본 HTML 앱의 디코드된 정적 PNG에 연결한다. 부모의 콘텐츠 영역이나 Grid 항목 영역을 기준으로 `min-width`, `max-width`, `min-height`, `max-height`를 해석한다.

## 구현 전 비교 모델

- [공통 HTML](../tests/fixtures/css/c14/image-percent-limits.html)의 24 × 16px 그림에 원본과 다른 비율을 준다. 240px 행에서 첫 그림의 [너비 상한을 30%에서 50%로 변경](../tests/fixtures/css/c14/image-percent-limits-update.js)한다. 너비가 72px에서 120px로 바뀌면 오른쪽 그림 두 개는 48px 밀리고, 다음 행과 하단 막대는 24px 내려가야 한다. 상한을 화면 너비나 그림의 자연 너비에서 계산하면 실패한다.
- Chrome 159에서 디코드와 두 프레임을 기다려 [변경 전후 좌표](../tests/fixtures/css/references/image-percent-limits.json)와 [배치별 비교값](../tests/fixtures/css/references/image-percent-limits-cases.json)을 먼저 고정한다. Block, Flex 네 방향과 Flex 안 Grid에 동일한 입력을 적용한다. 백분율과 고정 길이의 충돌, 비율 우선순위, 상한 0%, 100% 초과, 소수, 늘이기, 테두리와 패딩, 부모 크기 확정 전 측정을 비교한다. 자동 높이에서 백분율을 임의의 뷰포트 높이로 대체하지 않는다.
- 호스트에서는 그림의 자연 크기와 계산 비율이 일치하고 조합별 너비와 높이 차이는 각각 1/64 CSS px 이내여야 한다. 공통 장면의 좌표와 크기, 그리기 상자, 맞춤과 터치 영역은 초기 → 변경 → 초기 순서로 확인한다.
- Android API 37 ARM64 에뮬레이터와 iPhone 17 Pro iOS 26.2 시뮬레이터에서 동일한 HTML과 V8 변경을 순차 실행한다. 2.625배와 3배 Chrome 원본에 대해 그림과 테두리, 막대 경계 차이가 1물리 픽셀 이내이고 네 사분면 내부 색이 지정색과 채널별 2 이내인지 확인한다. 이전 화면 재사용과 변경 누락을 검출하고 기본 앱을 복원해 패키지를 확인한다.
- 기존 길이 제한, 일반 요소와 Grid 전용 측정, 이미지가 누락되거나 아직 디코드되지 않은 입력의 동작을 확인한다. 이 범위에 혼합 단위 계산식이나 로딩 전 크기 예약을 포함하지 않는다.
