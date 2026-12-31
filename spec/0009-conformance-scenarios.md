# 0009 · 적합성 시나리오 카탈로그

**상태:** 제안 · **명세 버전:** `0.1.0-draft` · **시나리오 상태:** 입력·화면·실행 환경 등 9개와 DOM·CSSOM 5개 시나리오 · 일부 실패·판정 차단 포함

이 문서는 첫 적합성 작업의 입력·oracle·관찰값·판정 경계를 제안한다. `제안`은 구현·지원·통과를 뜻하지 않는다. 각 시나리오의 실행 결과는 웹·Android·iOS별로 따로 기록하며, 현재 공개 지원 완료 API는 [API 목록](api/index.md)과 같이 0개다.

## 계약 소유와 버전

아래 문서는 모두 `0.1.0-draft` 제안 계약이다. 표는 탐색용 교차표이고 규범 내용을 복제하지 않는다. 계약이 충돌하면 해당 소유 문서를 고친 뒤 이 카탈로그를 갱신한다.

| ID | 버전 | 규범 소유 범위 | 현재 상태 |
|---:|---|---|---|
| [0001](0001-conformance.md) | `0.1.0-draft` | 용어, 지원 상태, 버전, 적합성 판정 | 제안 |
| [0002](0002-ui-tree-events.md) | `0.1.0-draft` | UI 트리 변경, 입력 대상, 이벤트와 revision 경계 | 제안 |
| [0003](0003-web-surface.md) | `0.1.0-draft` | HTML·CSS·JavaScript 작성 표면과 미지원 진단 | 제안 |
| [0004](0004-runtime-build.md) | `0.1.0-draft` | 런타임, 웹·모바일 빌드, 번들·OTA 경계 | 제안 |
| [0005](0005-developer-tools.md) | `0.1.0-draft` | CLI, 리로드·HMR, Inspector, UI 조사, MCP | 제안 |
| [0006](0006-routing.md) | `0.1.0-draft` | 위치, 방문 기록, 링크, 플랫폼 뒤로 가기 | 제안 |
| [0007](0007-dom-compatibility.md) | `0.1.0-draft` | 제한 DOM façade와 웹 DOM 차이 | 제안 |
| [0008](0008-css-compatibility.md) | `0.1.0-draft` | CSS oracle, 범위, 오차, 지원·거부 정책 | 제안 |
| 0009 (이 문서) | `0.1.0-draft` | 시나리오 서식과 시나리오 결과 기록 | 제안 |

앱 작성자가 사용하는 공개 API 계약은 `spec/0001`–`0008`이 소유한다. [내부 명세 인덱스](internal/README.md)의 HostDocument·FFI·렌더 경계는 내부 구현 계약이며 공개 DOM/API 지원 근거가 아니다. 문서 ID는 고정 식별자이고 계약의 출시 버전이 아니다. 사용자 결정 전 숫자 버전은 `0.1.0`으로 유지한다.

## 결과 상태와 판정 규칙

문서 계약의 `제안`, 목표 범위의 `미정`, 실행하지 않은 시나리오 `미실행`, 실행 조건 때문에 결과를 얻지 못한 `차단`, oracle과 다른 결과 `실패`, 판정 기준을 모두 충족한 `통과`, 해당 플랫폼이 목표 대상이 아닌 `해당 없음`을 구분한다. `차단`은 통과도 실패도 아니다.

