# C12.4 · 빈 div의 가시성

아래는 최초 단일 요소 구현의 검증 기록이다. 두 번째 숨김을 거부하던 조건은 [여러 빈 div의 가시성](c12-4-multiple-hidden-leaves.md)에서 제거했다.

[내부 계약 0058](../spec/internal/0058-c12-4-stacking-context.md)과 [상태 대장](../spec/STATUS.md)에 연결되는 제한 구현의 검증 기준이다. 정리한 범위 밖의 동작은 지원으로 표시하지 않는다.

1. [고정 Chrome 사전 비교](../spec/internal/evidence/c12-4-visibility-hidden-empty-leaf-precomparison-2026-12-18/README.md)에서 숨긴 요소가 차지하는 공간, 배경색과 입력 대상을 확인한다. 별도 26개 장면의 기준은 [인벤토리](../tests/fixtures/css/c12/stacking-context-inventory.json)와 [Chrome 결과](../tests/fixtures/css/references/c12-4-stacking-context-v1.json)다.
2. `RuntimeBlockFlexStackingV1`에서 루트 이외의 빈 HTML div 하나만 숨긴다. 계산된 가시성은 스타일 계층에서 읽고, 레이아웃 프레임을 보존하며 페인트 순서와 입력 대상에서는 제거한다. 숨김 수는 문서 전체에서 센다. 비어 있지 않은 노드, 루트, 다른 이름이나 네임스페이스, 표시가 억제된 노드, 두 번째 숨김, collapse, 지원하지 않는 프로필은 거부한다.
3. [투명도 경계](c12-4-opacity-profile-boundary.md)를 적용한다. 거부된 변경이나 표시 순서 경합에서 잘못된 장면을 제출하지 않는다. 동일 호스트에서 올바른 입력으로 복구해야 한다. [Metal의 초기화 순서](c12-4-metal-initialization.md)도 검증한다.
4. 양 플랫폼에서 26개 장면과 77개 노드를 대조한다. 지원 22개와 기대 거부 4개, 프레임 66개(허용 오차 0.5 CSS px)와 display:none의 영 프레임 하나를 요구한다. Android는 23개, iOS는 9개 표본의 실제 표면 색을 기준값과 대조한다.
5. [실행 결과와 한계](../spec/internal/evidence/c12-4-visibility-hidden-empty-leaf-runtime-2026-12-18/mobile-verification-2026-12-20.md)를 기록한다. 검증용 코드 분리와 소스 해시를 확인하고 승인된 파일만 전송한다. 전체 CSS 지원과 실기기 성능 평가는 별도다.
