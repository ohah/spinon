# 빌드 파일 분석

**제안 0.1.0-draft** · X20 · 첫 공식 지원 버전 미정

[저장소의 개발 CLI](cli.md)에서 `analyze --project <경로> --platform web|android|ios --bundler vite|rspack --out <새 디렉터리> [--json]`를 실행한다. 플랫폼은 web, 번들러는 vite, 프로젝트는 현재 디렉터리가 기본이다. Node 24와 Bun 워크스페이스 의존성이 필요하다.

```sh
node packages/cli/src/main.mjs create demo
node packages/cli/src/main.mjs analyze --project demo --platform android --bundler rspack --out report --json
```

[명령](../../packages/cli/src/main.mjs)은 JS development 번들 한 개와 원본 소스맵, 웹일 때 HTML을 생성한다. [문서 렌더러](cli.md#react-문서-빌드)는 모바일의 shell.html도 HTML에 집계한다. 문서에 삽입한 CSS 크기는 HTML에 포함된다. 일반 보고서 report.json과 별도로 [분석기](../../packages/cli/src/analysis.mjs)가 analysis.json을 쓴다. 성공 시 종료 코드 0과 동일한 JSON을 반환한다. `--json`에서는 CLI의 data에 담는다. 앱 실행이나 네이티브 빌드가 없으므로 Android SDK와 Xcode가 없어도 JS를 분석할 수 있다.

- schemaVersion은 정수 1이다. platform·bundler·mode가 대상을 구분한다. files는 이름 name, kind, 압축 전 원본 bytes와 소문자 sha256을 포함한다. totals에는 javascript·stylesheet·image·font·sourceMap·html마다 count와 bytes가 있다. 빈 종류는 둘 다 0이다.
- 최상위 bytes는 소스맵을 포함한 파일 크기 합계다. 보고서 자체는 제외한다. 설치 크기나 전송량과 다르다. stages.bundleMs는 컴파일 호출부터 반환까지, writeMs는 출력 디렉터리와 번들·소스맵·일반 보고서 저장까지의 단조 시계 경과 시간이다. 분석 JSON 자체의 기록과 명령행 준비는 제외한다.
- 기존 경로를 덮어쓰지 않는다. 인자 오류 2, 프로젝트·저장 실패 3, 도구 오류 4, 컴파일·분석 실패 6을 사용한다. 실패한 디렉터리에 일부 파일이 남을 수 있다. 소스맵과 분석 자료는 로컬에서 관리하며 앱에 포함하지 않는다.
- analyze는 단일 JS 경로를 따른다. 별도 파일로 출력하는 CSS·에셋과 다중 청크의 조합은 [C02 분석 실행기](../../spikes/css-bundler/analyze-local-graph.mjs)에서 같은 형식을 사용한다. 전용 디렉터리에서 고정 의존성을 설치한 후 `node analyze-local-graph.mjs vite ios ./capture`를 실행한다. 이 개발 도구는 production 모드 fixture의 수집·검증과 그래프 저장 시간을 재며, 실행 자원만 집계하므로 map은 0이다. 공유 콘텐츠는 논리 파일별로 센다.

[확인한 여덟 결과](../internal/evidence/x20-analysis-2026-12-28/README.md)는 개발 호스트에서 수집했다. 기기 프레임과 네이티브 패키지 크기는 측정하지 않았다.

## 문서 앱에 포함된 자원

```sh
node packages/cli/src/main.mjs analyze --project packages/cli/examples/feed --platform ios --bundler vite --out feed-analysis --json
```

문서 앱의 개발 분석에는 [embedded](../../packages/cli/src/embedded.mjs)가 추가된다. 일반 앱과 모바일 그래프는 기존 형식을 유지한다. [여섯 빌드 결과](../internal/evidence/x20-document-analysis-2026-12-28/README.md)에서 파일마다 원본과 포함된 크기를 대조했다.

- embedded.files의 owner는 index.html, shell.html 또는 app.js다. offset은 처음부터 0으로 세는 UTF-8 바이트 위치다. bytes와 sha256은 그 위치에서 시작하는 실제 출력 범위를 나타낸다. contentBytes와 contentSha256은 내장 자원 자체를 나타낸다.
- stylesheet는 비어 있지 않은 style 내용이다. 태그를 빼고 UTF-8로 삽입한 CSS를 센다. image는 JS 따옴표 안의 완전한 `data:image/png;base64,` 문자열이다. bytes에는 접두어와 base64가 포함된다. contentBytes는 디코딩한 PNG 바이트 수다. 표준 base64 표기와 PNG 시그니처를 확인한다. 이미지 전체의 유효성은 디코더에서 판정한다.
- embedded.totals는 종류별로 count, bytes, contentBytes를 합산한다. 같은 문자열도 출력된 횟수만큼 센다. 파일 총량에는 이미 포함된 크기라서 최상위 bytes와 totals에 다시 더하지 않는다. 예제의 PNG는 원본 7,283바이트, JS 안에서 9,734바이트다.
- 실행 여부나 실제 렌더링 횟수는 추정하지 않는다. 주석·소스맵, 템플릿 리터럴, 이스케이프나 조합으로 만든 주소, CSS 안의 URL과 외부 자원은 이미지 집계에서 제외한다. 삽입된 CSS가 셸과 일치하지 않거나 이미지가 포함된 JS를 파싱할 수 없으면 BUILD(6)로 종료한다.

## 문서 CSS 규칙

2026-12-28 · 0.1.0-draft · U01. 문서 앱에 비어 있지 않은 CSS가 있으면 `analyze`가 [규칙 분석](../../packages/cli/src/css-analysis.mjs)을 추가한다. 위 feed 명령의 analysis.json에서 css.rules를 읽을 수 있다. `spinon analyze --project packages/cli/examples/flex --platform android --out flex-report --json`은 Flex 예제의 규칙과 선언을 출력한다. 일반 앱, graph와 CSS가 빈 문서에는 css가 없다.

- css.parser는 lightningcss@1.33.0이다. sourceSha256은 HTML에 넣은 UTF-8 CSS의 해시다. 한 빌드 안에서만 쓰는 rules의 id는 배열 인덱스이고 parent는 바깥 규칙 id 또는 null이다. line과 column은 삽입한 CSS에서 1부터 센 규칙 위치다. 프레임워크가 먼저 조합한 CSS이면 원래 컴포넌트의 위치와 다를 수 있다.
- type으로 style·nested-declarations·layer-block·layer-statement·media·supports·property를 구분한다. selectors, layer 또는 layers, query와 condition은 해당 파서의 구문 트리다. property는 이름·구문·상속 여부·초깃값 유무를 기록한다. 나머지 규칙은 opaque로 남기고 안쪽을 펼치지 않는다.
- css.declarations는 변환한 선언 수다. 규칙별 declarations는 일반 선언, 중요 선언 순서로 묶고 각 묶음에서 중복과 순서를 유지한다. property는 정규화된 이름이며 important와 해당하는 prefixes를 별도로 기록한다. kind는 파서가 값의 형식을 읽은 typed, 사용자 속성 custom, 이름을 아는 토큰 값 unparsed, 기타 속성 unknown이다. display·정렬·길이·RGB·일부 Flex 값에는 해당하는 구조화된 값이 추가된다. references는 var의 이름과 대체값 유무를 토큰 순서로 보여 준다.
- status가 parsed이면 이 분석 형식으로 읽은 것이다. 파서 경고, opaque, unknown 또는 변수 참조 없는 unparsed가 있으면 partial이다. warnings에는 파서의 유형과 위치가 있다. 구문 분석에 실패하면 syntax, UTF-8 입력 128 KiB, 규칙 1,024개, 선언 4,096개, 규칙 중첩 32단계, 값 탐색 48단계, 경고 128개, 압축하지 않은 한 줄 JSON 512 KiB 한도 중 하나를 넘으면 limit이다. 두 경우 모두 규칙 일부를 반환하지 않으며 기존 파일 분석은 유지한다.
- 분석용 변환은 출력 앱 CSS를 고쳐 쓰거나 외부 CSS를 요청하지 않는다. 계산값, 변수 치환 여부와 지원 판정은 [Tailwind 생성물의 실제 화면](../internal/evidence/u01-generated-css-2026-12-28/README.md)처럼 별도 비교가 필요하다.

## 모바일 그래프 분석

2026-12-28부터 [graph 명령](cli.md#로컬-모듈-그래프)도 production 빌드 후 `analysis.json`을 쓴다. CLI 응답의 `data.analysis`는 이 파일의 상대 경로 문자열이다. 명령 예제의 graph-android 또는 graph-ios 디렉터리에서 같은 스키마의 보고서를 확인할 수 있다. analyze의 기존 출력은 그대로다.

- JS 파일 이름은 그래프 자원 ID다. 실제 바이트는 해당 자원의 objectId에서 `sha256:`을 뺀 이름으로 objects 아래에 저장한다. 소스맵 이름은 `maps/<JS 파일명>.map`이다. 논리 파일별 합계에는 매니페스트, 분석 JSON과 네이티브 바이너리가 들어가지 않는다.
- bundleMs는 모듈 컴파일 시작부터 참조 확인과 그래프 구성까지, writeMs는 객체와 맵, 매니페스트 저장까지다. 분석 JSON 생성과 기록 시간은 제외한다. 분석 자료 저장에 실패하면 기존 그래프 파일이 남을 수 있으므로 명령의 성공 여부를 확인한다.
- [빌드 구현](../../packages/cli/src/graph.mjs)과 [실제 파일 대조](../internal/evidence/x20-chunk-analysis-2026-12-28/README.md)에서 Vite·Rspack과 두 모바일 대상을 확인했다. graph --embed의 [PNG](../internal/0125-graph-png.md)는 자원 ID를 파일 이름으로 쓰며 image 합계에 원본 바이트를 센다. 여러 경로가 같은 객체를 공유해도 경로별로 집계한다. 별도 CSS와 TTF도 각각 stylesheet, font에 집계한다. 보고서와 소스맵은 실행 자원에 포함하지 않는다.

## 웹 청크와 별도 글꼴

[청크 명령](cli.md#문서-앱의-글꼴)의 웹 build --chunks와 모바일 graph --embed는 같은 형식 1의 analysis.json을 출력한다. [분석 예제](../internal/evidence/x01-font-2026-12-28/README.md)는 두 번들러의 디스크 파일과 직접 대조했다.

- 웹은 실제 JS, 맵, HTML과 별도로 출력한 CSS 및 TTF를 센다. 글꼴과 [하위 스타일](../internal/0134-style-import.md)이 없는 기존 프로젝트에서는 HTML 안의 CSS와 각 ESM 청크 안의 PNG를 embedded에 기록한다. 별도 CSS가 있으면 embedded에는 PNG만 기록한다. owner는 해당 청크의 실제 이름 또는 index.html이다.
- 모바일은 각 [스타일과 글꼴](../internal/0132-graph-fonts.md)의 그래프 ID로 이름을 기록한다. 종류별 합계는 모바일에서 글꼴 선언을 변환한 뒤의 CSS 바이트와 Base64 포장 전 TTF 바이트를 사용한다.
- 웹 bundleMs는 컴파일·참조 검증과 HTML 준비, writeMs는 출력 목록 준비와 report.json까지의 쓰기를 포함한다. 분석 보고서 자체와 네이티브 컴파일은 양쪽 모두 측정에서 제외한다. 호스트 빌드 시간만으로 앱 실행 속도를 비교할 수 없다.
