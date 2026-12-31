# 0113 · 개발 문서 트리 조사

**계약 버전** `0.1.0-draft` · X13

[개발 명령](../api/cli.md#문서-트리-조회) · [MCP](../api/mcp.md) · [세 플랫폼 실행 기록](evidence/x13-document-tree-2026-12-28/README.md)

## 요소별 CSS 값

2026-12-29 추가 · [계획](../../plan/x13-resolved-style.md) · [비교 기록](evidence/x13-resolved-style-2026-12-29/README.md) · [구현](../../packages/cli/src/inspect-style.mjs)

- [CLI](../api/cli.md#문서-트리-조회)의 inspect node와 inspect selected에서 --styles를 지정하거나 [MCP](../api/mcp.md)에서 styles를 true로 지정하면 nodes[0].resolvedStyle에 값이 담긴다. 예를 들어 메서드 inspect_node에 `{"session":"1234567890abcdef12345678","revision":"2","node":"4","styles":true}`를 전달한다. 세션과 변경 번호, 선택한 노드의 기존 검사를 통과해야 한다. 종료·변경 뒤에는 STALE이다. CLI의 inspect tree에 --styles를 사용하면 USAGE다.
- [세션 조회](../../packages/cli/src/session.mjs)에서 요청한 노드 하나의 값을 직렬화한다. 이전 앱이 보낸 상세 자료도 읽는다. 새 모바일 문서 앱은 기존 두 칸에 계산된 visibility와 z-index를 보낸다. 이전 버전에서 해당 값이 누락되면 키를 생략한다. 저장된 자료를 읽기만 하며 입력을 실행하거나 다른 스레드의 계산을 기다리지 않는다. 상세가 없으면 null이다. 대표적인 예는 텍스트 노드와 숫자 버튼 앱, 전송 상한으로 스타일을 생략한 장면이다.
- 값은 CSS 이름과 문자열이다. display, position, visibility, pointer-events, z-index, opacity, box-sizing, font-size, color, background-color, overflow와 두 축, width, height, margin, padding, border-width와 각각의 네 방향이다. display는 [계산 스타일 조회](0142-layout-read.md)와 같은 단계의 값을 쓴다. 내부 배치용 블록 변환으로 inline-block과 flow-root 등을 덮어쓰지 않는다. 계산값이나 사용할 상자 정보가 없으면 속성을 생략한다. 사방의 축약형은 같은 값이 반복되는 경우 표준 순서로 줄인다. 길이는 유효 숫자 여섯 자리의 CSS 픽셀, 색은 8비트 RGB와 필요한 경우 소수점 이하 세 자리까지의 알파다.
- 너비와 높이는 상자 모델의 테두리 또는 내용 크기에서 가져온다. 변환되거나 잘린 화면 사각형, 화면 배율을 적용한 물리 픽셀 크기를 사용하지 않는다. 모바일 배경은 제출된 상자의 단색 페인트가 있을 때에 한정한다. 글꼴 파일·CSS 변수·이미지 주소·전체 스타일시트, 브라우저 모든 CSS 계산값과 실제 합성 결과는 대상 밖이다.

### 키워드와 글꼴 굵기

2026-12-29 추가 · [구현 전 비교](../../plan/x13-inspect-keywords.md) · [변경 전후 기록](evidence/x13-inspect-keywords-2026-12-29/README.md)

- Chrome, Android AVD 및 iOS Simulator에서 동일한 CSS 키로 반환한다. 예를 들어 border-style이 "solid dashed dotted solid"이면 위쪽부터 시계 방향으로 실선·파선·점선·실선이다. 한 변이라도 알 수 없으면 축약형은 빠진다.
- cursor, isolation, direction, writing-mode, text-align, text-transform, text-overflow, word-break, line-break, overflow-wrap, white-space-collapse, text-wrap-mode, text-decoration-style, font-style, flex-direction, flex-wrap, object-fit과 사방의 border-*-style은 [허용한 단일 키워드](../../packages/cli/src/inspect-keywords.json)만 보낸다. 이미지가 있는 커서나 각도가 붙은 기울기처럼 복합 값은 생략한다. font-weight는 1~1000의 유한한 수를 문자열로 표시한다.
- 새 상세 배열은 14칸이다. 13번째는 [규칙 정보](0117-source-locations.md#선택한-요소의-css-선언) 또는 null이다. 14번째는 표의 순서대로 각 선택지의 0부터 시작하는 번호 21개와 글꼴 굵기 하나를 담는다. 모르는 값은 각각 null이다. [모바일의 표](../../crates/spinon-style/src/stylo_dom/cascade/cssom.rs)와 CLI 표의 순서를 검사한다. 길이·형식·범위를 위반한 보고는 거부한다. 기존 12칸과 규칙 정보가 있는 13칸도 허용한다. 일반 조회와 로그에는 이 목록을 포함하지 않는다.
- 장면 크기를 생략해도 용량을 넘기면 14번째 칸과 비어 있는 규칙 칸을 모든 요소에서 뺀다. 이 경우와 구형 앱에서는 추가 속성을 반환하지 않는다. 기존 규칙과 상자, 모바일의 대기열·접근성 정보를 먼저 보존한다.

## 공통

- dev의 같은 프로젝트·기기·세션에서 가장 최근에 수신해 검증한 장면을 조회한다. [세션](../../packages/cli/src/session.mjs)의 revision은 보고를 받아들일 때마다 증가한다. 한 번의 입력이 여러 제출을 만들 수 있고, 폴링 사이의 모든 제출을 기록하지 않는다. document-frame 이벤트는 노드 수와 출처·순번 등 요약만 담는다. 세션에는 최신 배열 한 개만 보관한다.
- 노드는 main부터 문서 순서다. node는 양의 정수이고 parent는 먼저 나온 부모의 번호다. 루트에만 0을 쓴다. tag와 role은 지원 요소 또는 #text와 태그 기준의 역할이다. disabled는 비활성 속성이다. 기기 보조 기술이 실제로 읽는 이름·순서와 다를 수 있다. 숫자 키는 같은 세대의 같은 프로세스 또는 브라우저 문서 안에서만 비교한다.
- bounds는 현재 창에서 자르기 전의 [x, y, 너비, 높이]다. 상자가 없거나 모바일에서 회전 등 변환을 해석하지 못하면 null이다. background는 알 수 있는 단색 sRGB 배경의 0~1 RGBA이며 없으면 null이다. 투명·미지정 처리에는 플랫폼 차이가 있다. 글자·입력값·속성 문자열·전체 계산 스타일·합성 이미지는 반환하지 않는다. 확인된 JSX·TSX 요소에는 [원본 위치](0117-source-locations.md)가 있다.
- [검사기](../../packages/cli/src/tree.mjs)는 태그 목록, 유한한 좌표, 크기, 색상, 중복 노드와 부모 참조, 한도(256노드·65,536바이트)를 확인한다. 지원 범위를 벗어난 트리는 일부만 내보내지 않는다. 세션 종료, 새 빌드 시작 후 첫 결과 이전, 런타임 실패, 장면 부재, 잘못된 노드나 revision은 STALE이다. 빌드 오류로 이전 앱이 유지되는 동안에는 이전 세대를 조회한다.

## 모바일

- [Rust 진입점](../../crates/spinon-ffi/src/runtime_gpu/ffi/inspect.rs)은 cli-document-inspect 기능과 SPINON_CLI_PREVIEW 개발 앱에서만 연결한다. 렌더 큐에서 draw 직후 `spinon_runtime_gpu_host_inspect(host)`를 호출한다. 호스트는 호출 동안 유효해야 한다. null이면 조회할 장면이 없다. 반환한 UTF-8 JSON 복사본은 spinon_runtime_gpu_controls_free로 한 번 반환한다.
- [앱](../../packages/cli/native/document_preview.h)은 PID, 프로세스 내 제출 번호 frame, submitUs, 문서 순번·렌더 순번·배율·뷰포트·스크롤·노드 배열을 앱 전용 임시 파일에서 trace.txt.tree로 교체한다. [수신](../../packages/cli/src/native.mjs)은 PID와 파일 길이, 역행한 프레임을 확인한다. 새 프로세스를 시작하기 전에 이전 파일을 지운다.
- source는 gpu-submit이다. viewport는 CSS 픽셀, scroll과 bounds는 표면 기준 물리 픽셀이고 scale이 변환 배율이다. paintOrder와 hitTestOrder는 장면에 저장된 순서다. submitUs는 뷰포트 동기화부터 draw 반환까지 CPU에서 관찰한 마이크로초다. 이전 JS 처리와 OS 화면 합성 시간은 포함하지 않는다. 화면이 가려졌거나 앱이 백그라운드인지는 이 값으로 판정할 수 없다.

### 회전 중 제출 취소

화면이 무효화되면 앱은 이전 장면 파일을 지운다. Android에서 앱의 PID를 확인하고 파일이 존재하는지 점검한 직후 파일이 사라질 수 있다. 이때 열기에 실패하고 여전히 경로가 없으면 iOS의 ENOENT 처리처럼 제출 대기로 돌아간다. 취소된 장면을 새 프레임으로 돌려주지 않는다. 파일이 남아 있는 상태에서 열기 실패, 이미 연 파일의 읽기 오류, 기기 연결 실패는 DEVICE다. PID가 달라지면 STALE이다. [삭제 경계 재현](evidence/e07-android-tree-2026-12-29/README.md)

## 제출 장면의 변경 번호

2026-12-28 · `0.1.0-draft`. 모바일 개발 앱에서 현재 제출한 장면을 잠그고 문서와 배치가 그 장면에 대응하는지 확인한다. 제출하지 않았거나 번호가 달라진 경우 해당 조회를 발행하지 않는다. 예를 들어 [인라인 높이 변경 뒤](evidence/s08-async-2026-12-28/vite/ios/report-4.json) 트리, 개별 노드 조회와 document-frame 로그에 다음 값이 함께 들어간다.

```json
{"sceneKey":{"generation":1,"document":14,"render":6,"style":1,"environment":0,"intrinsicSize":0,"scroll":0,"sequence":8}}
```

generation은 Rust 문서 세대다. document와 render는 문서와 렌더 트리, style은 [부분 스타일 변경](0063-c13-3-scroll-gestures.md), environment는 환경, intrinsicSize는 내재 크기, scroll은 스크롤 상태의 변경 번호다. 바깥 scroll은 물리 픽셀 좌표다. sequence는 그 장면이 여전히 현재 장면인지 확인하는 순번이다. CLI 빌드 generation과 조회 revision, 선택 보고도 포함하는 frame과는 독립이다. 로그에는 폴링으로 수신한 보고만 남는다. 번호의 증가량으로 OS 표시 횟수를 계산할 수 없다.

내부 전송 배열의 첫 두 칸은 기존 document와 render다. 일곱째 칸은 선택 번호 또는 0이고 여덟째 칸은 generation, style, environment, intrinsicSize, scroll, sequence 순이다. 변경 번호는 모두 0 이상의 JS 안전 정수다. 형식이나 개수가 잘못되면 보고를 폐기한다. 예전 6·7칸 보고와 웹에는 sceneKey가 없다.

## 모바일 접근성 정보

2026-12-29 · `0.1.0-draft`. 모바일 개발 앱에서는 같은 장면의 [컨트롤 생성 코드](../../crates/spinon-ffi/src/runtime_gpu/ffi/controls.rs)를 사용한다. 예를 들어 [이름 없는 비활성 버튼](evidence/x13-semantics-2026-12-29/vite/android/0.json)의 노드에는 다음 정보가 있다.

```json
{"accessibility":{"role":"button","order":4,"hasName":false,"enabled":false,"screenTitle":false,"backTarget":false}}
```

role은 button, textbox, staticText, link, image, list, listitem 중 하나다. order는 앱의 목록 행까지 펼친 컨트롤 순서로 0부터 센다. hasName은 공백을 제외한 레이블 유무, enabled는 호스트에 요청한 활성 상태다. screenTitle과 backTarget은 한 개로 결정된 제목과 뒤로 가기 대상이다. 별도 컨트롤이 없는 노드는 null이다. [OS 대조 결과](evidence/x13-semantics-2026-12-29/README.md)의 목록 행에 속한 문단이 한 예다. bounds는 기존 배치 영역이므로 클리핑 뒤의 OS 영역과 다를 수 있다. 화면 낭독기의 발화와 탐색 순서는 제공하지 않는다.

내부 아홉째 칸에 노드 번호와 상태 비트의 쌍을 실어 보낸다. 낮은 비트부터 이름, 제목, 뒤로 가기, 활성 여부다. [검사기](../../packages/cli/src/inspect-controls.mjs)는 순서·참조·역할·상태와 목록 관계가 맞지 않으면 보고 전체를 폐기한다. 모바일 내부 본문이 65,456바이트를 넘으면 장면 크기와 추가 스타일, 대기열을 뺀 뒤에도 한도를 넘을 때 이 칸을 생략한다. 이후에도 크면 나머지 계산값을 뺀다. 그래도 크면 보고하지 않는다. 생략한 보고, 옛 앱과 웹에는 accessibility 필드가 없다. 문단·입력값·레이블·목적지 원문은 조사 정보에 싣지 않는다.

## 모바일 JS 대기열

2026-12-29 · 0.1.0-draft · [사전 기준](../../plan/x13-queue.md) · [실행 결과](evidence/x13-queue-2026-12-29/README.md)

모바일 개발 세션에서 `spinon inspect tree --json`과 같은 보고 번호의 `inspect node`, MCP의 inspect_tree와 inspect_node는 scheduler가 있으면 [출처별 명령 통계](0006-js-task-scheduler.md#명령-출처와-포화-조회)에 policy를 더해 돌려준다. 예를 들어 scheduler.commands.presented.removed는 화면에 표시된 대상을 활성화하려고 큐에서 꺼낸 횟수다. JS 오류나 오래된 대상의 거절도 가능하다. 성공한 클릭 수로 해석하지 않는다.

내부 열째 칸은 가중 순환 여부와 통계 객체의 쌍이다. policy는 strict-priority-fifo 또는 weighted-8-4-1-fifo다. [수신기](../../packages/cli/src/inspect-scheduler.mjs)는 필드와 등급, 안전한 정수, 수락 수에서 꺼냄과 실패 회수를 뺀 값과 현재 대기 수의 합을 검사한다. 값이 모순되거나 알 수 없는 필드가 있으면 보고를 폐기한다. 로그 요약에는 이 통계를 복사하지 않는다.

2026-12-31 · 0.1.0-draft · 프레임 신호를 검사한 개발 세션은 [신호 통계](0006-js-task-scheduler.md#프레임-신호의-교체와-폐기)를 함께 전송한다. 예를 들어 다음 값은 일시정지 때 한 건을 폐기한 뒤 새 신호가 대기 중이고 선택한 수가 0인 상태다.

```json
{"accepted":258,"replaced":256,"discarded":1,"rejected":3,"pending":1}
```

위 객체는 `scheduler.frameSignals`에 있다. 출처별 명령 수에 더하지 않는다. [수신기 검사](../../packages/cli/test/tree.test.mjs)는 신호 합계와 대기 한도, 정지 후 남은 대기와 안전한 정수 범위를 확인한다. 필드가 없는 이전 기록은 계속 읽는다. 추가 필드를 거절하는 이전 CLI와 새 앱을 함께 쓰면 조사가 실패할 수 있으므로 같은 소스의 CLI를 쓴다.

통계는 조사 시작 때 별도 잠금으로 읽는다. 제출 장면의 생성 시각과 다를 수 있고 관찰 사이의 모든 작업을 추적하지 않는다. 큐 경합, 이전 앱, 크기 초과, 웹이면 필드가 없을 수 있다. 내부 자료가 65,456바이트를 넘으면 장면 크기, 추가 스타일, 대기열 통계, 접근성 정보, 나머지 상세 스타일 순으로 생략한다. 기본 구조도 넘으면 보고하지 않는다.

## 제출 장면의 크기

2026-12-30 · `0.1.0-draft` · [송신](../../crates/spinon-ffi/src/runtime_gpu/ffi/inspect.rs) · [수신](../../packages/cli/src/tree.mjs) · [Android와 iOS 기록](evidence/e05-tap-window-2026-12-30/README.md)

모바일 개발 앱의 `inspect tree`와 `inspect node`, MCP의 `inspect_tree`와 `inspect_node`는 같은 제출의 크기를 `data.sceneSize`에 담을 수 있다. 한 노드만 조회해도 전체 장면의 수를 유지한다. 예를 들어 문서 셸과 숨긴 자손까지 256개이고 main부터 조회한 행이 249개인 화면에서 다음 값을 받는다.

```json
{"documentNodes":256,"renderBoxes":6,"images":0}
```

내부 열한째 칸은 위 순서의 세 정수다. 첫 값은 제출 문서의 전체 노드 수, 둘째와 셋째는 해당 렌더 스냅샷의 상자와 이미지 수다. 메모리 바이트 수나 입력 기록의 보관 여부는 알 수 없다. 대기열을 얻었을 때만 그 뒤에 붙인다. 이전 6~10칸 자료, 웹, 대기열을 읽지 못했거나 크기 때문에 생략한 경우에는 필드가 없다. 세 값이 모두 0 이상의 안전한 정수여야 한다. 노드가 조사 행 수보다 적거나 상자가 기하 정보가 있는 행 수보다 적어도 보고 전체를 거절한다.

## 웹

- [브라우저 관찰기](../../packages/cli/src/web-tree.mjs)는 main#app에 WeakMap ID를 붙여 변경·입력·스크롤·크기 변경을 프레임 단위로 모은다. source는 dom이다. viewport와 bounds, scroll은 CSS 픽셀이다. 단색 배경은 지원하는 rgb·rgba 값에서 읽는다. GPU 순서와 제출 시간은 제공하지 않는다.
- 로컬 서버는 같은 origin, 실행 토큰, 현재 세대 및 관찰을 마지막으로 연 문서의 임의 키를 확인한다. 한 문서에서 중복되거나 뒤늦은 결과는 409로 거절한다. 브라우저 종료 자체는 dev의 종료가 아니므로 마지막으로 보고된 장면이 남을 수 있다. 임의 시점의 CSS 애니메이션을 추적하거나 브라우저의 전체 요소 검사기를 제공하지 않는다.
