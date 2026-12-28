# S08 · SC-CSS-001 블록 배치와 불투명 표본

2026-12-28 · `0.1.0-draft` · [제안 시나리오](../spec/0009-conformance-scenarios.md) · [고정 입력](../tests/fixtures/css/c08/block-flow-inventory.json)

[Chrome 154.0.8037.98 기준 파일](../tests/fixtures/css/references/c08-block-flow-v1.json)의 SHA-256은 caf197670dadb46d47d0e8be95ce4beba662d0d13342210bdb433a3967db0d60이다. 기준을 새 브라우저로 덮어쓰지 않는다. 이 파일의 HTML, inventory, 모바일 JS와 캡처 도구 해시도 대조한다.

- Node 24, macOS ARM64에서 Chrome 159를 임시 프로필로 연다. en-US, UTC, light, coarse, hover none으로 HTML 원본을 실행한다. 모바일은 Android 17 ARM64 AVD와 iOS 26.2 Simulator에서 기존 C08 V8·Stylo·Taffy 검증용 경로를 사용한다. 기기 고유 화면 배율과 독립적인 320×240, 640×480 물리 픽셀 표면을 만들고 320×240 CSS px, DPR 1·2로 각각 레이아웃한다. 모바일은 light, 모바일 미디어 환경을 지정한다. 실제 기기의 글꼴·로케일은 Chrome과 다를 수 있다.
- 기준의 9개 ID가 순서대로 한 번씩 있어야 한다. display, background-color, color, font-size, font-family를 문자열 그대로 대조한다. 기본 글꼴이 다른 경우도 차이로 남긴다. 좌표와 너비·높이는 각 0.5 CSS px 이하 오차만 허용한다. hidden과 hidden-child는 네 값이 모두 정확히 0이며 그리기 목록에 없어야 한다. group은 투명하다.
- 웹은 PNG, Android는 PixelCopy의 sRGB ARGB_8888, iOS는 Metal 표면의 RGBA 8비트 읽기를 쓴다. [0009](../spec/0009-conformance-scenarios.md)의 6개 CSS 좌표에 각각 DPR을 곱해 내림한 불투명 표본을 정확히 비교한다. CSS 상자 색을 픽셀 결과로 대체하지 않는다. 표면 크기와 배율이 다르거나 한 건이라도 누락되면 실패다. 합성 완료와 실기기는 이 검사로 판정하지 않는다.
- 오래된 배치, 노드 중복·누락, 숨김 노드 노출, 표본 오염과 잘못된 배율에 대한 거부를 확인한다. 의도적으로 훼손한 기록과 실제 앱에서의 거부를 구별한다. 모바일 전용 관찰 ABI와 고정 입력은 명시적으로 선택한 fixture-test에만 넣고 기본 및 제품 라이브러리와 비교한다.

## 실행 전 발견한 공통 테스트 오류

검증용 기능을 선택하면 기존 C11.4 trace 검사 두 곳에서 RuntimeLayoutCompleted의 used_box_edges 필드가 없어 E0063이 났다. 계산한 상자가 없는 기존 빈 배치에는 빈 맵을 넣는다. 함께 활성화되는 C11 그리드 테스트의 11개·9개 위치 인자도 Clippy 기준을 넘었다. 하이픈 7행은 구조체 필드로 지정하고 가나 9행은 최소·최대 너비와 높이를 각각 묶는다. 문자열, 행 순서, 측정값과 실패 단언은 유지한다. 같은 기능을 선택한 전체 대상 Clippy와 해당 단위 검사에서 다시 확인한다.

## 첫 실행 뒤 반례 보강

첫 Android 표면은 draw 뒤 렌더러를 폐기하고 PixelCopy를 요청해 3을 반환했다. 같은 검증 앱에서 렌더러를 복사 완료까지 유지하고 두 배율을 다시 확인한다. 첫 환경 번호가 0이라 불일치 번호 1은 미래 값이다. 최종 검사에서는 반대 배율에서 먼저 배치를 발행하고 목표 배율로 한 번 바꾼 뒤 이전 환경 번호를 실제로 재사용한다. 이전 배치에는 draw를 호출하지 않는다.

[기존 C08 계약](../spec/internal/0046-c08-block-paint.md)은 사용자 에이전트 기본 글꼴을 진단용으로만 본다. 첫 검사에서 기본 글꼴 이름에 차이가 있었다. SC-CSS-001의 원래 문자열 일치 판정은 유지하고 C08 계약의 결과도 따로 출력한다. 현재 차이를 고정한 회귀 검사는 다른 속성의 차이나 매개변수 누락을 허용하지 않는다.