플랫폼의 `통과`는 지정 버전·빌드·입력·oracle에 대해 필수 관찰값과 negative control을 모두 만족하고 원본 로그·화면·hash가 연결된 경우에만 기록한다. 한 플랫폼의 통과, unit test, Chrome 비교, simulator 실행, GPU submit만으로 다른 플랫폼이나 공개 지원을 추론하지 않는다. `지원` 표기는 [0001](0001-conformance.md#지원-표기)의 정의와 근거를 따라 별도로 판정한다.

각 시나리오 기록에는 다음 항목을 보존한다.

- 고유 ID `SC-`와 시나리오 버전, 소유 명세 ID·버전, 관련 로드맵 ID
- 앱·adapter·bundle·런타임·OS·기기 또는 simulator·viewport·DPR/scale·locale·색상 설정
- 고정 입력, 초기 문서/환경 상태, fixture·oracle의 버전과 SHA-256
- 기대 geometry·paint·event order·접근성 노출·diagnostic·오류와 각 필드의 허용 오차
- positive control·negative control, 취소·stale·재생성 조건과 pass/fail 규칙
- 플랫폼별 결과 상태, 원본 로그·이미지·hash, 실행하지 않은 경계와 차이 해석

## 보관 기록 재검사

2026-12-28 · S08, X16 · `0.1.0-draft`. [계획](../plan/s08-catalog.md) · [검사기 목록](../tools/conformance/catalog.mjs) · [원본 및 실행 결과](internal/evidence/s08-catalog-2026-12-28/README.md)

잠금 파일의 의존성과 근거 폴더가 있는 전체 체크아웃에서 실행한다. 새 기기 입력을 수행하려면 각 시나리오가 가리키는 수집 명령을 사용한다. 다음 명령은 기록을 읽고 기존 비교기를 다시 실행한다. 비교기에 따라 JS를 다시 번들한다.

```sh
bun run test:conformance
bun run test:conformance --strict --json
node --test tools/conformance/check.test.mjs
```

[명령](../tools/conformance/check.mjs)은 카탈로그 ID 순서와 [고정 파일 목록의 해시](../tools/conformance/records.json)를 확인한다. `--json`에서는 stdout의 객체 하나에 버전과 mode, strict, reproduced, conformant, counts, rows를 쓴다. rows의 paths는 원본 폴더다. 재검사 성공 행에는 파일 수 files, 비교기 수 checks와 각 플랫폼의 results, 해당 범위 scope가 들어간다. 플랫폼 결과는 고정한 기록의 명세 판정이다. 새 기기나 다른 버전에 대한 판정으로 사용하지 않는다. 비동기 순서는 [최초 기록](internal/evidence/s08-async-2026-12-28/README.md), [사용자 속성 변경](internal/evidence/u02-async-2026-12-28/README.md), [문단 방향 추가](internal/evidence/u04-async-2026-12-29/README.md), [로컬 안내문 추가](internal/evidence/d01-async-2026-12-29/README.md)의 동작을 각각 재검사하고, [이름 검색 추가 후 실행](internal/evidence/j10-names-async-2026-12-29/README.md)의 저장 자료를 확인한다. [Enter 키 힌트 추가 뒤 실행](internal/evidence/u06-enter-async-2026-12-29/README.md)의 번들은 현재 소스와 다시 대조한다.

| 값 | 판정 범위 |
|---|---|
| pass | 이 입력에서 확인한 범위가 일치한다. |
| fail | 고정 조건에 차이가 있다. |
| partial | 일부 검사만 확인했거나 추가 관찰에서 문제가 있었다. |
| blocked | 미정 계약이 있어 최종 판정이 차단됐다. |
| na | 이 플랫폼에는 해당하지 않는다. |

- 기본 모드는 보관 결과를 재현하면 0이다. 실패 기록을 그대로 재현할 수 있다.
- 자료가 없거나 바뀌었거나 검사기가 실패하면 1이다. 해당 행에는 error가 있고 results는 없다. 나머지 행을 계속 검사하며 counts는 재현한 행만 센다. 전체 conformant는 null이다. 인자나 목록 오류는 시작 전에 거부한다.
- `--strict`는 재현 후 하나라도 fail, partial, blocked이면 2다. na는 제외한다. 현재 [엄격 결과](internal/evidence/x16-number-validity-2027-01-01/strict.json)의 종료 코드는 2다.

## 첫 시나리오 제안

아래 일곱 시나리오는 모두 초안이다. 실행한 입력과 기기 범위는 시나리오별 플랫폼 상태에 적는다. 연결한 기존 브라우저·시뮬레이터 기록은 입력과 oracle의 출처일 뿐 이 통합 시나리오의 통과 근거가 아니다.

### SC-UI-001 · 혼합 자식 순서와 동기 조회

- **계약:** [0002](0002-ui-tree-events.md)와 [0007](0007-dom-compatibility.md), `0.1.0-draft`; 표준 oracle는 [WHATWG DOM](https://dom.spec.whatwg.org/)의 노드 순서·`textContent`다.
- **입력:** 빈 앱 문서에서 `<div id="root">left<span>middle</span>right<em>end</em></div>`와 동등한 노드를 만든다. append 뒤 같은 JS 흐름에서 `childNodes`, `parentNode`, `textContent`를 읽는다.
- **기대:** 자식 종류·순서는 `#text, span, #text, em`이고 text 값은 `leftmiddlerightend`여야 한다. 삽입 직후 부모·형제 조회는 새 revision을 반영한다. self/descendant 삽입 negative control은 트리와 revision을 원자적으로 보존하고 정의된 오류를 낸다.
- **관찰·판정:** Node 종류·순서·관계·문자열·revision·오류 이름과 이전 트리 hash를 기록한다. HTML 파서 없이 DOM 함수로 생성한다. 두 삽입 모두 HierarchyRequestError를 기대한다. Chrome은 MutationObserver로 연결된 문서의 변경 건수를 세고 모바일은 문서와 렌더 트리 번호를 읽는다.
- **플랫폼 상태:** HeadlessChrome 159 통과 · Android 17 ARM64 AVD 통과 · iOS 26.2 Simulator 통과. [고정 입력](../plan/s08-ui.md)과 [빈 문서 및 앱 실행 결과](internal/evidence/s08-ui-2026-12-28/README.md)를 연결한다. 앱의 분리된 트리 검사는 별도의 회귀 검사다. em의 화면 표시, 실기기와 장기 수명은 다루지 않는다.

### SC-CSS-001 · Block layout과 불투명 paint 경계

- **계약:** [0008](0008-css-compatibility.md), `0.1.0-draft`; oracle 입력은 [`C08-block-flow-v1`](https://github.com/ohah/spinon/blob/main/tests/fixtures/css/c08/block-flow.html), [고정 reference](https://github.com/ohah/spinon/blob/main/tests/fixtures/css/references/c08-block-flow-v1.json), Chrome `154.0.8037.98`이다.
- **입력:** viewport `320×240` CSS px, DPR 1과 2. reference에 고정된 root `280px`, 중첩 block, `display:none` subtree와 정적 배경색을 유지한다. HTML·inventory·reference SHA-256은 JSON manifest 값을 사용한다.
- **기대:** computed value는 exact match, 각 node의 `x/y/width/height` 오차는 필드별 최대 `0.5 CSS px`, 평균으로 가리지 않는다. root/hero/hero-child/first/second/last frame은 reference에 고정된 geometry와 일치하고 `hidden` 및 descendant frame은 모두 0이며 scene에서 제외된다. paint positive samples는 고정 fixture의 각 불투명 box 내부 `(10.5,5.5)`, `(10.5,20.5)`, `(10.5,40.5)`, `(10.5,60.5)`, uncovered root `(150.5,60.5)`, `(10.5,75.5)` CSS 좌표를 사용하고, 각각 `rgb(96,165,250)`, `rgb(51,102,255)`, `rgb(225,29,72)`, `rgb(249,115,22)`, `rgb(16,24,39)`, `rgb(34,197,94)`를 기대한다.
- **negative control:** hidden subtree의 red/green background가 frame·scene·sample에 나타나면 실패다. stale layout input, 누락/중복 node, DPR 혼용도 실패다. capture는 compositor/scanout 이전 표면만을 증명한다.
- **플랫폼 상태:** 고정 Chrome 154 기준과 [두 배율의 새 실행](internal/evidence/s08-block-2026-12-28/README.md)을 대조했다. Chrome 159는 일치했다. Android 17 ARM64 AVD와 iOS 26.2 Simulator는 각각 기본 글꼴 7곳의 문자열 불일치로 엄격 비교에 실패했다. [브라우저의 표준 글꼴만 바꾼 경우](internal/evidence/s08-font-default-2026-12-29/README.md)에도 같은 7곳만 달라진다. 세 환경의 배치와 불투명 표본은 [사전 기준](../plan/s08-block.md)에 맞았다. [기존 C08](internal/0046-c08-block-paint.md)의 기본 글꼴 진단과 구별한다. [표준 글꼴을 지정한 별도 실행](internal/evidence/s08-standard-font-2026-12-29/README.md)은 두 배율에서 모두 일치했지만, 미지정과 초기화 뒤에는 같은 차이가 남아 기본 환경의 판정을 유지한다.

### SC-INPUT-001 · 단일 tap과 취소된 pan

[웹 문서 앱의 링크 교체](internal/evidence/x16-link-tap-2026-12-31/README.md)는 버튼·링크·글자를 누르는 동안 링크가 바뀌었을 때 앱 처리기와 주소 이동을 각각 확인한다. 같은 주소의 새 요소와 같은 요소의 새 주소 모두 기본 설정에서는 차단한다. 자손만 교체한 경우와 다음 정상 탭도 대조한다.

[탭 표시 검사](internal/evidence/x16-tap-state-2026-12-30/README.md)는 승인된 터치에서 클릭 시점의 활성 경로와 뒤따르는 레이아웃 복원을 각각 비교한다. 비활성 버튼의 표시와 클릭 차단, 드래그 후 재진입도 확인한다. 실기기에서 표시한 프레임과 모든 취소 경로에 대한 판정은 남아 있다.

[링크와 버튼](internal/evidence/j12-routed-click-2026-12-29/README.md)의 기대 결과는 취소한 링크에서 이동 0회, 정상 링크에서 이동 1회, 즉시 전파를 중단한 링크에서 앱 호출 0회다. JS에서 전달된 취소와 OS가 취소한 접촉은 구분한다.

- **계약:** [0002 이벤트 경계](0002-ui-tree-events.md#이벤트), `0.1.0-draft`; 기준은 고정 Chromium의 이벤트 trace와 각 플랫폼 native recognizer 결과를 분리해 사용한다.
- **입력:** 화면 가운데 한 `button`을 native tap으로 한 번 누른 뒤 놓는다. 별도 fresh session에서 pan threshold를 넘기는 move와 cancel을 넣고, 이어 두 번째 pointer가 활성 gesture 중 들어오는 경우를 실행한다.
- **기대:** accepted tap은 같은 target에서 activation 1회, canceled pan/second-pointer cancel은 click 0회다. 각 event에는 input이 선택한 frame/revision과 target identity가 보존되고 새 문서의 다른 node로 재-targeting하지 않는다.
- **negative control:** handler 제거 후 재호출, duplicate terminal, stale frame target, cancel 뒤 추가 move는 모두 0 activation이어야 한다.
- **웹 문서 앱의 기본 동작** — [터치 대상 비교](../plan/s08-button-taps.md)에서 버튼이 교체되면 그 터치로 새 버튼을 호출하지 않는다. [Chrome 159의 변경 전후](internal/evidence/s08-button-taps-2026-12-29/README.md)에서 React·Vue·Svelte 기본 앱은 교체 중 0회, 같은 자리의 새 버튼을 다시 탭하면 1회다. browser 설정과 과거 자료는 재지정 1회를 그대로 대조한다. [후속 검사](internal/evidence/s08-web-terminal-2026-12-30/README.md)에서 Chrome은 취소 뒤 이동과 종료 및 중복 종료 요청을 거부했다. 별도 시험에서 콜백에 직접 전달한 늦은 클릭과 중복 클릭은 차단했다. 아래의 표시 기록을 추가해도 브라우저가 입력을 선택할 때 내부적으로 사용한 번호와 다른 엔진의 취소 경로는 확인하지 못해 부분 판정이다.
- **플랫폼 상태:** [고정 입력](../plan/s08-touch.md)을 세 플랫폼에서 실행했다. [교체 중 호출](internal/evidence/s08-touch-2026-12-28/README.md)은 Android AVD와 iOS Simulator에서 0회, Chrome 159에서 1회다. 변경 전 기본 웹은 재지정 금지 조건에 실패했다. [웹 터치 보호](api/platform.md#웹-터치-중-버튼-교체)를 설치한 경우에는 [같은 입력에서 0회](internal/evidence/s08-web-touch-2026-12-28/README.md)다. [연속 탭 수정 뒤](internal/evidence/e07-touch-2026-12-29/README.md)와 [Android 연타 보류 변경 뒤](internal/evidence/e07-burst-touch-2026-12-29/README.md)에도 교체와 취소를 대조했다. 한 번 교체한 버튼과 일반 탭의 선택·제출은 아래 실험에서 확인했다. [iOS의 취소와 중복 종료](internal/evidence/s08-ios-cancel-2026-12-29/README.md)는 길게 누르기 인식기의 취소와 메서드의 재호출을 구분해 확인했다. [Android의 취소와 중복 종료](internal/evidence/s08-android-cancel-2026-12-29/README.md)는 실제 표면에 취소가 전달된 뒤 시험용 종료 두 건과 첫 정상 탭의 추가 종료 한 건을 구별했다. [iOS의 보류 입력](internal/evidence/s08-ios-pending-taps-2026-12-31/README.md)은 시험용 중복 종료 세 건을 거절하고 대기하던 탭 세 건을 순서대로 전달했다. 길게 누르기 취소와 스와이프에서는 보류한 탭을 폐기했다. [Android의 왕복 이동](internal/evidence/s08-android-batched-motion-2026-12-31/README.md)은 중간에 한계를 넘은 접촉의 호출을 차단한다. 두 포인터, 취소와 보류 중인 탭을 시험용 표면에서 겹쳐 재현했고 이동 시점의 대기 폐기와 다음 탭의 제출을 확인했다. 각 OS가 직접 묶은 입력과 모든 취소의 프레임 ID, 실기기 검사는 남아 있다. 공개 event 이름·인자·전파·기본 취소·키보드 활성화 순서는 [0002](0002-ui-tree-events.md)의 미정 항목이며, 정하기 전 event-order 판정은 차단된다.

#### 웹 입력과 브라우저 표시

[Chrome에서 입력한 문서 48개](internal/evidence/s08-web-presentation-2026-12-30/README.md)는 입력 전 관찰 번호와 앞서 그린 버튼, 전달된 포인터와 클릭의 실제 대상, 클릭에 따른 카운터 변경을 구분한다. [대조 방법](internal/0144-button-click.md#웹-입력과-표시-기록)에 따라 노드와 프레임을 확인한다. 144건 중 시작 순번과 표시 순번이 달랐던 8건, 입력 처리기에 진입하기 전에 추가 그리기가 있었던 3건을 일치 집계에서 제외한다.

#### 연속 탭의 선택과 표면 제출

[개발 앱 비교](internal/evidence/s08-tap-frames-2026-12-29/README.md)는 두 번들러에서 버튼이 교체되지 않는 경우를 검사한다. 표면을 제출할 때 받은 세대와 프레임 번호, 탭 시작과 전달 때의 컨트롤 순번, 입력을 위해 소비한 장면의 순번과 문서 세대·버전, 렌더 트리 버전과 선택 노드를 대조한다. 같은 장면을 다시 조회해 대상을 정하지 않는다. 첫 제출에는 선택 정보가 없다.

개발용 단일 문서에서 SPINON_CLI_FRAME_PROBE를 1로 지정한 경우에만 수집한다. 선택 모드와 그래프 앱에는 적용하지 않는다. 호스트별 첫 16회 뒤에는 초과 여부만 남긴다. 프레임 목록은 성공한 표면 제출에 한정한다. 재시도 전 대상, 취소된 모든 제스처와 OS의 최종 표시 시각은 별도 증거가 필요하다.

#### 누른 동안 교체된 버튼

[단일 교체](../plan/s08-replaced-frame.md)에서 시작 시점과 전달 직전의 컨트롤 순번이 달라 재검사에 실패하면 기존 프레임 목록 옆에 제출 수와 두 순번을 남긴다. 최대 8회이며 초과는 제출 목록과 같은 표지로 구분한다. 이 경우에는 활성화 호출과 추가 제출이 없어야 한다. 핸들러만 지운 버튼은 실제로 선택되더라도 앱 호출 수가 그대로여야 한다. 프레임을 표시한 장치 시각이나 모든 사유에 대한 거절 통계는 포함하지 않는다.

### SC-ASYNC-001 · handler·commit·microtask·표시 순서

- **계약:** [0002](0002-ui-tree-events.md), [0003](0003-web-surface.md), `0.1.0-draft`; 실행-loop oracle는 고정된 JS engine과 public host contract가 정해진 뒤 선택한다.
- [클릭 연결 뒤 개발 앱](internal/evidence/j12-routed-async-2026-12-29/README.md)은 당시 터치 처리기로 웹 출력을 복원하고 모바일 출력을 다시 빌드한다. [터치 종료 처리 변경 뒤 웹 개발 앱](internal/evidence/s08-terminal-async-2026-12-30/README.md)은 현재 빌드와 비교한다.
- **입력:** 하나의 handler에서 시작 marker, 노드 text 변경 commit, 같은 handler의 즉시 조회, 종료 marker, `queueMicrotask` marker를 기록하고 frame marker를 별도 수집한다.
- **기대:** 동기 commit/조회가 계약으로 채택될 경우 `handler-start → committed-value-read → handler-end → microtask`가 보존되고, GPU/frame 완료는 handler 완료를 동기 차단하지 않는다. 각 trace에는 document/style/environment/frame revision을 함께 저장한다.
- **negative control:** stale snapshot, callback 취소, session close 후 callback, commit 실패는 이전 문서 상태를 보존하며 잘못된 완료·표시 marker를 만들지 않아야 한다.
- **플랫폼 상태:** Chrome 159, Android 17 AVD와 iOS 26.2 Simulator의 [개발 앱 30단계와 별도 V8 검사](internal/evidence/s08-async-2026-12-28/README.md)에서 [제안 순서](../plan/s08-async.md)를 관찰했다. [사용자 데이터 속성 변경 뒤 30단계](internal/evidence/j11-data-async-2026-12-29/README.md)에서도 같은 순서를 확인했다. [키보드 힌트 변경 뒤 30단계](internal/evidence/u06-input-async-2026-12-29/README.md), [이름 검색 추가 뒤 30단계](internal/evidence/j10-names-async-2026-12-29/README.md)와 [Enter 키 힌트 추가 뒤 30단계](internal/evidence/u06-enter-async-2026-12-29/README.md)에서도 순서를 확인했다. rAF와 모바일의 제출 보고를 구별한다. OS 표시 완료 시점과 공개 commit·microtask checkpoint·frame completion 지원 계약이 미정이므로 공식 판정은 차단이다.

### SC-DIAG-001 · 미지원 CSS의 위치와 이유

- **계약:** [0003](0003-web-surface.md)와 [0008](0008-css-compatibility.md), `0.1.0-draft`.
- **입력:** 고정 소스 파일 `unsupported-sticky.css`, 1행 1열의 `position: sticky; top: 0;`을 넣고 해당 profile이 아직 이 값을 지원하지 않는 앱을 빌드한다. 같은 input에는 지원되는 block declaration positive control을 둔다.
- **기대:** sticky 선언을 `static`으로 조용히 대체하지 않고 원본 file·line·column, property/value와 원인을 식별하는 build/development diagnostic을 낸다. 양성 대조는 정상 처리된다.
- **negative control:** 잘못된 selector, 선언 순서 변경, duplicate diagnostic은 위치를 잃거나 성공으로 바뀌면 실패다. baseline fixture hash가 바뀌면 결과는 무효다.
- **플랫폼 상태:** 웹·Android·iOS 대상의 비공개 개발 진단 통과. [사전 기준](../plan/s08-css-diagnostic.md)과 [원본 결과](internal/evidence/s08-css-diagnostic-2026-12-28/README.md)를 연결한다. [check-css](api/cli.md#위치-지정-선언-검사)의 RuntimeBlockPositioningV1에서는 CSS_POSITION_UNSUPPORTED 오류가 발생한다. 브라우저와 RuntimeRootHtmlTextPaintV1에서 같은 선언은 허용한다. 네이티브 앱 실행과 공개 진단 체계는 범위 밖이다.

### SC-LIFE-001 · surface 재생성과 stale frame 차단

- **계약:** [0002](0002-ui-tree-events.md)와 [0004](0004-runtime-build.md), `0.1.0-draft`; [R13 evidence](internal/evidence/r13-platform-gpu-recovery-2026-09-29.md)는 기존 lifecycle 입력 참고다.
- **입력:** `320×240` CSS viewport에 고정 UI tree를 표시한 뒤 Android Activity resize/백그라운드 복귀 또는 iOS scene resize/background 전환으로 surface를 다시 만든다. 이전 generation의 pending frame을 재생성 뒤 제출하려는 negative control을 주입한다.
- **기대:** 새 `SurfaceGeneration`과 현재 viewport로 새 frame을 만들고, 이전 generation frame은 GPU 제출 전에 거부한다. document tree/generation/revision은 화면 재생성만으로 임의 증가·초기화되지 않는다. 복구 실패는 정의된 오류 상태로 관찰 가능해야 한다.
- **관찰:** lifecycle callback trace, document/environment/surface revision, frame ID, admission/rejection, 표면 screenshot/hash를 기록한다. 제출과 OS 표시 완료를 구분한다.
- **플랫폼 상태:** 웹은 네이티브 표면 주입에 해당하지 않는다. Android 17 AVD와 iOS 26.2 Simulator에서 [홈 전환과 재생성](internal/evidence/s08-surface-2026-12-28/README.md)을 두 배율로 실행했다. [이전 장면의 재예약 문제](../plan/s08-surface.md)를 고쳐 이전 표면·크기 변경 전의 프레임과 중복 제출을 거부했다. iOS에서는 검증 앱이 백그라운드 콜백에 맞춰 뷰를 교체했다. [Android 연결 실패](internal/evidence/s11-android-attach-2026-12-31/README.md)에서는 생성 거절과 응답 전 분리 뒤 정상 연결에서만 파일과 권한 결과를 보냈다. [보관 자료 검사](internal/evidence/x16-android-attach-2026-12-31/README.md)에 이 경로를 포함한다. 실기기 확인이 남아 있고 영구 손실 시 오류 정책은 미정이므로 최종 판정은 차단이다.

### SC-A11Y-001 · 접근성 이름과 단일 활성화

[클릭 처리기 변경 후 재검사](internal/evidence/j12-activation-names-2026-12-29/README.md)도 원래 입력과 같은 이름 변화와 호출 횟수를 판정한다.

- **계약:** [0001 최소 적합성](0001-conformance.md#적합성의-최소-단위), [0002 이벤트](0002-ui-tree-events.md), [0003 HTML 표면](0003-web-surface.md), `0.1.0-draft`.
- **입력:** `<button aria-label="Continue">Continue</button>` 한 개를 렌더하고 browser accessibility tree, Android accessibility node, iOS accessibility element를 각각 조사한다. 보조 기술/플랫폼 accessibility action으로 한 번 활성화한다.
- **기대:** 각 target이 role `button`, accessible name `Continue`, 활성 상태를 노출하고 action은 동일 UI node의 handler를 정확히 한 번 활성화한다. 시각 tap과 accessibility action 중복 전달은 없어야 한다.
- **negative control:** hidden/removed button은 접근성 tree와 action 대상에서 사라지고, 빈 accessible name은 대체 값을 임의로 만들지 말고 계약된 진단/계산 규칙을 따른다.
- **플랫폼 상태:** 웹의 접근성 트리와 Tab·Enter, Android 17 ARM64 AVD의 ACTION_CLICK, iOS 26.2 Simulator의 accessibilityActivate에서 [고정 단계](../plan/s08-button-name.md)를 통과했다. [초기 실패와 42단계](internal/evidence/s08-button-name-2026-12-28/README.md)에서 Android 전환 최초 조회의 혼합 상태를 별도로 기록했다. [갱신 순서를 바꾼 뒤의 비교](internal/evidence/s08-android-accessibility-transitions-2026-12-29/README.md)에서 처음 읽은 이름의 불일치가 일반 검사 56단계 중 15건에서 0건으로 줄었다. 수정 전 기록도 함께 검사하되 [Android 고정 입력의 판정](internal/evidence/s08-catalog-transitions-2026-12-29/README.md)은 갱신 순서를 바꾼 뒤의 최초 및 후속 조회, 호출 수와 제거된 버튼 실행 거절에 한정한다. 모든 기기에서의 즉시 일관성이나 화면 읽기 보조 기술의 발화는 미검증이다.

## 미정 계약 등록부

아래 질문은 해결 전까지 지원 표기나 시나리오 통과 판정을 막는다. 결정은 각 소유 명세와 구현/근거 변경에서 해야 한다.

| 질문 | 소유 문서 | 시나리오 영향 | 결정 전 경계 |
|---|---|---|---|
| [HTML 태그와 텍스트 범위](0003-web-surface.md#첫-공식-릴리스의-html-범위) 이외의 첫 릴리스 API·최소 Android/iOS OS·framework/bundler 조합은 무엇인가? | [0001](0001-conformance.md), [0003](0003-web-surface.md), [0004](0004-runtime-build.md) | 전체 platform matrix | 미정 범위를 지원으로 표시하지 않음 |
| public spec/bundle/host API의 첫 지원 버전과 호환성 변경 규칙은 무엇인가? | [0001](0001-conformance.md), [API index](api/README.md) | 모든 SC ID의 지원 version | 내부 `0.1.0`을 공개 지원으로 승격하지 않음 |
| 혼합 text/element child, parser, `textContent`, wrapper identity, 오류·재삽입 의미는 무엇인가? | [0002](0002-ui-tree-events.md), [0007](0007-dom-compatibility.md) | SC-UI-001 | DOM façade 지원 주장을 보류 |
| target frame, event argument/order, propagation, cancellation, keyboard·accessibility activation은 무엇인가? | [0002](0002-ui-tree-events.md) | SC-INPUT-001, SC-A11Y-001 | click 한 건 외의 웹 이벤트 동등성을 주장하지 않음 |
| JS host APIs·microtask checkpoint·취소·예외·frame completion의 정확한 순서는 무엇인가? | [0002](0002-ui-tree-events.md), [0003](0003-web-surface.md), [0004](0004-runtime-build.md) | SC-ASYNC-001 | 제출/커밋/표시 신호를 합치지 않음 |
| CSS computed value·font·color·pixel tolerance와 unsupported diagnostic schema는 무엇인가? | [0003](0003-web-surface.md), [0008](0008-css-compatibility.md) | SC-CSS-001, SC-DIAG-001 | fixture·필드별 허용치만 사용하고 보편적 pixel parity를 주장하지 않음 |
| surface recreation, backgrounding, unhandled loss와 stale frame failure의 사용자 결과는 무엇인가? | [0002](0002-ui-tree-events.md), [0004](0004-runtime-build.md) | SC-LIFE-001 | 개별 GPU smoke를 lifecycle conformance로 확장하지 않음 |
| CLI·HMR·Inspector·MCP 출력/종료 오류와 공개 개발 서비스 범위는 무엇인가? | [0005](0005-developer-tools.md) | 후속 tool 시나리오 | 문서 제안만으로 도구 지원을 표시하지 않음 |
| push/replace/back·루트 종료·딥링크·경로 복원 시점은 무엇인가? | [0006](0006-routing.md) | 후속 routing 시나리오 | OS 뒤로 가기 결과를 추정하지 않음 |
| OS accessibility tree, role/name, focus/action과 화면 크기 설정의 공통 기대값은 무엇인가? | [0001](0001-conformance.md), [0002](0002-ui-tree-events.md), [0003](0003-web-surface.md) | SC-A11Y-001 | accessibility action을 click과 동일시하지 않음 |

이 목록은 현재 확인한 질문을 정리한 것이며 제품 결정 요청이나 승인 기록이 아니다. 미정 질문은 소유 계약에서 결정된 뒤 이 표와 영향을 받는 scenario criteria를 함께 갱신한다.

## SC-HTML-001 · 아홉 요소의 저장과 초기화

2026-12-28 추가. 버전 `0.1.0-draft`. [0002](0002-ui-tree-events.md)·[0003](0003-web-surface.md)·[0004](0004-runtime-build.md)와 X16·R01·S08에 속한다. [사전 판정](../plan/x16-html-flow.md)과 [빌드·입력·원본 근거](internal/evidence/x16-html-2026-12-28/README.md)에 초기 상태와 일치 조건을 고정했다. 웹·Android AVD·iOS Simulator에서 Vite와 Rspack의 지정 입력 흐름을 통과했다. Android에서 버튼으로 노출된 링크는 [후속 검사](internal/evidence/u08-android-link-2026-12-28/README.md)에서 텍스트 범위와 활성화를 별도로 확인했다. 모바일의 [단순 목록과 행](internal/evidence/u08-lists-2026-12-28/README.md)은 Android의 행 정보와 iOS의 그룹·좌표 조회를 대조했다. 최초 일곱 제안의 결과는 각 항목에서 따로 판정한다.

[재현 명령](internal/evidence/x16-html-matrix-2026-12-28/README.md#재현)은 같은 예제로 세 플랫폼의 두 번들러를 모두 실행한다. [요소별 검증 범위](api/html-observations.md)와 함께 각 단계의 화면·트리와 비활성 값, 예제·검사기의 해시를 기록했다.

2026-12-31 · [이미지 원본과 표시 크기](internal/evidence/r01-image-dimensions-2026-12-31/README.md)는 아홉 요소의 기존 입력과 같은 판정 행에 추가한다. [비교 기준](../plan/r01-image-dimensions.md)에 따라 39행에서 원본 픽셀, CSS 내용 상자, 바깥 사각형과 속성 값을 구분한다. 속성 전달 전 Android의 초기화 실패와 크기 조회 구현 전 두 모바일의 실패를 구별한다. 배치·복제·그룹 규칙도 확인한다. [숨긴 이미지와 빈 상자](internal/evidence/r01-image-boxes-2026-12-31/README.md) 12행은 가시성, 원점, 내용 크기와 자연 크기를 구분한다. 입력에 없는 요소별 동작의 지원 판정은 유지한다.

2026-12-31 · [타입과 복제](internal/evidence/r01-element-types-2026-12-31/README.md), [프로퍼티 41개](internal/evidence/r01-html-attributes-2026-12-31/README.md), [주소](internal/evidence/r01-link-address-2026-12-31/README.md), [링크의 관계와 본문](internal/evidence/r01-link-relations-2026-12-31/README.md)의 Chrome 기준과 기기별 실행을 [세션 검사기](../packages/cli/scripts/element-types/verify.mjs)로 대조한다. [비교 계획](../plan/x16-html-sessions.md)에 따라 원본과 입력 해시, 타입과 속성의 복제, 주소 부분과 토큰 순서, 본문 변환, 성공한 실행의 수와 순서, 변경 전후의 검사 집계를 확인한다. 모바일 원본에 남은 값은 세션의 대조 결과다. 저장과 초기화 화면에서 개별 속성 값을 읽은 것으로 해석하지 않는다.

## SC-KEYBOARD-001 · 한 줄 입력의 키보드와 Enter 키

2026-12-29 · `0.1.0-draft` · X16, U06 · [입력 계약](internal/0109-document-controls.md#enter-키-표시) · [재검사 계획](../plan/x16-input-namespace.md) · [결과와 범위](internal/evidence/x16-input-namespace-2026-12-29/README.md)

- [한 줄 입력의 유효성](internal/evidence/c20-validity-2026-12-31/README.md)은 입력과 삭제, 검사 제외와 복구 때 필수 값 누락과 invalid 전파, 형제 스타일을 대조한다.
- [필수 입력과 선택 입력](internal/evidence/c20-required-2026-12-31/README.md)은 입력의 속성, 선택자, 읽기 전용과 비활성 상태를 바꾼 뒤 문서 조회와 형제의 표시를 대조한다.
- [입력의 편집 가능 여부와 안내 문구](internal/evidence/c20-editor-eligibility-2026-12-30/README.md)는 편집 직후, 읽기 전용, 비활성, 두 속성의 동시 적용, 안내 문구 제거와 복원에서 세 선택자의 조회와 형제의 색을 대조한다.
- [편집기의 포커스 선택자](internal/evidence/c20-editor-state-2026-12-30/README.md)는 같은 입력의 반복 활성화, 제어 값 편집, 읽기 전용 입력과의 왕복, 이탈에서 세 표시 영역의 배경색과 문서 조회를 비교한다. 이탈 전파 중에는 두 입력의 공통 조상과 외부 이탈을 구분한다.
- [한 줄 입력의 포커스](internal/evidence/j12-editor-focus-2026-12-30/README.md)는 편집 가능한 입력과 읽기 전용 입력을 왕복한다. 같은 입력을 다시 누르거나 문자를 입력할 때 알림이 늘지 않아야 한다. 네 이벤트의 순서, 이동 상대, 활성 입력, 캡처와 버블 횟수, 앱 처리기와 실제 편집기 값을 대조한다.
- [한 줄 선택 방향](internal/evidence/u06-direction-2026-12-30/README.md)은 같은 범위에서 방향만 바꾼 경우와 같은 요청을 반복한 경우를 구분한다. 포커스가 있을 때와 없을 때 즉시 읽은 방향과 편집기 응답 이후의 방향, 두 알림의 횟수, 역방향 선택을 교체한 문자열과 커서를 비교한다.
- [한 줄 선택 변경 알림](internal/evidence/u06-selection-events-2026-12-30/README.md)에서 같은 범위 재요청과 한 작업의 두 변경을 구분한다. 커서만 움직인 뒤 다음 입력에서 위치와 값, 전파와 알림 횟수를 확인한다. 두 이벤트의 상대 순서가 다른 표본을 [별도 기록](internal/evidence/x16-selection-events-2026-12-30/README.md)으로 유지한다. 문서 전체의 선택과 실기기는 이 검사에 포함하지 않는다.
- [한 줄 편집 이벤트](internal/evidence/j12-editor-input-2026-12-30/README.md)에서 같은 요소가 문서의 캡처와 대상, 처리기와 버블을 거쳐야 한다. 첫 문자 선택 후 교체, 반영한 값과 다른 응답, 전파 중지와 조합 재지정을 [별도 표본](internal/evidence/x16-editor-input-2026-12-30/README.md)으로 검사한다. 웹의 합성 이벤트 호출 및 Svelte의 전파 중단 후 값 차이를 보존한다.
- [키보드 종류](internal/evidence/u06-keyboard-2026-12-29/README.md)와 [Enter 키 표시](internal/evidence/u06-enter-key-2026-12-29/README.md)를 각각 두 번들러의 한 줄 입력에서 변경하고 제거한다. 웹은 속성과 입력값, Android는 입력기의 형식·동작, iOS는 입력값과 진단 사본의 필드 설정을 확인한다.
- [iOS 26.2 한국어 키보드](internal/evidence/u06-keyboard-screen-2026-12-29/README.md)에서 7, 3을 눌렀을 때 값과 완료 표시가 함께 바뀌어야 한다. 닫고 다시 열 때도 값이 유지되며 힌트를 지우면 검색용 이동 표시로 돌아온다. 수정 전 이동으로 남던 화면은 반례로 따로 재검사한다.
- 모바일 [조합 종료](internal/evidence/u06-composition-end-2026-12-29/README.md)는 값과 힌트를 뒤로 미룬 뒤 글자를 더 입력하지 않아도 마지막 앱 응답을 적용한다. 한을 K로 바꾸는 예에서 변경 전 Android의 한 잔류와 iOS의 세 번째 편집, 변경 후 편집 두 번과 K 표시를 각각 확인한다. 종료와 함께 새 글자를 추가한 경우와 입력란을 교체한 경우도 검사한다.
- [제어 값과 선택](internal/evidence/u06-selection-2026-12-29/README.md)은 입력값이 같을 때의 선택 유지와 변환 후 커서, 모바일 조합 종료와 후속 입력을 비교한다. 웹은 완성된 한을 입력한다. 모바일은 검증용 사본에 연결한 OS 편집기와 별도로 일반 앱을 확인한다. [원본과 재검사](internal/evidence/x16-selection-2026-12-29/README.md)에서 현재 호스트와 변경 전의 호스트를 구별한다.
- [읽기 전용 입력](internal/evidence/u06-readonly-2026-12-30/README.md)은 두 번들러에서 활성 상태와 사용자 편집 차단, 앱이 보낸 값과 제한 해제 후 재입력을 확인한다. 모바일 편집기에서는 조합과 잠금, 늦은 편집 요청을 따로 검사한다. [재검사](internal/evidence/x16-readonly-2026-12-30/README.md)는 기존 선택 자료와 새 편집기의 조합 회귀를 각각 수집한 호스트에 대조한다.
- [앱이 지정하는 한 줄 선택](internal/evidence/u06-input-range-2026-12-30/README.md)은 두 번들러의 일반 앱에서 입력란에 포커스가 있는 동안 이모지 교체와 커서 이동, 문자열 끝까지 교체한 결과를 확인한다. 버튼의 요청 표시는 호출 여부만 확인한다. 두 OS 편집기에서는 조합이 끝난 뒤 마지막 범위를 적용하고 사용자가 옮긴 선택은 같은 범위를 다시 요청할 때까지 유지해야 한다. Android의 역방향과 iOS의 문서 순서는 [별도로 판정한다](internal/0109-document-controls.md#앱에서-선택-범위-지정).
- [선택 위치 조회](internal/evidence/u06-selection-read-2026-12-30/README.md)는 왼쪽 화살표로 커서를 옮길 때 텍스트와 입력 횟수가 그대로이고 앱이 읽은 새 위치에 다음 글자가 삽입되어야 한다. 요청 직후의 방향, 두 OS가 돌려준 위치, 한글 조합 중과 종료 뒤의 위치를 따로 확인한다.
- [재검사 계획](../plan/x16-composition-end.md)에 따라 [기존 키보드와 조합 기록](internal/evidence/x16-composition-end-2026-12-29/README.md)을 함께 확인한다. 웹의 조합 종료 시점, 실기기, 다른 언어의 키 표시, 키에 해당하는 제출과 화면 이동은 이 시나리오에 포함하지 않는다. 별도 복사본에서 저장한 화면을 바꾸고 해당 행의 통과 판정이 사라지는지도 확인한다.

## DOM 앱 일괄 검사

2026-12-29 · `0.1.0-draft` · X16, J10, J11, J12, C21, C29 · [계획](../plan/x16-dom-matrix.md) · [실행기](../tools/conformance/dom.mjs) · [고정 순서](../tools/conformance/dom-inputs.mjs) · [첫 묶음](internal/evidence/x16-dom-matrix-2026-12-29/README.md) · [확장 계획](../plan/x16-dom-style.md) · [구조 복제와 CSSOM을 포함한 결과](internal/evidence/x16-dom-style-2026-12-29/README.md) · [일괄 편집과 상자 조건 계획](../plan/x16-dom-containers.md) · [14종 결과](internal/evidence/x16-dom-containers-2026-12-29/README.md) · [상자와 관찰자 계획](../plan/x16-dom-observers.md) · [19종 결과](internal/evidence/x16-dom-observers-2026-12-29/README.md)

Headless Chrome 159, Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 같은 입력을 실행한다. 두 모바일은 전용 기기를 부팅하고 SPINON_SIM_DEVICE_SET과 해당 Simulator의 idb 소켓을 지정한다. 수집은 아직 존재하지 않는 출력 디렉터리를 사용한다. 각 번들러에서 Chrome의 기대값을 먼저 얻고 새로 빌드한 웹·Android·iOS 앱에서 버튼을 두 번 누른다. 입력 41종 1082행 × 번들러 2개 × 플랫폼 3개, 모두 246개 앱이다. [이름 검색과 접근성 속성, 고정 Grid](../plan/x16-dom-grid.md)의 [실행 기록](internal/evidence/x16-dom-grid-2026-12-29/README.md)을 함께 확인한다. 웹 접근성 이름은 초기·첫째·둘째 실행의 Chrome 접근성 트리 원문도 필요하다.

```sh
bun run test:conformance:dom --run "$out" "$avd" "$sim" "$IDB_SOCKET"
bun run test:conformance:dom --verify "$out"
```

- --run은 build 아래에 각 앱을 빌드하고 records에 브라우저 입력 결과·앱별 빌드 기록·초기 상태·두 차례의 관찰값과 화면을 복사한다. 수집 중 잘못된 입력이나 불일치가 생기면 해당 단계에서 중지한다. 전부 성공한 뒤에만 matrix.json을 쓴다.
- --verify는 지정한 결과의 records와 matrix.json을 다시 검사한다. 두 모드 모두 현재의 앱 소스, 보존한 Chrome 기대값과 비교한다. 파일 지문은 실행 후 바뀐 파일을 구별하는 데 사용한다. 이 동작은 외부의 기록 출처를 인증하지 않는다.
- --verify-original은 첫 9종 234행만 보관한 이전 묶음 전용이다. --verify-style은 복제와 CSSOM을 추가한 12종 319행을 검사한다. --verify-containers는 일괄 편집과 기준 상자를 포함한 14종 371행을 검사한다. --verify-observers는 상자와 관찰자까지 포함한 19종 497행을 검사한다. --verify-attributes는 속성과 지정 루트까지 포함한 22종 583행을 검사한다. --verify-clips는 [자동 크기와 스크롤 창](internal/evidence/x16-dom-clips-2026-12-29/README.md)까지 포함한 27종 731행을 검사한다. --verify-collections는 [요소 삽입과 자손 검색](internal/evidence/x16-dom-collections-2026-12-29/README.md)을 포함한 29종 788행을 검사한다. --verify-delivery는 [세로축과 Grid, 크기 관찰 취소](internal/evidence/x16-dom-observer-delivery-2026-12-29/README.md)를 포함한 32종 856행을 검사한다. --verify-options는 [문서와 이벤트, 표시와 임계값](internal/evidence/x16-dom-observer-options-2026-12-29/README.md)을 포함한 36종 954행을 검사한다. --verify의 입력 41종 중 일부가 없을 때 자동으로 범위를 줄이지 않는다.
- test:conformance는 위와 별도로 저장소의 시나리오별 고정 자료를 재검사한다. 다섯 시나리오의 웹·모바일 판정은 각 입력과 배율의 관찰 범위에만 유효하다. 한 시나리오에서 자료나 비교기 하나가 실패하면 해당 행에 성공을 기록하지 않고 다음 행을 검사한다.

### SC-DOM-001 · 문서 노드와 텍스트 편집

버전 `0.1.0-draft` · X16, J10 · [0007](0007-dom-compatibility.md). [관계와 순서](internal/evidence/j10-node-order-2026-12-28/README.md) 25행, [텍스트 대입](internal/evidence/j10-text-content-2026-12-28/README.md) 23행, [자식 교체와 편집](internal/evidence/j10-dom-editing-2026-12-29/README.md) 38행, [분리 복제와 동등성](internal/evidence/j10-clone-2026-12-29/README.md) 31행, [문서 안의 복사와 분리](internal/evidence/j10-document-nodes-2026-12-29/README.md) 23행, [문자열과 노드의 일괄 편집](internal/evidence/j10-children-2026-12-29/README.md) 34행, [요소 안팎의 삽입](internal/evidence/j10-adjacent-2026-12-29/README.md) 31행, [속성의 순서와 토글](internal/evidence/j10-attribute-order-2026-12-29/README.md) 25행이다. 분리·이동·재삽입, 잘못된 인수, 실패 후 자식 목록과 문자열을 대조한다. 전체 DOM이나 자동 회수의 완료 판정은 포함하지 않는다.

[HTML 속성 이름](internal/evidence/j10-attribute-names-2026-12-30/README.md)은 ASCII 문자별 허용 여부, 한글과 기호, 변환 도중 변경, 사용자 데이터와 복제 결과를 비교한다. 변경 전 앱의 실패와 변경 뒤 앱의 결과를 [함께 대조한다](internal/evidence/x16-attribute-names-2026-12-30/README.md).

[속성 조회와 제거](internal/evidence/j10-attribute-namespace-2026-12-29/README.md)는 이름공간을 지정했을 때 로컬 이름의 철자와 빈 값을 구별한다. 일반 속성 목록과 접근성 문자열, 자손 검색도 다시 실행했다. [검사 범위](../plan/x16-attribute-namespace.md)에 따라 초기 Android 실행 실패와 수정 후 기록을 함께 [검증한다](internal/evidence/x16-attribute-namespace-2026-12-29/README.md).

[HTML 요소의 생성과 이름공간 조회](internal/evidence/j10-create-element-ns-2026-12-29/README.md)는 원래 로컬 이름, 일반 태그 검색과 이름공간 검색의 차이, 부모 변경, 잘못된 이름과 인수 변환을 30행으로 비교한다. 검색·복제·선택자도 같은 앱 환경에서 다시 실행해 [재검사](internal/evidence/x16-create-element-ns-2026-12-29/README.md)에 포함한다.

[일반 요소의 이름과 옵션](internal/evidence/j10-element-names-2026-12-29/README.md)은 유니코드 이름과 ASCII 대소문자, 콜론, 옵션 변환 순서, 조회와 복제를 21행으로 확인한다. 초기 Android의 열거 가능 여부 차이와 수정 후 두 플랫폼의 모바일 및 웹 결과를 [함께 검사](internal/evidence/x16-element-names-2026-12-29/README.md)한다.

### SC-QUERY-001 · 목록·선택자와 상자 조회

버전 `0.1.0-draft` · X16, J11 · [0007](0007-dom-compatibility.md)과 [0008](0008-css-compatibility.md). [자식 목록](internal/evidence/j11-dom-collections-2026-12-28/README.md) 28행, [자손 검색](internal/evidence/j10-descendants-2026-12-29/README.md) 26행, [클래스](internal/evidence/j11-class-list-2026-12-28/README.md) 27행, [선택자](internal/evidence/j11-selectors-2026-12-28/README.md) 21행, [상자 조회](internal/evidence/j11-layout-read-2026-12-28/README.md) 17행, [사용자 데이터](internal/evidence/j11-data-attributes-2026-12-29/README.md) 24행이다. 변경 후 결과와 오류를 확인한다. 상자 조회와 사용자 데이터의 Chrome 기준은 웹·Android·iOS 각각 1·2.625·3 배율로 분리한다. 기본 글꼴 이름을 비교한 SC-CSS-001 결과는 유지한다.

[이름공간과 로컬 이름](internal/evidence/j10-namespace-2026-12-29/README.md)의 별도 앱 실행도 이 시나리오에서 검사한다. 검색 25행과 복제·자식·자손의 회귀 91행을 각각 두 번 확인했다. 기존 41종 일괄 실행의 행 수는 그대로 유지한다.

### SC-EVENT-001 · JS 전파와 합성 입력

2026-12-31 · [처리기 프로퍼티](internal/evidence/j12-event-handlers-2026-12-31/README.md)의 세 대상별 필드 321개, 대입과 교체·해제, 취소, 전파 순서와 두 모바일의 메모리 회수 검사를 [실행 기록](internal/evidence/x16-event-handlers-2026-12-31/README.md)으로 대조한다.

2026-12-31 · [스크립트 클릭](internal/evidence/j12-script-click-2026-12-31/README.md)에서 아홉 요소의 이벤트 필드와 비활성 상태, 첫 legend의 예외, 중첩 호출과 전파 순서를 [세션 기록](internal/evidence/x16-html-sessions-2026-12-31/README.md)과 함께 재검사한다. 클릭을 요청하면 신뢰되지 않은 이벤트가 발생한다. 이 입력으로 OS 터치와 기본 탐색을 판정하지 않는다.

버전 `0.1.0-draft` · X16, J12 · [0002](0002-ui-tree-events.md). [리스너 전파](internal/evidence/j12-dom-events-2026-12-28/README.md) 18행, [사용자 정의 이벤트](internal/evidence/j12-custom-event-2026-12-29/README.md) 26행, [키보드와 포인터](internal/evidence/j12-input-events-2026-12-29/README.md) 37행이다. 등록 해제·취소·중첩·재전송과 프로퍼티 변환을 대조한다. 묶음 입력은 루프백의 보안 컨텍스트에서 얻는다. 실제 OS 키·포인터와 교체 도중의 탭 판정은 별개다.

### SC-CSSOM-001 · 인라인 선언과 계산값

버전 `0.1.0-draft` · X16, C21, C29 · [0008](0008-css-compatibility.md). [인라인 선언](internal/evidence/c29-inline-style-2026-12-29/README.md)과 [계산값](internal/evidence/c29-resolved-box-2026-12-29/README.md) 각 27행과 [상자 크기 조건과 단위](internal/evidence/c21-size-2026-12-29/README.md) 18행이다. [테두리 상자](internal/evidence/c21-content-box-2026-12-29/README.md)와 [일반 블록의 비율](internal/evidence/c21-block-ancestors-2026-12-29/README.md) 각 18행 및 [계산 속성 열거](internal/evidence/c29-computed-indices-2026-12-29/README.md) 27행을 더했다. [자동 높이](internal/evidence/c21-size-contained-height-2026-12-29/README.md)와 [Flex 분배](internal/evidence/c21-flex-containers-2026-12-29/README.md)는 각 18행, [계산 키워드](internal/evidence/c29-computed-keywords-2026-12-29/README.md)는 28행이다. [Flex 세로축](internal/evidence/c21-column-containers-2026-12-29/README.md)과 [Grid](internal/evidence/c21-grid-containers-2026-12-29/README.md)로 배분한 크기는 각 18행에서 확인한다. [표시 유형](internal/evidence/c29-computed-display-2026-12-29/README.md)은 19행에서 부모와 배치에 따른 변화를 대조한다. 같은 객체의 선언 변경, CSS 우선순위, 렌더러가 소유한 속성의 처리, 여백과 배경 등 계산 결과를 확인한다. Chrome은 각 입력에서 DPR 1·2.625·3을 따로 실행한다. 전체 CSSOM 또는 스타일시트 변경을 판정하지 않는다.

2026-12-31 · [컨테이너 조건과 범위 조회](internal/evidence/c29-group-fields-2026-12-31/README.md)는 앱 16행과 문서 51행에서 조건 목록의 항목 편집과 원래 규칙, 범위의 시작·끝, 선언 편집에 따른 너비 변경과 복원을 검사한다. 변경 전의 조회 누락과 중간 구현에서의 선언 손실을 따로 대조한다. 기존 문서 224행과 앱 5종도 다시 검사한다.

2026-12-31 · [요소 시트의 매체 조건](internal/evidence/c29-element-media-2026-12-31/README.md)은 앱 19행과 문서 29행으로 HTML 속성의 재대입, 조건 변경과 복귀, 소유 관계, 분리 후 독립성을 검사한다. 변경 전 모바일의 누락과 변경 후 Vite·Rspack 및 세 플랫폼의 두 차례 일치, 기존 문서 입력 195행과 앱 7종의 일치를 대조한다.

2026-12-31 · [생성 시트의 교체와 문서 적용](internal/evidence/c29-constructed-sheets-2026-12-31/README.md)은 31행으로 Vite·Rspack의 웹과 모바일에서 비동기 거부와 적용 순서, 매체 전환과 너비를 확인한다. 문서 입력 68행과 기존 일곱 입력 127행을 두 모바일에서 두 번씩 대조한다. 모바일 한도는 별도로 검사한다.

2026-12-30 · [중첩 규칙과 그룹의 조회·편집](internal/evidence/c29-nested-rules-2026-12-30/README.md)은 두 단계 아래 규칙의 너비와 부모·자식 삭제 후 복원을 Vite·Rspack 앱 17행에서 대조한다. DOM 소유 문서의 28행과 그룹·이름공간·변환 중 삭제 9행, 기존 다섯 입력 90행을 각각 두 번 확인한다. 이전 선언·삽입·목록과 인라인 선언·계산값 번호 앱도 [재검사](internal/evidence/x16-nested-rules-2026-12-30/README.md)한다. 그룹 조건 편집과 모든 규칙의 렌더링은 판정하지 않는다.

2026-12-30 · [규칙의 선언·선택자](internal/evidence/c29-rule-declaration-2026-12-30/README.md)는 Vite·Rspack 앱의 선택자 교체, 클래스 변경과 우선순위에 따른 너비를 16행으로 대조한다. DOM 소유 문서에서 소유 관계와 선언·선택자 25행, 초기 순서·중첩 보존·변환 실패 등 9행을 확인한다. 이전 편집·연결·번호 변환 문서 56행과 삽입·삭제, 시트 목록, 인라인 선언과 계산값 번호 앱도 [같은 환경에서 확인](internal/evidence/x16-rule-declaration-2026-12-30/README.md)한다. 중첩 규칙의 직접 편집은 제외한다.

2026-12-30 · [규칙 편집](internal/evidence/c29-rule-edit-2026-12-30/README.md)은 Vite·Rspack의 웹과 각 모바일에서 두 번씩 15행을 대조한다. 최상위 규칙 삽입·삭제와 클래스 변경을 거쳐 너비가 원래대로 돌아와야 한다. DOM 소유 문서에서는 비활성화와 복제, 인수 변환 중 교체, 이름공간 규칙의 예외를 포함한 26행, 번호 변환 도중 편집 4행과 이전 연결 수명 26행을 각각 두 번 비교한다. [재검사](internal/evidence/x16-rule-edit-2026-12-30/README.md)에 기존 목록, 인라인 선언, 계산값 번호와 복제를 포함한다. 중첩 규칙 편집과 외부 시트는 제외한다.

2026-12-30 · [문서 스타일시트](internal/evidence/c29-stylesheet-list-2026-12-30/README.md)의 목록·번호·소유 관계와 제출 뒤 같은 객체 13행을 두 번들러와 세 플랫폼에서 비교한다. 별도로 DOM 소유 문서에서 같은 원문 대입, 조상 이동과 복제, 분리된 규칙을 26행으로 대조한다. 두 경우 모두 변경 전 모바일의 누락을 보존한다. [재검사](internal/evidence/x16-stylesheet-list-2026-12-30/README.md)에는 인라인 선언, 계산값 번호와 요소 복제도 포함한다. 규칙 편집과 외부 시트, MIME 매개변수의 호환은 판정에서 제외한다.

2026-12-30 · [글꼴 목록](internal/evidence/c29-font-family-2026-12-30/README.md) 35행에서 이름과 일반 키워드, 상속과 복원, 긴 이름, 인라인 선언의 인용과 우선순위를 비교한다. 변경 전 Vite의 모바일 첫 행 실패와 변경 후 두 번들러의 세 플랫폼별 두 번의 일치가 기준이다. 인라인·번호·키워드도 같은 호스트로 재검사한다. 기존 41종 일괄 실행과 별도이며 SC-CSS-001의 미지정 초기 글꼴 차이는 그대로 남는다.

### SC-OBSERVE-001 · 뷰포트 여백과 기기 픽셀 크기

버전 0.1.0-draft · X16, J12 · [관찰 순서](internal/0145-layout-observers.md). [교차 영역](internal/evidence/j12-viewport-margin-2026-12-29/README.md) 42행에서 관찰자별 여백과 조상 창, 경계 접촉과 분리를 비교한다. [내용 영역의 기기 픽셀](internal/evidence/j12-device-pixels-2026-12-29/README.md) 21행은 위치만 바뀔 때 선택한 크기 기준과 등록 변경에 따른 알림 횟수를 포함한다. [지정 루트](internal/evidence/j12-observer-root-2026-12-29/README.md)의 37행은 루트 안팎의 잘림과 실제 화면과의 차이를 구분한다. [스크롤 여백](internal/evidence/j12-scroll-margin-2026-12-29/README.md)과 [clip으로 전환](internal/evidence/c13-document-clip-2026-12-29/README.md)은 각 42행으로 안쪽 창과 바깥 창에서 잘리는 위치를 비교한다. [크기 관찰의 취소와 재등록](internal/evidence/j12-resize-batches-2026-12-29/README.md)은 32행에서 같은 전달 차례에 남은 알림을 확인한다. [교차 관찰 옵션](internal/evidence/j12-observer-options-2026-12-29/README.md) 30행에서 임계값과 비율의 단정밀도 변환을 비교한다. Chrome 배율 1·2.625·3을 구분한다. 화면의 최종 합성과 실기기는 평가하지 않는다.

## 버전·변경 이력

2026-12-29 · [현재 기록](internal/evidence/x16-dom-grid-2026-12-29/README.md)은 SC-DOM-001의 접근성 문자열, SC-QUERY-001의 이름 검색, SC-CSSOM-001의 Grid 선·반복·자동 배치를 포함한다. 각 입력의 검사와 OS의 보조 기술 동작은 구별한다.

2026-12-29 · [이름 검색 뒤의 비동기 검사](internal/evidence/s08-catalog-names-2026-12-29/README.md)에서 SC-INPUT-001의 Android 취소와 중복 종료 두 차례 및 SC-ASYNC-001의 이름 검색 추가 뒤 실행을 확인한다.

2026-12-29 · SC-INPUT-001의 Android 개별 검사에 취소와 중복 종료를 추가했다. 36종과 함께 보관한 엄격 판정은 해당 실행 시점의 결과를 유지한다.

2026-12-29 · SC-DOM-001, SC-EVENT-001, SC-CSSOM-001, SC-OBSERVE-001에 [네 입력](internal/evidence/x16-dom-observer-options-2026-12-29/matrix.json)을 추가했다. SC-INPUT-001은 이동 후 재입력과 교체 시점의 기각, iOS에서 UIKit 취소와 시험용 중복 종료까지 검사한다. 모든 취소의 프레임과 Android에서의 중복 종료 검사는 남아 있다.

2026-12-29 · SC-CSSOM-001과 SC-OBSERVE-001에 [세 가지 입력](internal/evidence/x16-dom-observer-delivery-2026-12-29/matrix.json)을 추가했다.

2026-12-29 · [접근성 전환과 연속 탭](internal/evidence/s08-catalog-transitions-2026-12-29/README.md)의 지문과 비교기를 추가했다. SC-A11Y-001의 Android 판정은 수정 후 고정 입력에서 통과다. SC-INPUT-001은 취소와 대상 교체 중의 프레임 추적이 남아 모바일 두 플랫폼 모두 부분 검증이다.

2026-12-30 · [웹 터치 종료와 비동기 입력](internal/evidence/x16-web-terminal-2026-12-30/README.md)을 비교한다. SC-INPUT-001은 실제 브라우저 전달과 시험용 입력을 분리하고 SC-ASYNC-001은 두 웹 번들의 변경 전후를 비교한다.

2026-12-30 · [웹 입력과 브라우저 표시 대조](internal/evidence/x16-web-presentation-2026-12-30/README.md)를 추가했다. SC-INPUT-001의 웹 부분 판정을 유지한다.

2026-12-30 · [읽기 전용 입력과 조합 회귀](internal/evidence/x16-readonly-2026-12-30/README.md)를 SC-KEYBOARD-001에 추가했다. 세 플랫폼의 기존 판정을 유지한다.

2026-12-30 · [앱에서 선택 범위를 지정한 기록](internal/evidence/x16-input-range-2026-12-30/README.md)을 SC-KEYBOARD-001에 추가했다. 이전의 조합 종료 및 읽기 전용 입력도 각각 수집 당시의 호스트로 확인한다.

2026-12-30 · [커서와 선택 위치의 재검사](internal/evidence/x16-selection-read-2026-12-30/README.md)를 SC-KEYBOARD-001에 추가했다. 기존 요청 기록과 변경 이후의 편집기 조회를 함께 대조한다.

2026-12-30 · [한 줄 편집 중의 입력 이벤트](internal/evidence/x16-editor-input-2026-12-30/README.md)를 SC-KEYBOARD-001에 추가했다. 9개 경로의 2,201개 파일을 12개 검사로 확인한다.

2026-12-30에 SC-KEYBOARD-001에 [선택 변경 알림](internal/evidence/x16-selection-events-2026-12-30/README.md)을 추가했다. 해당 행은 10개 경로의 파일 2,428개를 13개 검사로 확인한다. 다른 13개 행의 입력과 판정은 유지했다.

2026-12-30 · [선택 방향과 편집기 응답](internal/evidence/x16-direction-2026-12-30/README.md)을 SC-KEYBOARD-001에 추가했다. 11개 경로의 파일 2,587개를 14개 검사로 확인한다.

2026-12-30 · [입력 사이의 포커스 이동](internal/evidence/x16-editor-focus-2026-12-30/README.md)을 SC-KEYBOARD-001에 추가했다. 12개 경로의 파일 2,960개를 15개 검사로 확인한다.

2026-12-30 · [한 줄 편집기와 CSS](internal/evidence/x16-editor-state-2026-12-30/README.md)를 SC-KEYBOARD-001에 추가했다. 13개 경로에서 3,303개 파일을 16개 검사로 확인한다.

2026-12-30 · [편집 가능 여부와 안내 문구](internal/evidence/x16-editor-eligibility-2026-12-30/README.md)를 SC-KEYBOARD-001에 추가했다. 14개 경로에서 3,693개 파일을 17개 검사로 확인한다.

2026-12-31 · [필수 입력과 선택 입력](internal/evidence/x16-required-2026-12-31/README.md)을 SC-KEYBOARD-001에 추가했다. 15개 경로에서 3,965개 파일을 18개 검사로 확인한다.

2026-12-31 · [필수 값 누락과 invalid 이벤트](internal/evidence/x16-validity-2026-12-31/README.md)를 SC-KEYBOARD-001에 추가했다. 16개 경로에서 4,363개 파일을 19개 검사로 확인한다.

2026-12-31 · [요소와 클릭의 세션 기록](internal/evidence/x16-html-sessions-2026-12-31/README.md)을 SC-HTML-001과 SC-EVENT-001에 추가했다. 당시 112개 경로에서 파일 13,357개를 194개 검사로 확인했다.

2026-12-31 · [이벤트 처리기 기록](internal/evidence/x16-event-handlers-2026-12-31/README.md)을 SC-EVENT-001에 추가했다. 전체 113개 경로에서 파일 13,361개를 195개 검사로 확인한다.

2027-01-01 · [한 줄 입력의 값과 선택, 앱 오류](internal/evidence/x16-input-values-2027-01-01/README.md)를 SC-KEYBOARD-001에 추가했다. 이 행의 19개 경로와 파일 4,372개를 20개 검사로 대조한다. 전체 116개 경로의 파일 13,370개를 196개 검사로 확인한다.

2027-01-01 · [종류별 선택, URL 공백 처리와 복제](internal/evidence/x16-input-kinds-2027-01-01/README.md)를 SC-KEYBOARD-001의 입력 세션 검사에 추가했다. 이 행의 20개 경로와 파일 4,376개를 20개 검사로 대조한다. 전체 117개 경로의 파일 13,374개를 196개 검사로 확인한다.

2027-01-01 · [URL 입력의 형식 오류와 검사 대상 여부](internal/evidence/x16-url-validity-2027-01-01/README.md)를 SC-KEYBOARD-001의 세션 비교에 포함한다. 이 행의 21개 경로와 파일 4,380개를 20개 검사로 대조한다. 전체 118개 경로의 파일 13,378개를 196개 검사로 확인한다.

2027-01-01 · [이메일 단일 주소와 목록](internal/evidence/x16-email-validity-2027-01-01/README.md)을 SC-KEYBOARD-001에 연결했다. 이 행의 22개 경로와 파일 4,384개를 20개 검사로 대조한다. 전체 119개 경로의 파일 13,382개를 196개 검사로 확인한다.

2027-01-01 · [전환 뒤 현재 값과 속성](internal/evidence/x16-input-modes-2027-01-01/README.md)을 SC-KEYBOARD-001에 추가했다. 이 행의 23개 경로와 파일 4,388개를 20개 검사로 대조한다. 전체 120개 경로의 파일 13,386개를 196개 검사로 확인한다.

2027-01-01 · [숫자 입력의 문자열과 변환 예외](internal/evidence/x16-number-value-2027-01-01/README.md)를 SC-KEYBOARD-001에 추가했다. 이 행의 24개 경로와 파일 4,392개를 20개 검사로 대조한다. 전체 121개 경로의 파일 13,390개를 196개 검사로 확인한다.

2027-01-01 · [숫자 입력의 범위와 간격](internal/evidence/x16-number-validity-2027-01-01/README.md)을 SC-KEYBOARD-001에 추가했다. 이 행의 25개 경로와 파일 4,396개를 20개 검사로 대조한다. 전체 122개 경로의 파일 13,394개를 196개 검사로 확인한다.

이 카탈로그와 시나리오 ID는 공개 적합성 계약의 초안 버전 `0.1.0-draft`에 속한다. 문서 ID `0009` 및 시나리오 ID `SC-*`는 변경 가능한 제품 버전이 아니다. 시나리오 입력·oracle·pass criteria가 달라지면 이력과 fixture hash를 남긴다. 지원 버전 숫자 변경은 사용자가 출시·호환성 정책을 정한 뒤에만 한다.
