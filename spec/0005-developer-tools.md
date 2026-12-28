# 0005 · 개발 도구

**상태:** 제안 · **명세 버전:** `0.1.0-draft`

## CLI

첫 수직 구현에는 `create`, `dev`, `build`, `doctor` 명령으로 같은 앱을 웹·Android·iOS에서 반복 실행하는 경로가 필요하다. 이후 `devices`, `logs`, `inspect`, `profile`을 추가한다. 명령은 대상 기기·앱 세션·오류 원인을 구분하고, 기계 판독 출력은 버전 있는 스키마로 제공한다.

## 리로드와 HMR

첫 앱은 저장 후 **전체 리로드**와 원본 위치가 있는 오류 표시를 지원해야 한다. 웹에서는 [문서 프로젝트의 개발 서버](api/cli.md#문서-앱의-웹-개발)가 빌드·스타일·실행 오류를 브라우저에 표시한다. [모바일 문서 앱](internal/0115-mobile-errors.md)은 첫 장면 제출이 실패해도 네이티브 뷰로 오류를 표시한다. [개발 CLI](api/cli.md#개발-중-콘솔과-예외)는 숫자 버튼 앱의 콘솔 호출과 오류를 빌드 세대별 원본 위치에 연결한다. 문서 프로젝트에서 [스타일 변경](internal/0114-style-reload.md)은 상태를 유지한다. App과 정적으로 연결된 JSX·TSX 컴포넌트의 [React Fast Refresh](internal/0116-react-refresh.md)를 웹과 모바일 문서 앱에 연결했다. [dev --chunks](api/plugins.md#개발-서버)는 새 그래프로 전체 재시작한다. 기존 단일 번들의 모바일 개발 연결은 JS 묶음을 새로 평가하고 [로컬 모듈의 수락·정리](api/cli.md#js-모듈-수락과-정리), 스타일과 PNG 갱신을 처리한다. React Fast Refresh의 상태 보존은 HMR과 별도 계약이며 Vue·Svelte도 각자의 상태 보존 조건을 검증한다. 교체 실패 시 전체 리로드의 오류와 상태 손실을 알린다. [Vue와 Svelte의 Vite 개발 앱](api/cli.md#vue와-svelte-프로젝트)도 컴포넌트를 고치면 전체 리로드한다.

## 디버깅

V8 Inspector 연결은 JavaScript 중단점·스택·콘솔·프로파일링을 위한 개발 경로다. S03.2의 제한 모바일 DOM façade 내부 시제품은 브라우저 전체 CDP나 DevTools DOM Elements 지원을 제공하지 않는다. 스피논 노드 ID, 계산된 스타일, 레이아웃, 접근성 의미와 프레임 시간은 별도 UI 조사 인터페이스에 노출한다. Inspector와 UI 조사 연결은 개발 빌드에서만 활성화한다.

[모바일 문서 앱의 V8 Inspector](api/cli.md#모바일-v8-inspector)는 단일 번들의 첫 화면 제출 뒤 Chrome DevTools에 연결한다. 개발 앱의 JS 실행 권한이 있는 연결 주소는 해당 CLI의 출력으로만 제공한다.

## 후속 개발 호스트와 분석

[첫 구현](api/preview.md)은 CLI에 입력한 개발 URL을 통해 React 단일 번들을 연다. [두 번들러와 두 모바일 환경](internal/evidence/x18-preview-2026-12-28/README.md)에서 같은 바이너리를 다시 사용했다.

개발용 미리보기 앱은 Android·iOS의 사전 빌드된 호스트로, QR 코드나 URL에서 개발 번들을 연다. 초기에는 S06의 단일 번들 개발 매니페스트로 런타임·호스트 ABI·네이티브 API 버전을 확인하고, X01 이후에 청크 참조를 확장한다. D02의 서명된 릴리스 매니페스트는 개발용 호스트의 선행 조건이 아니다. 리로드·오류 화면을 제공하며 네이티브 코드 변경에는 호스트 재빌드가 필요하다. HMR과 릴리스 OTA는 각각 별도 계약이다.

[개발 문서 트리](internal/0113-document-inspect.md)는 웹과 두 모바일의 최근 구조, 역할과 영역을 CLI와 MCP로 제공한다. 모바일에서는 [접근성 컨트롤의 역할과 상태](internal/0113-document-inspect.md#모바일-접근성-정보)를 앱이 제출한 장면에 연결한다.

UI 조사 도구는 [원본 JSX·TSX 시작 태그](internal/0117-source-locations.md)와 화면 노드를 연결한다. 선택한 요소의 [계산값과 박스 모델](internal/0117-source-locations.md#스타일과-상자), [일부 CSS 선언의 우선순위](internal/0117-source-locations.md#선택한-요소의-css-선언)를 표시한다. [빌드 분석 도구](api/analysis.md)는 Vite·Rspack의 JS 청크·CSS·에셋 크기 및 빌드 단계 시간을 버전 있는 출력 형식으로 제공한다. UI 조사는 개발 빌드에만 연결한다. 분석은 개발용 단일 번들 및 [프로덕션 청크의 별도 보고서](api/analysis.md#웹-청크와-별도-글꼴)로 제공한다.

## MCP

[로컬 MCP](api/mcp.md)의 `stdio` 서버가 CLI·개발 서비스와 같은 진단 모델을 읽기 가능한 resource/tool로 제공한다. 첫 범위는 프로젝트·기기 상태, 로그, UI 트리, 성능 스냅샷이다. 공개 미리보기 서버와 연결하지 않는다. 쓰기 작업, 원격 MCP, 임의 JS 평가·셸 실행은 별도 설계와 명시적 범위가 필요하다.

참고: [개발 경험](https://github.com/ohah/spinon/blob/e8ad710712ceb7244afabb55aa7bf24db4aa6952/docs/plans/developer-experience.md), [CLI·MCP 설계](https://github.com/ohah/spinon/blob/e8ad710712ceb7244afabb55aa7bf24db4aa6952/docs/cli-mcp.md).
