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

- 일반 블록 경로의 기준 상자는 가로 쓰기의 block이며 부모도 block이어야 한다. 조회 축의 내용 길이가 자손 배치 전에 결정되어야 한다. 내용 길이는 0~1,000,000 CSS px이며 내부에서 1/60 CSS px 단위로 표현한다.
- 이미지, 아래 Flex·Grid 범위 밖의 재배분, 가로세로비나 위치 제약이 있는 자동 높이와 불확실한 비율 기준은 거부한다. 문서의 스타일 계산 오류로 보고하며 이전 프레임의 크기를 대입하지 않는다. display가 none인 하위 트리에서는 기준 크기를 등록하지 않는다.
- 복합 레이아웃의 내재 크기·마진 상쇄, 스크롤바 폭, 글꼴·반올림 경계의 모든 비교 및 다른 쓰기 방향은 후속 범위다. 공개 CSS 적합성 전체와 실기기 결과는 미확정이다.

## 여백과 크기 제약

2026-12-29 · 0.1.0-draft · [계획](../../plan/c21-content-box.md) · [배율별 기록](evidence/c21-content-box-2026-12-29/README.md) · [예제](../../packages/cli/scripts/dom/containerbox.css)

```css
.card { display: block; container: card / size; width: 240px; height: 160px; }
.panel {
  display: block;
  container: panel / size;
  box-sizing: border-box;
  margin: 0 5%;
  padding: 5%;
  border: 8px solid;
  min-width: 160px;
  max-width: 75%;
  height: 80%;
}
@container panel (width >= 140px) { .title { width: 100cqw; } }
```

- card의 바로 아래에 panel을 두면 최대 너비 180px을 적용하고 양쪽 테두리 16px과 안쪽 여백 24px을 빼서 내용 너비 140px을 얻는다. 이때 title의 조건이 일치한다. card가 200px로 줄면 최대 150px보다 최소 160px이 우선한다. 내용 너비는 124px이 되고 해당 규칙은 적용되지 않는다.
- content-box는 내용에, border-box는 테두리 바깥 크기에 최대와 최소를 차례로 적용한다. 빼고 남은 길이가 음수면 0으로 한다. 표시하지 않는 테두리와 기기 픽셀로 조정된 테두리는 레이아웃에 넘기는 너비를 쓴다.
- 비율 계산과 일반 블록의 자동 너비는 바로 위 블록의 해당 축 길이가 확정되었을 때 쓴다. 가로 마진과 네 변의 패딩은 부모 내용 너비, 높이의 비율은 부모 내용 높이를 기준으로 삼는다. 자동 너비는 static 또는 relative이고 가로세로비가 없는 경우에 부모 내용 너비에서 양쪽 마진과 테두리, 패딩을 제외한다. 이때 auto 마진은 0이다.
- 절대 위치와 고정 위치에서 부모의 내용 크기를 비율 기준으로 쓰지 않는다. 길이를 직접 지정한 경우에도 border-box의 비율 패딩처럼 필요한 기준이 없으면 오류로 돌려준다. 조상을 건너뛰어 다른 상자의 너비를 대입하지 않는다.

## 일반 블록을 거친 계산

2026-12-29 · 0.1.0-draft · [계획](../../plan/c21-block-ancestors.md) · [입력](../../packages/cli/scripts/dom/containerflow.css) · [세 플랫폼 실행](evidence/c21-block-ancestors-2026-12-29/README.md)

