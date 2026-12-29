# 스피논 로컬 개발 MCP

**제안 0.1.0-draft** · 첫 공식 지원 버전 미정 · 저장소 전용

[개발 CLI](cli.md)와 같은 Node 24 환경에서 공식 TypeScript SDK 1.29.0, Zod 4.4.3과 stdio를 쓴다. 검증한 프로토콜 버전은 2025-11-25다. SDK가 협상하는 다른 버전의 호환성은 미검증이다. 서버 이름은 spinon, 버전은 0.1.0이다. 첫 계약으로 이전 절차는 없다.

## 연결

저장소에서 `bun install --frozen-lockfile` 후 `bun run spinon create my-counter`, `bun run spinon dev --project my-counter --platform web`로 개발 세션을 연다. MCP 클라이언트에서 같은 계정으로 다음 프로세스를 시작한다. 상대 경로의 기준은 저장소 루트다.

```json
{"command":"node","args":["packages/cli/src/mcp.mjs","my-counter"]}
```

서버에는 프로젝트 디렉터리 한 개를 지정한다. CLI와 TMPDIR, PATH, SDK·V8 경로, 별도 시뮬레이터 집합을 쓰면 SPINON_SIM_DEVICE_SET도 맞춘다. 표준 출력을 프로토콜에만 쓴다. 시작 인자 오류는 2, 프로젝트 오류는 3으로 종료한다. 표준 입력을 닫으면 종료한다. TCP·HTTP 리스너, 앱 설치·실행, 임의 셸·JS 실행, 소스 파일 읽기 도구는 없다.

## 리소스와 도구

`spinon://local/` 아래에서 다음 네 JSON 리소스를 읽는다.

| 경로 | 내용 |
| --- | --- |
| project | 설정 버전 1, App.jsx, 플랫폼 목록, 설정에 따라 numeric-button 또는 [document](cli.md#react-문서-빌드) 호스트 |
| devices | 웹 local, Android 에뮬레이터, iOS 시뮬레이터 ID·상태 |
| sessions | 해당 프로젝트의 활성 세션과 세대·화면 순번 |
| builds | 활성 세션별 최근 20회 [번들러](cli.md#번들러-선택)와 JS 처리 시간·JS 크기·해시 |

- `list_sessions`, `list_devices`, `get_diagnostics`는 선택 인자 platform으로 web, android, ios를 받는다. 기기와 설치 상태는 로컬 컴퓨터 기준이다.
- `inspect_tree`, `inspect_node`, `inspect_selected`, `get_logs`, `get_profile`은 session이 필수다. platform·device를 추가하면 모두 일치해야 한다. 트리와 노드 조회에는 revision도 필요하다. node와 revision은 양의 정수 문자열, session은 소문자 16진 24자리다.
- 2026-12-29 추가. `inspect_node`, `inspect_selected`에 선택 인자 `styles: true`를 전달하면 [단일 요소의 CSS 값](../internal/0113-document-inspect.md#요소별-css-값)을 nodes 배열의 resolvedStyle에서 읽을 수 있다. false와 생략은 기존 출력이다. 문자열과 inspect_tree에 넣은 styles는 인자 검사에서 거부한다. 웹·Android·iOS의 개발 세션에서 [CLI와 같은 추가 CSS 값](../internal/0113-document-inspect.md#키워드와-글꼴-굵기)을 읽는다. 예를 들어 styles가 true이면 resolvedStyle에 "font-style": "italic"이 포함될 수 있다. 구형 앱과 용량 초과로 생략된 값은 키가 없다.
- `inspect_selected`에는 session과 revision을 전달한다. [개발 화면 선택](../internal/0117-source-locations.md#화면-선택)에서 사용자가 누른 요소 한 개를 읽는다. 선택된 요소가 없으면 STALE이다. [화면 조건](../internal/0117-source-locations.md#화면-조건)이 꺼진 선언의 status는 inactive다. 선택 노드의 [텍스트 상속](../internal/0117-source-locations.md#텍스트-상속)은 같은 revision에 있는 조상 번호와 선언 위치를 사용한다. [선택한 요소의 CSS 선언](../internal/0117-source-locations.md#선택한-요소의-css-선언)의 적용 결과는 해당 요소의 declarations에 있다.
- [문서 앱의 트리](../internal/0113-document-inspect.md)도 같은 두 도구로 조회한다. inspect_tree가 반환한 nodes에서 node 번호를 골라 문자열로 전달한다. 입력 내용은 포함하지 않는다. 요소의 [computed와 boxModel](../internal/0117-source-locations.md#스타일과-상자)은 CLI와 단위·생략 조건이 같다. 2026-12-28부터 확인한 JSX·TSX 시작 태그와 [React 호출](../internal/evidence/x19-calls-2026-12-28/README.md)에는 CLI와 같은 [location](../internal/0117-source-locations.md)이 있다.
- 모바일의 `inspect_tree`와 `inspect_node`는 [접근성 정보](../internal/0113-document-inspect.md#모바일-접근성-정보)를 CLI와 같은 형태로 제공한다. 원문이나 탐색 순서를 내보내지 않으며 document-frame 로그에서도 노드 상세를 생략한다.
- 2026-12-30 추가. 모바일 개발 앱의 `inspect_tree`와 `inspect_node`는 [전체 노드·상자·이미지 수](../internal/0113-document-inspect.md#제출-장면의-크기)를 `data.sceneSize`에 담을 수 있다. [같은 보고를 CLI로 조회한 값](../internal/evidence/e05-tap-window-2026-12-30/README.md)과 같고 `get_logs`에는 이 필드가 없다.
- 모바일 개발 앱의 `inspect_tree`, `inspect_node`, `get_logs`의 document-frame은 같은 보고에서 동일한 [sceneKey](../internal/0113-document-inspect.md#제출-장면의-변경-번호)를 제공한다. 웹과 이전 보고는 생략한다. [조회와 종료 검사](../internal/evidence/s08-async-2026-12-28/README.md)에서 이전 revision 및 닫힌 세션의 STALE 응답을 비교했다.
- 예를 들어 `list_sessions`의 세션과 화면 순번을 `inspect_node`에 `{"session":"1234567890abcdef12345678","revision":"2","node":"1"}` 형태로 전달한다. 리로드 뒤 같은 노드 번호도 새 revision으로 조회한다. `get_logs`의 limit은 1~100의 정수로 기본 30이다. 성능 자료는 JS 빌드에 한정한다.
- 도구의 structuredContent와 text의 JSON은 [CLI 결과](cli.md#기계-판독-계약)와 같다. 리소스는 contents의 text를 읽는다. 실행 실패는 ok가 false이며 도구에는 isError도 붙는다. 다른 프로젝트, 지난 화면, 종료된 세션, 없는 노드에는 STALE을 반환한다. 형식 오류·추가 인자는 SDK의 도구 오류로, 미등록 리소스는 프로토콜 오류로 거부한다.

같은 사용자 계정의 프로세스와 로컬 임시 디렉터리를 신뢰한다. 정규화한 프로젝트 경로의 해시로 세션을 선택하며 프로젝트 경로와 앱 소스, 원본 콘솔, 캡처 파일은 전송하지 않는다. 개발 프로세스가 게시한 세션만 읽는다. 웹은 DOM 버튼, 모바일은 OS 캡처 확인을 통과한 숫자 버튼이 범위다. 실기기·상태 유지 HMR·일반 UI 트리·GPU 성능과 공개 원격 접근은 미지원이다.

[구현과 실행 근거](../internal/evidence/x15-local-mcp-2026-12-28/README.md)
