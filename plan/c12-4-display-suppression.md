# C12.4 · 배치에서 제외된 하위 트리의 가시성

> 아래의 루트 거부 조건은 이 단계의 기록이다. [후속 계획](c12-4-root-visibility.md)에서 HTML div 루트로 지원 범위를 넓혔다.

[쌓임 맥락](c12-4-stacking-context.md) · [비교 입력](../tests/fixtures/css/c12/suppressed-visibility.json) · [Chrome 관찰값](../tests/fixtures/css/references/c12-4-suppressed-visibility.json)

## 구현 전 비교

Chrome for Testing 157.0.8103.79에서 여백 0, 320×240 CSS px, DPR 1, 배경 #112233과 (10, 10)의 235×90 상대 위치 컨테이너를 사용했다. 외부 리소스와 애니메이션은 없다. 같은 부모의 style 속성을 두 번 교체했다. 각 단계에서 getClientRects, getBoundingClientRect, 계산된 가시성, elementsFromPoint와 불투명 PNG를 읽었다.

| 단계 | 부모와 자식 둘 | 다음 블록 시작점 | (75, 45) | (75, 95) |
| --- | --- | --- | --- | --- |
| none | 각각 박스 0개 | (10, 10) | next · #ff8800 | 배경 · #112233 |
| block | 각각 (10, 10) 110×60 | (10, 70) | shown · #00bbaa | next · #ff8800 |
| 다시 none | 각각 박스 0개 | (10, 10) | next · #ff8800 | 배경 · #112233 |

## 구현과 판정

- RuntimeBlockFlexStackingV1에서 비루트 HTML div의 `visibility:hidden`과 자신 또는 조상의 `display:none`을 함께 허용한다. 배치 억제 중에는 명시적 `visible` 자손도 그리기와 입력에서 제외한다. 부모가 다시 배치되면 가시성 상속과 쌓임 규칙을 적용한다.
- 배치에서 제외된 요소의 기존 내부 프레임은 (0, 0, 0, 0)이다. 누락·유효하지 않은 값·0이 아닌 잔여 좌표나 크기가 있으면 새 장면을 거부한다. 보이는 크기 0 박스는 배치 억제로 간주하지 않는다. 숨긴 루트·텍스트 자식·HTML div 외의 숨김·collapse·지원 밖 투명도·다른 프로필 제한을 유지한다.
- Rust에서 각 단계의 프레임·명령·입력 대상과 Flex, 절대 위치, 고정 위치, CSS 변수 조합을 비교한다. Android API 37 AVD와 iOS 26.2 Simulator에서 같은 호스트로 세 번 실행한다. 문서 리비전은 증가하고 여섯 노드 ID는 유지되어야 한다. 페인트 대상은 루트·컨테이너·next이며 중간 단계에는 next 뒤에 shown을 그린다.
- 두 플랫폼의 프레임과 순서를 세 단계 모두 비교한다. 마지막 단계는 Android PixelCopy와 iOS Metal 표면의 (75, 45)를 Chrome과 비교한다. CSS 정수와 8비트 RGBA는 오차 없이 판정한다. 초기·중간 모바일 픽셀과 OS 터치, 실기기 GPU, 전체 C12.4 완료는 판정하지 않는다.
- 기존 26개 기하 장면은 그대로 두고 추가 장면을 별도 집계한다. 기본 빌드에 새 장면과 전환 코드가 들어가지 않는지 검증 빌드와 대조한다.