- 일반 문서의 루트는 초기 포함 블록의 크기를 뷰포트에서 얻는다. 분리된 조각은 바깥 크기가 없으므로 비율 기준을 임의로 채우지 않는다. 각 블록의 [계산](../../crates/spinon-style/src/stylo_dom/cascade/incremental/compute.rs)에서 너비와 높이를 독립적으로 판단하고 직접 자식에게 내용 크기를 넘긴다. 해당 블록이 일반 블록이 아니거나 크기의 근거가 없을 때는 그 축의 기준을 비운다.
- 부모가 container-type을 지정하지 않아도 비율의 기준이 될 수 있다. 예를 들어 너비 272px인 상자 안에 가로 마진과 패딩이 각각 8px인 자동 너비의 블록을 넣으면 내용 너비가 240px이다. 그 안의 기준 상자에 너비 80%를 지정하면 192px이다. border-box에 5% 패딩과 8px 테두리를 쓰면 100cqw는 자손에서 152px이다.
- 조건이나 상대 단위가 참조할 수 있는 크기는 별도로 등록한다. 일반 블록은 어느 축도 등록하지 않는다. inline-size는 자식의 비율 높이를 계산할 수 있어도 세로 기준으로 등록하지 않는다. size는 두 축이 모두 확정되어야 한다. 자식을 배치해야 정해지는 높이는 아직 반영하지 않는다. Flex와 Grid 항목은 아래의 별도 측정 경로를 사용한다.

## 크기 격리와 자동 높이

2026-12-29 · 0.1.0-draft · [계획](../../plan/c21-size-contained-height.md) · [세 플랫폼 비교](evidence/c21-size-contained-height-2026-12-29/README.md) · [예제](../../packages/cli/scripts/dom/containerauto.css)

- 일반 블록에서 container-type이 size이고 height가 auto일 때 정적·상대 위치와 가로세로비가 없는 경우를 다룬다. 최소 높이와 실제 테두리 상자는 유지하되 자식의 내용으로 높이가 늘어나지 않도록 [레이아웃 입력](../../crates/spinon-style-to-layout/src/projection/style_values.rs)에서만 빈 내용에 해당하는 상한을 준다. 위아래 마진이 자식과 합쳐지지 않는다. 자식 상자는 계속 배치되고 넘칠 수 있다.
- [Chrome 기준](evidence/c21-size-contained-height-2026-12-29/vite/chrome.json)에 맞춰 자동 높이의 세로 조건과 cqh·cqb는 0을 조회한다. 최소 높이가 있어도 자식의 비율 높이 기준은 비어 있다. 예를 들어 min-height가 80px, 테두리와 패딩이 각각 8px인 border-box는 실제 높이가 80px이고 자식의 50cqh는 0px이다. 높이를 명시적으로 0px로 바꾸면 같은 최소 높이의 적용 뒤 48px을 기준으로 하므로 50cqh는 24px이다.
- 일반 블록이나 inline-size의 자동 높이는 계속 자식의 영향을 받는다. 값이 없는 비율 기준, 절대·고정 위치나 가로세로비가 관여하는 size의 자동 높이는 오류다.

## 가로 Flex 항목

2026-12-29 · 0.1.0-draft · [계획](../../plan/c21-flex-containers.md) · [세 플랫폼 비교](evidence/c21-flex-containers-2026-12-29/README.md) · [입력](../../packages/cli/scripts/dom/containerflex.css)

일반 문서 앱에서 가로 쓰기 Flex의 row와 row-reverse가 배분한 일반 블록 항목을 기준으로 삼는다. 위치는 static 또는 relative이고 가로세로비는 없어야 한다. inline-size는 가로, size는 두 축을 제공한다. size 항목의 자동 높이는 지원하지 않는다. 배치를 수행하지 않는 단독 스타일 계산과 제한 프로필의 허용 범위는 넓히지 않는다.

