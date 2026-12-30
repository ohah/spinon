# 0132 · 문서 그래프의 TrueType 글꼴

**0.1.0-draft** · X01·X20·C16 · [사전 비교](../../plan/x01-graph-fonts.md) · [사용 예](../api/cli.md#문서-앱의-글꼴) · [실행 자료](evidence/x01-font-2026-12-28/README.md)

## 입력과 출력

- React 문서 앱의 프로덕션 청크를 대상으로 한다. [추출기](../../packages/cli/src/graph-font.mjs)는 최상위 @font-face 한 개에 font-family와 src만 하나씩 허용한다. 이름은 영문자로 시작하고 영문자·숫자와 단일 내부 공백으로 된 1~64자다. 계열명은 따옴표로 묶는다. [상대 주소](0134-style-import.md#그림과-글꼴의-상대-주소)의 파일명에는 ASCII 영문 대소문자·숫자·밑줄·하이픈과 확장자 .ttf를 쓴다. `src: url(assets/fonts/face.ttf)`와 `src: URL( "./assets/fonts/face.ttf" ) format("truetype")`은 같은 파일을 지정한다. url과 format은 ASCII 대소문자를 구분하지 않는다. 주소와 truetype에는 작은따옴표 또는 큰따옴표를 쓰거나 둘 다 생략한다. 두 함수 사이에는 CSS 공백이 필요하다. 함수 안쪽의 앞뒤 공백은 생략할 수 있다. [로컬 CSS 가져오기](0134-style-import.md)를 사용하면 선언을 루트 또는 가져온 파일 한 곳에 넣는다. [다른 폴더의 글꼴](0134-style-import.md#하위-폴더의-스타일)은 선언한 파일의 위치를 기준으로 찾는다. 이스케이프된 규칙 이름은 지원하지 않는다.
- 심볼릭 링크를 따라가지 않고 프로젝트 안의 1 MiB 이하 일반 파일을 연다. TTF 헤더, 표 범위, 필수 표, Windows 유니코드 계열명 기록 1 또는 16 중 일치하는 이름을 검사한다. 모든 글리프의 유효성이나 배포 권한을 판정하지 않는다. 신뢰한 프로젝트의 재배포 가능한 글꼴만 사용한다.
- 웹은 입력의 CSS와 TTF를 별도 파일로 저장한다. 모바일은 @font-face를 주소 주석으로 바꾼 뒤 [스타일](0131-graph-css.md)에 저장한다. PostCSS 직렬화 결과가 1 MiB를 넘으면 거절한다. 주소는 spinon:///fonts/ 뒤에 이름의 ASCII 바이트를 소문자 16진수로 이어 쓰고 .ttf를 붙인다. 폰트 객체의 원본 바이트는 이름과 별도로 해시한다. 자원 종류는 font, MIME은 font/ttf다.
- [그래프](../../packages/cli/src/graph.mjs)는 형식 1에서 선언한 스타일 파일의 마지막에 asset-url 참조 한 개를 쓴다. App.css에만 선언했다면 app.css가 해당 파일이다. [지연 스타일만 있는 경우](evidence/c02-asset-paths-2026-12-30/README.md)에는 app.css를 만들지 않는다. 선언한 파일의 잘못된 주소나 형식 힌트는 BUILD(6)로 거절하고 src 값의 원본 행·열을 알린다. 읽기 또는 내용 검사 실패 시 asset에 상대 주소도 담는다. [내장 호스트](../../crates/spinon-ffi/src/runtime_gpu/ffi/embedded.rs)가 참조 대상, 수와 종류를 확인한다. 다른 청크에서 글꼴을 직접 참조할 수 없다. PNG와 마찬가지로 컨테이너에서는 Base64로 표현하며 전체 8 MiB 제한을 적용한다.

## 실행과 한계

[모듈 등록](../../crates/spinon-runtime/src/session/modules.rs) 전에 예약 주소와 종류, MIME, TTF 크기와 시스템 글꼴을 끈 상태에서의 실제 등록을 검사한다. 유효하지 않으면 JS를 실행하지 않는다. 앱 시작이 실패하면 해당 호스트를 폐기한다. 성공한 그래프의 바이트를 한 세션에 고정하고 문서 작업 스레드가 새 [텍스트 엔진](../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render.rs)에 등록한다. URL에 대한 네트워크 요청이나 OS 전역 글꼴 설치는 없다.

글꼴 파일을 지정하지 않고 CSS의 이름 목록을 모두 찾지 못할 때 [시스템 검색을 켠 레이아웃](../../crates/spinon-text-layout/src/engine/intrinsic.rs)은 해당 문단·인라인의 조판에 sans-serif를 사용한다. CSS 계산값은 유지한다. 고정 레지스트리의 누락은 여전히 오류다. 등록 파일 손상과 비어 있거나 잘못된 목록에는 이 대체 규칙을 적용하지 않는다.

일반 개발 서버, 단일 번들, 글꼴 별칭, 여러 굵기 선택, 글꼴별 문자 범위, WOFF와 TTC, 비동기 로드 API, 실기기와 운영 OTA 설치본은 검증 범위 밖이다. 화면 읽기용 노드와 텍스트는 그대로다. 줄바꿈과 프레임은 글꼴에 따라 달라질 수 있다.
