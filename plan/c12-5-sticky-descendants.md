# C12.5 · 세로 sticky 상자와 자손의 이동

상태는 [구현 상태 대장](../spec/STATUS.md)에서 관리한다. 이 계획은 `c12-5-sticky-fixture-test`와 기존 overflow clip 프로필에 한정한다.

## 범위와 동작

- 가까운 세로 scroll owner와 부모 content box로 위치를 결정하는 기존 top 전용 sticky 한 개를 유지한다. 자손을 그리는 경우 sticky와 자손은 block 또는 flow-root이고 각 축 overflow는 visible 또는 clip이어야 한다. 자손 위치는 static 또는 relative만 허용한다.
- 프레임의 원본은 레이아웃 결과다. 스크롤을 적용한 sticky의 정상 위치와 제약 적용 위치의 차이를 구한다. 같은 scroll owner 계열인 자손에게 이 차이를 한 번만 더한다. 페인트 순서가 달라도 결과는 같다.
- sticky 자신 및 내부 요소가 만드는 clip만 함께 옮긴다. 바깥 scrollport의 경계는 유지한다. 그리기와 입력 모두 새 스냅샷의 좌표를 쓴다. 예상하지 않은 owner, 중복 sticky, 없는 기준 상자는 거부한다.
- display:none 하위 트리는 제외한다. 텍스트, 자손의 별도 스크롤, absolute·fixed·다른 sticky, 가로 및 bottom 고정, 일반 CSS 지원은 범위 밖이다.

## 구현 전 비교와 통과 기준

[HTML](../tests/fixtures/css/c12/position-sticky-descendants.html)을 Chrome에서 360×260 CSS px, DPR 1로 열어 [비교 자료](../tests/fixtures/css/references/c12-5-sticky-descendants.json)를 고정했다. 각 상태의 outer와 inner에 scrollTop을 지정하고 같은 작업에서 getBoundingClientRect, elementFromPoint를 읽고 뒤이어 캡처한 PNG에서 RGBA를 읽는다. 좌표와 색은 같은 순서로 기록한다.

- 초기 sticky 상단은 118px, 안쪽 27·28·29px에서 91·90·90px이다. 바깥 24px와 안쪽 96px를 함께 적용하면 66px이다. 안쪽 162·163·212px에서 90·89·40px이며 역방향으로 원점에 돌아온다.
- 14개 상태의 상자 7개 위치·크기는 각각 0.5 CSS px 이내, 상태별 9개 입력 지점은 대상 ID가 같아야 한다. 부모가 고정될 때 손자의 상대 위치와 잘린 부분의 형제 입력을 구별한다. 74px 지점은 안쪽 스크롤 상자의 테두리도 검사한다.
- 안쪽 160px에서 (52,100)은 손자 #3355dd, (200,100)은 부모 #db3344다. 기존 안쪽 212px 장면과 별도로 Android 및 iOS에서 두 점씩 표면을 읽고 불투명 RGBA를 비교한다. 에뮬레이터와 시뮬레이터 증거를 실기기 결과와 구분한다.
- 기본 빌드의 제외, 잘못된 제약 거부, 기존 자손 없는 장면을 확인한다. 이 실험으로 C12.5 전체를 완료 처리하지 않는다.