- [스타일](../../crates/spinon-style/src/stylo_dom/containers.rs)은 첫 배치 전에는 크기를 미정으로 등록한다. 측정하기 전의 상자에 너비 0 조건을 적용하지 않는다. 배치 뒤 실제 너비가 0이면 해당 조건이 일치할 수 있다. 자식의 넓은 내용이 항목의 자동 최소 너비에 반영되지 않는다. 너비와 flex-basis가 함께 auto면 가로 기준 길이에서 내용의 기여분은 0이다.
- [측정](../../crates/spinon-runtime/src/session/ua_cascade/calculation/flex_containers.rs)은 같은 문서의 배치에서 항목의 테두리 상자와 사용한 패딩 및 테두리를 읽어 CSS 픽셀로 내용 크기를 구한다. 항목이 있는 장면에서 이전 문서의 일부 스타일을 가져오지 않는다. 각 시도의 계산 시간·요소 수와 배치 투영 시간을 더한다. 중간 결과는 제출하지 않는다.
- 각 항목의 기준과 실제 배치가 일치할 때까지 같은 입력으로 계산한다. 8번째에도 다르거나 필요한 배치가 없으면 unresolved_flex_container 오류로 끝낸다. 계산 도중 미지원 스타일이 활성화되면 해당 오류도 유지한다. 이미지, 고정 길이 밖의 자동 배치 Grid와 복합 내재 크기, 모든 반올림 경계 및 실기기 성능은 후속 범위다.

## 세로 Flex 항목

2026-12-29 · 0.1.0-draft · [계획](../../plan/c21-column-containers.md) · [입력](../../packages/cli/scripts/dom/containercolumn.css) · [Chrome과 문서 앱의 비교](evidence/c21-column-containers-2026-12-29/README.md)

일반 문서의 가로 쓰기에서 flex-direction이 column 또는 column-reverse인 컨테이너의 일반 블록 항목을 다룬다. 가로 배분과 같은 위치·가로세로비 제한과 8회 계산 상한을 적용한다.

- `container-type: size`는 배분한 뒤의 내용 너비와 높이를 자손의 조건과 상대 단위에 제공한다. 주축의 높이가 auto여도 실제 배치로 확정된 높이를 쓴다. 첫 배분 전의 미정 상태와 측정한 0px을 구분한다.
- 자식이 항목의 자동 최소 높이를 키우지 않는다. 높이와 flex-basis가 모두 auto일 때 자식의 내용 기여분을 0으로 둔다. 명시한 최소 높이와 기준 길이를 유지한다.
- `container-type: inline-size`는 너비만 조회할 수 있다. 주축의 내용 기여분을 유지하므로 자동 높이는 자손의 크기에 따라 달라질 수 있다.
- 높이가 256px이고 간격이 8px인 단일 열에서 첫 형제가 40px, 다음 항목이 남은 높이를 채우면 두 번째 항목의 테두리 상자는 208px이다. 위아래 패딩과 테두리의 합이 32px이면 100cqh는 176px이다. 첫 형제가 80px로 커지면 136px로 줄어든다. 열 순서를 뒤집으면 위치가 바뀐다.
- 여러 열에 걸친 줄바꿈, 자동 주축에 순환하는 비율, 고정 길이 밖의 자동 배치 Grid, 복합 내재 크기와 실기기 성능은 검증 범위 밖이다.

## 고정 트랙의 Grid 항목

[명시적 Grid 비교](evidence/c21-grid-containers-2026-12-29/README.md)에서는 가로 쓰기 일반 문서에서 display가 grid인 부모의 직접 자식인 블록을 다룬다. 부모가 제공하는 두 축의 트랙은 모두 고정 길이여야 한다. 명시한 선으로 놓을 때 시작 선은 끝 선보다 앞에 있어야 한다. 여러 트랙을 차지하면 그 사이의 간격도 배치에 포함한다.

- size는 두 축, inline-size는 가로축에 배치된 실제 내용 길이를 제공한다. 트랙이나 항목의 너비가 바뀌면 그 결과에서 테두리와 패딩을 제외하고 조건과 상대 단위를 다시 계산한다. 처음 측정하기 전에는 0px 조건을 적용하지 않는다.
- 자동 크기인 격리 축에서 기본 늘이기가 적용되면 해당 영역을 채운다. 자동 여백이나 부모·자신의 정렬로 늘어나지 않으면 자손의 기여분을 0으로 두고 테두리와 패딩을 보존한다. 명시한 크기를 유지한다.
- Flex와 같은 8회 상한을 적용한다. 확정할 수 없으면 unresolved_grid_container 오류를 보고한다. 비율·가변·내재 트랙과 배치 없는 단독 계산은 지원하지 않는다. 실기기 성능은 미검증이다.

