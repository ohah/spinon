# 0157 · 상자 크기로 조건과 길이 계산

2026-12-29 · `0.1.0-draft` · C21·C06.6b 일부 · [계획](../../plan/c21-container-size.md) · [실행 결과](evidence/c21-size-2026-12-29/README.md)

[일반 HTML 문서](0081-c04-12-root-html-default-runtime.md)의 모바일 스타일 계산과 CLI 문서 앱에 적용한다. 웹은 브라우저 CSS를 사용한다.

```css
.board { display: block; container: board / size; width: 240px; height: 160px; padding: 8px; }
.panel { display: block; container-type: inline-size; width: 50cqw; }
.panel > .label { width: 50cqi; height: 20cqb; }
@container board (width >= 240px) { .label { background-color: #913b72; } }
```

board 안의 panel은 너비 120px이다. 그 안의 label은 panel에서 가로 기준 120px을, board에서 세로 기준 160px을 받아 60×32px이 된다. board의 padding은 내용 크기에서 제외한다. 위 이름을 지정한 조건은 240px을 포함한다.

## 대상을 찾는 순서

- container-name과 container-type 또는 container 축약형으로 기준 상자를 지정한다. 기본값 normal은 크기를 제공하지 않는다. inline-size는 가로 쓰기의 너비, size는 두 축을 제공한다.
- 크기 조건은 대상 자신을 제외한 조상 중 이름과 필요한 축이 일치하는 가장 가까운 상자를 찾는다. 해당 상자가 없으면 그 조건 아래의 규칙을 적용하지 않는다. 스타일·스크롤 상태 조건은 지원하지 않는다.
- cqw와 cqi는 가로, cqh와 cqb는 세로 기준의 1%다. cqmin과 cqmax는 각 축에서 찾은 두 기준 중 각각 작은 값과 큰 값의 1%다. 해당 축을 제공하는 조상이 없을 때는 작은 뷰포트의 같은 축을 사용한다. [일반 선언과 변수·수식](../../packages/cli/scripts/dom/containers.css)에 같은 규칙을 쓴다.

## 계산 시점과 실패

[기준 크기](../../crates/spinon-style/src/stylo_dom/containers.rs)는 조상 스타일을 계산한 직후, 자손의 조건과 길이를 계산하기 전에 등록한다. 같은 계산에서 만든 기준만 노출한다. 정상 종료와 오류 반환 시 등록한 크기와 계산 스타일 참조를 제거한다. [Stylo 0.22.0](../../vendor/stylo/PATCHES.md)은 이 문서의 파싱과 스타일 계산 중에만 해당 문법을 활성화한다. 제한 프로필의 컨테이너 단위 차단은 유지한다.

- 기준 상자는 가로 쓰기의 일반 block이며 부모도 block이어야 한다. content-box 기준이고 조회 축의 길이가 자손 배치 전에 결정되어야 한다. 조회 축의 min은 auto, max는 none으로 한정한다. 축 길이는 0~1,000,000 CSS px이며 내부에서 1/60 CSS px 단위로 표현한다.
- 기준이 될 상자의 조회 축에 남은 비율·auto, 최소·최대 제약, border-box, 이미지, Flex·Grid의 재배분을 받는 경우는 거부한다. 문서의 스타일 계산 오류로 보고하며 이전 프레임의 크기를 대입하지 않는다. display가 none인 하위 트리에서는 기준 크기를 등록하지 않는다.
- 유동적인 너비, 복합 레이아웃의 내재 크기·마진 상쇄, 스크롤바 폭, 글꼴·반올림 경계의 모든 비교 및 다른 쓰기 방향은 후속 범위다. 공개 CSS 적합성 전체와 실기기 결과는 미확정이다.
