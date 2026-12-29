# S08 · 블록의 기본 글꼴이 정해지는 위치

2026-12-29 · 0.1.0-draft · [기존 대조](s08-block.md) · [고정 입력](../tests/fixtures/css/c08/block-flow.html)

Chrome 154의 고정값과 [Android와 iOS에서 저장한 값](../spec/internal/evidence/s08-block-2026-12-28/README.md)이 다른 일곱 곳에 브라우저의 표준 글꼴 설정이 영향을 주는지 확인한다. [SC-CSS-001](../spec/0009-conformance-scenarios.md)의 엄격 판정과 C08의 진단은 유지한다. 모바일 코드가 기기 설정을 따르는지는 초기값 생성 경로를 따로 추적한다.

- macOS의 Chrome 159 임시 프로필에서 320×240 CSS px, DPR 1과 2, 문서 언어 en, 로케일 en-US, UTC와 기존 미디어 설정을 고정한다. 원문과 기준 파일 해시를 검사한다. 매번 새로 탐색하고 기본 상태에서 시작한다.
- [진단 입력](../tools/css-reference/s08/font-cases.json) 순서대로 일반 serif 글꼴만 바꾼 경우, standard 글꼴을 바꾼 경우, 다른 standard 글꼴로 다시 바꾼 경우를 구별한다. 실제로 설정이 반영됐는지 보려고 서로 다른 글꼴을 쓴다. 마지막에 새 프로필로 초기 상태를 확인한다. 첫 시도에서 Chrome이 한 세션의 두 번째 Page.setFontFamilies를 거부했다. 따라서 각 조건마다 임시 프로필을 새로 연다. 두 standard 조건에서 serif 설정은 직전 조건과 동일하게 유지한다.
- 기본 상태와 serif만 바꾼 상태에서는 계산값 45개와 직사각형 36개가 고정값과 같아야 한다. standard를 바꾼 경우 root, group, first, second, hidden, hidden-child, last의 font-family만 설정한 값이어야 한다. hero와 hero-child에는 기존 선언과 상속이 유지돼야 한다. 저장한 두 모바일 기록의 차이 목록과 노드·속성을 대조한다. 양쪽 모두 화면의 글리프와 기기별 한글 대체 글꼴 선택은 판단할 수 없다.
- 글꼴 변경 누락과 상속 오류, 잘못된 순서와 입력, 배율 혼동, 원문이나 좌표·색·환경 차이, 초기화 실패를 거부한다. 새 결과로 고정 기준을 갱신하지 않는다.