### 한쪽 선과 상대 범위

0.1.0-draft · [사전 기준](../../plan/c21-grid-lines.md) · [Chrome과 문서 앱 비교](evidence/c21-grid-lines-2026-12-29/README.md)

- 각 축에서 양수는 처음, 음수는 끝에서 선을 센다. 끝의 기준은 grid-template-areas가 늘린 칸도 포함한다. 최종 영역은 길이가 고정된 트랙 안에 있어야 한다.
- 한쪽 선이 정해지면 반대쪽의 생략 또는 auto는 한 칸, 숫자 span은 지정한 수만큼 차지한다. `grid-column: 2`와 `grid-column: span 1 / 3`은 같은 칸을 선택한다. 여러 트랙에 걸치면 그 사이의 간격도 포함한다.
- 이 검사는 크기 조건을 계산할 수 있는지 판정한다. 실제 배치는 원래 지정한 선으로 계산한다. 같은 선·역순·이름을 요구하면 기준 상자 오류로 처리한다. 위치가 정해지지 않았거나 범위 밖인 경우에는 아래의 고정 길이 암시 트랙 규칙을 적용한다.

### 정수 횟수로 반복한 고정 길이

0.1.0-draft · [판정 기준](../../plan/c21-grid-repeat.md) · [직접 나열한 트랙과의 비교](evidence/c21-grid-repeat-2026-12-29/README.md)

- 반복 안의 칸이 모두 고정 길이고 횟수가 양의 정수인 repeat는 실제 칸 수로 선을 센다. `40px repeat(2, 108px)`는 `40px 108px 108px`처럼 네 개의 선이 있다. 반대쪽 끝 또는 span을 기준으로 정한 위치도 같은 규칙을 따른다.
- 반복 길이와 횟수의 곱, 목록 전체의 합을 검사한다. 크기 조건에서는 전개된 목록을 별도로 만들지 않는다. 기존 계산값 경로와 축당 10,000칸의 상한을 공유한다. auto-fit, auto-fill, 비율이나 내재 길이를 포함한 목록은 이 기준에 사용할 수 없다.

### 고정 길이의 암시 트랙

0.1.0-draft · [판정 기준](../../plan/c21-grid-auto-tracks.md) · [자동 배치와 지정한 영역](evidence/c21-grid-auto-tracks-2026-12-29/README.md)

- 명시한 트랙이 모두 고정 길이일 때, 해당 축에 grid-auto-rows 또는 grid-auto-columns로 추가할 칸까지 모두 고정 길이면 자동 배치도 허용한다. 명시한 트랙이 없는 축도 포함한다. 이때 어느 칸에 놓이는지는 배치 엔진이 정한다. 조건과 상대 단위는 배치한 결과에서 계산한다.
- 예를 들어 `grid-auto-flow: column; grid-auto-columns: 40px 224px; grid-auto-rows: 208px`에서 첫 칸을 다른 항목이 사용하면 다음 항목은 두 번째 열에 놓인다. 간격이 8px일 때 왼쪽 좌표는 부모 기준 48px이다. 앞쪽에 생기는 암시 열은 지정한 목록의 끝에서부터 사용한다.
- 두 끝 모두 auto, 한쪽에 숫자 span만 지정한 경우, 명시한 선을 벗어난 앞뒤의 칸을 확인한다. 두 끝 모두 span, 역순, 같은 선, 이름은 계속 거부한다. 칸 수와 계산 반복의 기존 한도를 유지한다. 양쪽 선으로 위치가 정해져 명시된 고정 트랙에만 놓이는 항목은 암시 트랙 크기가 달라도 기존대로 계산한다.
