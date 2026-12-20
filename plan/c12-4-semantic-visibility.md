# C12.4 · HTML 구조 요소의 가시성

[상위 계획](c12-4-stacking-context.md) · [계약](../spec/internal/0058-c12-4-stacking-context.md) · [입력](../tests/fixtures/css/c12/semantic-visibility.json) · [비교값](../tests/fixtures/css/references/c12-4-semantic-visibility.json)

## 범위

HTML 네임스페이스에서 기존 `div`와 같은 Block 또는 Flex 상자를 만드는 `main`, `section`, `article`, `aside`, `nav`, `header`, `footer`에 숨김과 재표시를 적용한다. 호스트 루트, 일반 흐름, 위치 지정 요소에 동일하게 적용한다. 대상은 비어 있거나 요소만 직접 자식으로 갖는 상자다. 요소 이름과 부모 관계를 보존한다. 브라우저의 기본 스타일, 접근성 역할, 텍스트 처리 및 공개 HTML 적합성은 이 작업에서 판정하지 않는다.

## 구현 전 비교

Chrome for Testing 157.0.8103.79에서 화면 320×240 CSS px, DPR 1로 고정했다. 배경은 #112233이고 컨테이너는 (10, 10)에서 235×90이다. 일곱 요소는 모두 명시적으로 block과 absolute를 사용한다. 같은 문서에서 main의 스타일만 바꿨다. 입력 대상은 `elementsFromPoint`에 나온 일곱 요소 중 맨 위 요소다.

| 상태 | (75, 45) | (160, 45) | (75, 25) | (195, 80) |
| --- | --- | --- | --- | --- |
| main 숨김 | article #16a085 | footer #fac031 | 배경 | 배경 |
| main 표시 | nav #3366cc | footer #fac031 | header #ff2200 | main #df4545 |
| main 배치 제외 | 배경 | 배경 | 배경 | 배경 |

(275, 100)은 항상 배경이다. 처음 두 상태의 일곱 프레임은 같고 마지막 상태에서는 모두 사라진다. 명시적으로 보이게 한 두 요소도 배치 제외를 벗어나지 않는다.

## 판정

- 같은 입력을 쓰는 Rust 검사는 CSS 좌표와 크기, 배경으로 떨어지는 입력을 포함해 다섯 점의 대상을 정확히 비교한다. 처음에는 루트와 컨테이너 다음에 article, footer만 그린다. 표시 시에는 각 맥락의 쌓임 순서를 검증한다.
- 일곱 이름 각각을 호스트 루트와 자식으로 바꿔 확인한다. Flex 순서와 CSS 변수 상속도 확인한다. HTML 이외의 네임스페이스, 이 목록 밖 이름, 직접 텍스트 자식, collapse, 다른 런타임 프로필의 거부 조건을 유지한다.
- 모바일에서는 첫 상태를 별도 장면으로 추가한다. Android API 37 AVD와 iOS 26.2 시뮬레이터의 V8 경로에서 두 컨테이너와 일곱 요소의 프레임 및 그리기 순서를 확인한다. Android PixelCopy 세 점과 iOS Metal 한 점(75, 45)은 Chrome PNG와 RGBA 오차 0이어야 한다. 원래 기하 비교 26개와 추가 장면 네 개의 입력을 유지한다.
- 검증 빌드에서만 새 장면을 사용할 수 있어야 한다. 실기기, OS 입력, 모든 HTML 요소 및 C12.4 전체는 미완료로 둔다.
