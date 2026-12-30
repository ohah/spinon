# 0117 · 개발 노드의 소스 연결

**계약 버전** `0.1.0-draft` · X19·X13 · 첫 공식 지원 버전 미정

[사용법](../api/cli.md#문서-트리-조회) · [MCP](../api/mcp.md) · [관찰과 비교](evidence/x19-source-2026-12-28/README.md)

- 개발용 React 문서 앱의 [기존 노드](0113-document-inspect.md)에 선택적으로 location을 붙인다. file은 프로젝트 기준 상대 경로, line과 column은 JSX 시작 태그의 < 또는 createElement 호출의 시작을 기준으로 1부터 센 행과 UTF-16 열이다. 같은 태그를 반복 생성하면 여러 노드가 같은 위치를 가질 수 있다.
- [소스 변환](../../packages/cli/src/source-locations.mjs)은 앱 프로젝트의 js·ts·jsx·tsx 확장자와 지원하는 9개 기본 태그를 대상으로 한다. 파일 이름에는 문자, 결합 부호, 숫자, 공백, 점, 밑줄, 하이픈과 경로 구분자 /를 허용한다. 240자를 넘는 경로, 프로젝트 밖과 node_modules는 제외한다. 셸의 main, 텍스트, 미지원 경로에는 location이 없다.
- [JS·TS 호출 예제](evidence/x19-calls-2026-12-28/README.md)처럼 react에서 가져온 기본 또는 네임스페이스 객체의 .createElement와 직접 가져온 createElement의 별칭을 지원한다. 첫 인자는 기본 태그의 문자열 리터럴이어야 한다. 속성은 생략하거나 null 또는 계산 키·스프레드·예약 속성 없는 객체 리터럴만 받는다. 동적 변경, 다른 모듈 경유, 이름이 가려진 호출에는 연결을 보장하지 않는다. 사용자 컴포넌트 호출은 표시하지 않는다.
- [번들러의 공통 검사](../../packages/cli/src/boundary.mjs)가 원본 태그를 찾고 magic-string으로 data-spinon-source에 숫자를 삽입한다. 생성한 소스맵은 Vite와 [Rspack](../../packages/cli/src/rspack-source.cjs)의 다음 변환에 전달한다. 같은 파일·태그·행·열에서는 처리기만 수정해도 표식이 유지된다. 일반 build·analyze와 그래프 빌드는 표식을 생성하지 않는다.
- [모바일](../../crates/spinon-ffi/src/runtime_gpu/ffi/inspect.rs)과 [웹](../../packages/cli/src/web-tree.mjs)은 태그에 붙은 1 이상 2의 48제곱 미만의 정수만 노드 배열 여섯 번째 값으로 보낸다. [수신기](../../packages/cli/src/tree.mjs)가 형식을 검사한다. [세션](../../packages/cli/src/session.mjs)은 빌드가 바뀔 때 표를 바꾸고 같은 태그에 해당하는 위치만 붙인다. 표식 자체나 앱에서 보낸 파일 경로를 반환하지 않는다. 빌드 실패로 이전 화면을 유지하면 그 화면의 표도 유지한다.
- 표식은 디버깅 단서다. 앱이 속성을 조작하면 잘못 연결될 수 있다. 예약 속성을 직접 지정하거나 속성 선택자로 참조하지 않는다. 모바일에서는 태그마다 추가 속성의 커밋 비용이 있으며 기존 문서 커밋과 [트리 한도](0113-document-inspect.md)가 적용된다. 편집기 실행, 전체 CSS 규칙 추적과 임의 소스 파일 읽기는 제공하지 않는다.

## 화면 선택

[선택 비교](evidence/x19-pick-2026-12-28/README.md) · [CLI](../api/cli.md#문서-트리-조회) · [MCP](../api/mcp.md)

- 개발 문서 앱을 dev --pick으로 시작하면 일반 탭으로 대상을 선택한다. inspect tree의 selected는 최근에 선택한 요소 번호이며 inspect selected는 같은 요소 하나를 돌려준다. 선택 전, 선택 없는 보고나 빌드 교체 이후, 일반 모드에서는 STALE이다. 같은 요소를 다시 골라도 수신한 보고마다 revision이 증가한다. 빠르게 연속해서 누르면 마지막 보고만 남을 수 있다.
- [모바일 진입점](../../crates/spinon-ffi/src/runtime_gpu/ffi/inspect.rs) spinon_runtime_gpu_host_inspect_at(host,x,y)는 inspect와 같은 수명·호출 조건에서 유효한 직전 장면을 조회한다. 물리 좌표를 [탭과 같은 방식](../../crates/spinon-ffi/src/runtime_gpu/presentation.rs)으로 변환해 hit_test_element를 사용한다. 장면을 소비하거나 클릭을 보내지 않는다. [개발 앱](../../packages/cli/native/app.h)의 선택 보고에 있는 frame은 보고 번호이고 submitUs는 기존 제출 시간이다. 새 draw는 선택을 지운다.
- [웹](../../packages/cli/src/web-tree.mjs)은 앱 영역의 기본 포인터에서 손을 뗄 때 elementFromPoint로 선택하고 기본 클릭과 포커스를 차단한다. 같은 관찰 중에는 해당 요소가 트리에 남아 있는 동안 선택을 유지한다. 재관찰 시 초기화한다. 키보드·보조 기술·별도 이벤트 처리기나 앱의 자체 타이머까지 멈추는 동작은 보장하지 않는다.
- 전송하는 배열의 마지막에 선택한 요소 번호 하나를 추가할 수 있다. 모바일의 대상이 없으면 0이다. 좌표는 보내지 않는다. 수신기는 목록 안의 요소만 허용하고 세션은 선택 모드에서만 해당 번호를 공개한다. 원격으로 선택을 실행하는 명령은 제공하지 않는다.

## 스타일과 상자

[CSS 교체 비교](evidence/x19-box-2026-12-28/README.md) · [모바일 계산값](../../crates/spinon-ffi/src/runtime_gpu/ffi/inspect/style.rs) · [웹](../../packages/cli/src/web-tree.mjs) · [공통 검사](../../packages/cli/src/tree.mjs)

- inspect tree, node, selected와 대응하는 MCP 응답에서 요소별 computed와 boxModel을 확인할 수 있다. 텍스트 노드는 제외한다. 추가 정보는 기존 노드 배열의 일곱 번째에 담는다. 이때 여섯 번째 값은 원본 위치 표식이 없으면 null이다. 상세 정보로 65,536바이트 한도를 넘길 때는 [키워드와 굵기](0113-document-inspect.md#키워드와-글꼴-굵기)를 먼저 생략한다. 모바일 대기열과 컨트롤까지 생략하고도 한도를 넘으면 기본 트리만 보낸다. 모바일에서는 바깥 봉투용 80바이트를 미리 남긴다.
- computed는 fontSize(CSS px), color(0~1 sRGB RGBA), display, boxSizing, position, opacity, visibility, overflowX, overflowY, zIndex, pointerEvents를 담는다. 각 엔진이 수집한 범위에 따라 null일 수 있다. 모바일에서는 실제로 계산한 키워드·숫자만 옮긴다. 웹에서는 CSSOM의 rgb와 rgba를 읽으며 다른 색 표기는 null이다. 색은 최종 합성 결과와 다를 수 있다.
- boxModel의 borderSize와 contentSize는 [너비, 높이], margin·border·padding은 [위, 오른쪽, 아래, 왼쪽]이다. 모두 변환 전 CSS 픽셀이다. contentSize는 테두리 상자에서 테두리와 안쪽 여백을 빼고 각 축을 0 이상으로 제한한다. 스크롤바·여백 상쇄·인라인 줄 조각의 실제 잉크 영역은 나타내지 않는다. 배치 상자나 사방 값을 얻지 못하면 boxModel은 null이다.
- [개발용 배치 결과](../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout.rs)는 cli-document-inspect를 켰을 때만 Taffy 사용값을 보존한다. [캐시](../../crates/spinon-runtime/src/session/ua_cascade/calculation.rs)는 같은 배치의 값을 공유한다. 렌더 키의 스크롤 외 입력과 확정된 스타일·배치 키가 해당 장면과 일치해야 한다. 스크롤로 바뀌는 화면상의 bounds에는 기존 단위가 유지된다.

## 선택한 요소의 CSS 선언

[우선순위 대조](evidence/x19-rules-2026-12-28/README.md) · [개발 서버](../../packages/cli/src/css-rules.mjs) · [Stylo 규칙 연결](../../crates/spinon-style/src/stylo_dom/cascade/incremental/inspect.rs)

- dev --pick에서 선택한 요소의 declarations에는 App.css의 속성 이름(property), 선언 시작 위치(file, line, column), important와 status가 있다. 일치하는 규칙에서 우선한 선언은 winner, 우선순위에서 밀린 선언은 overridden, 선택자가 맞지 않은 선언은 unmatched다. overridden의 reason은 중요도(importance), 명시도(specificity), 작성 순서(order) 중 승자와 처음 갈리는 기준이다. 최종 계산값을 확인한 속성에 한해 그 속성의 다른 후보도 보여 준다.
- 개발용 모바일 스타일 계산에서 Stylo 규칙 트리가 참조한 작성자 선언 블록을 해당 시트의 순서에 연결한다. 웹에서는 한 장의 활성 시트에서 Element.matches로 대조한다. 선택한 요소와 조상 중 인라인 스타일이 없는 요소에 한해 상세 배열의 열세 번째에 규칙 수와 일치 비트 집합을 보낼 수 있다. 첫 규칙은 최하위 비트에 해당한다. 비트 집합·선택자·지정값·클래스 문자열은 조회 응답에 담지 않는다.
- 개발 서버가 PostCSS 8.5.35로 읽는 범위는 빌드 시점 App.css의 UTF-16 65,536단위 이내, 미디어 조건 안을 포함한 스타일 규칙 32개 이내, 조사 속성 선언 128개 이내다. [복합 선택자 검사](evidence/x19-complex-2026-12-28/README.md)부터 태그·전체·클래스·ID를 조합하고 자손, 자식, 인접 형제, 일반 형제 결합자를 쓸 수 있다. 최상위 쉼표 목록은 명시도가 같은 항목만 다룬다. 이스케이프, 스타일 규칙 안의 중첩, 지원하지 않는 at-rule, all, 애니메이션과 전환이 있으면 생략한다. 앱이 CSSOM을 직접 바꾸거나 표식을 조작한 경우는 다루지 않는다.
- color는 6자리 16진수, font-size는 음수가 아닌 px, opacity는 0~1의 십진수, display·box-sizing·position·pointer-events는 허용한 키워드만 받는다. font 약식이 있으면 font-size를 생략한다. 지원하지 않는 값이나 승자와 실제 계산값의 불일치가 있으면 해당 속성을 생략한다. 작성자 규칙 수가 다르거나 선택이 해제되면 목록을 연결하지 않는다. 전체 상속 경로·사용자 에이전트 규칙·파싱 오류의 추적은 남아 있다.

### 복합 선택자의 명시도

[Selectors 4](https://www.w3.org/TR/selectors-4/#specificity-rules)를 기준으로 ID, 클래스·속성·일반 의사 클래스, 태그의 개수를 차례로 비교한다. :is()와 :not()은 인수 중 최대 명시도를 더한다. :where()와 전체 선택자는 명시도를 더하지 않는다. 일치 여부는 브라우저와 Stylo가 결정한다. 최상위 목록에서는 일치 비트 하나로 어느 항목이 맞았는지 구분할 수 없다. 따라서 명시도가 다른 목록은 설명을 생략한다.

[개발 서버](../../packages/cli/src/css-rules.mjs)는 ASCII 영문 또는 밑줄로 시작하는 제한된 이름과 태그, 속성 존재와 단순 등호 조건, first·last·only와 child 또는 of-type을 결합한 구조 의사 클래스, [순번 조건](#형제의-순번), disabled·enabled·empty·root를 읽는다. 함수형 선택자 중첩은 4단계, 선택자 목록은 4,096문자와 128개 구성 요소까지다. 선택자 안의 주석이나 이스케이프, 다른 연산자, 네임스페이스, :has(), 가상 요소와 지원하지 않는 문법이 있으면 해당 시트에서 선언 설명을 생략한다. 스타일 계산과 화면에는 영향을 주지 않는다.

### 텍스트 상속

[비교 결과](evidence/x19-inherited-2026-12-28/README.md) · [문서 조사](../../crates/spinon-ffi/src/runtime_gpu/ffi/inspect.rs) · [개발 서버](../../packages/cli/src/css-rules.mjs)

선택한 노드의 inherited에는 직접 선언이 없는 color와 font-size의 출처가 들어갈 수 있다. 각 항목은 승자의 file, line, column, property, important와 출처 노드 번호 from, 선택 노드에서 올라간 단계 수 depth를 담는다. 부모는 1이다. 직접 적용된 규칙과 그 우선순위는 기존 declarations에서 읽는다.

같은 제출에서 main·div·span·p·ul·li만 따라가고 가장 가까운 작성자 선언까지만 확인한다. 부모가 지정한 값은 그 위 요소의 중요 선언보다 먼저 확인한다. 출처 선언의 값과 경로에 있는 모든 요소의 계산값을 대조한다. 일치 결과나 중간 계산값 누락, 인라인 스타일, 속성 값 불일치, 링크·입력·버튼 경계에서는 해당 출처를 표시하지 않는다. 상속 근거가 없는 경우 필드를 생략한다. 각 조상의 전체 규칙, 클래스와 텍스트는 내보내지 않는다.

### 화면 조건

[실행 비교](evidence/x19-media-2026-12-28/README.md) · [모바일](../../crates/spinon-style/src/stylo_dom/cascade/incremental/inspect.rs) · [브라우저](../../packages/cli/src/web-tree.mjs)

개발 조사에서 @media 한 그룹에 min-width, max-width, min-height, max-height 중 한 조건을 허용한다. 음수가 아닌 1~6자리 정수 px 값, 깊이 4까지의 중첩과 전체 32개 그룹이 상한이다. 안에 든 스타일 규칙은 작성 순서로 센다. 꺼진 그룹의 선언은 inactive로 구분하며 직접 승자나 상속 출처로 사용하지 않는다. 활성 그룹의 선택자가 맞지 않으면 unmatched다. 이 경우에도 실제 계산값과 우선한 작성자 선언을 확인한 속성만 표시한다.

모바일은 스타일 계산과 같은 Stylo Device와 문서 모드에서 조건을 평가하고 웹은 해당 시트의 CSSMediaRule과 matchMedia를 사용한다. 조건이 있으면 개발 보고의 규칙 정보에 세 번째 숫자로 비활성 비트를 붙인다. 조건이 없으면 기존 두 숫자를 유지한다. 비트 범위·일치 비트와의 겹침·시트 구성과의 모순을 검사한다. 조회 응답은 이 숫자를 포함하지 않는다. 조건식, 브라우저 스타일시트나 미디어 환경을 앱이 직접 조작한 결과는 다루지 않는다.

## 형제의 순번

2026-12-29 · 0.1.0-draft · [검사 계획](../../plan/x13-structural-selectors.md) · [두 번들러와 세 플랫폼](evidence/x13-structural-selectors-2026-12-29/README.md)

```css
p:nth-child(2n) { color: #115588; }
p:nth-last-of-type(-n + 1) { color: #007799; }
```

위에서 둘째 자식인 문단이 마지막 문단이기도 하면 두 규칙의 명시도가 같아 뒤의 선언이 적용된다. 개발 세션의 inspect selected와 MCP inspect_selected는 일치한 선언의 줄·열과 우선순위의 이유를 제공한다. 문서의 실제 선택자 문자열은 전송하지 않는다.

- nth-child와 nth-last-child는 요소 형제의 순번을, nth-of-type과 nth-last-of-type은 같은 종류의 순번을 앞 또는 뒤에서 센다. first-of-type, last-of-type, only-of-type도 지원한다. 텍스트는 형제 수에 포함하지 않는다. 스타일시트의 일치는 웹 브라우저와 모바일의 Stylo가 판정한다.
- 설명을 만들 때는 ASCII 대소문자를 구분하지 않는다. 홀짝, 정수, An+B의 계수와 상수는 부호를 제외하고 각각 6자리까지 읽는다. 클래스 하나의 명시도를 더한다. where 안에서는 0이며 is 또는 not에서는 가장 높은 인수를 쓴다.
- [조건에 맞는 형제](../0008-css-compatibility.md#조건에-맞는-형제의-순번)의 순번에서는 nth-child와 nth-last-child에 한해 of 뒤의 목록 중 가장 큰 명시도를 한 번 더한다. 예를 들어 div:nth-child(2 of .pick, #absent)는 ID 1개, 의사 클래스 1개, 태그 1개다. 설명기는 of의 앞뒤에 공백이 있고 기존 선택자 깊이·토큰 한도 안에 있을 때 처리한다.
- 공백으로 숫자와 n을 분리한 식, 소수, 생략한 항이 있는 불완전한 식, 빈 목록과 nth-of-type이나 nth-last-of-type에 붙인 of는 설명에서 제외한다. 지원하지 않는 식이 있으면 시트의 선언 설명 전체를 생략한다. [DOM 검색](0140-selectors.md)의 문법과는 구분한다.
