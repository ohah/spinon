# 0116 · 문서 앱의 React Fast Refresh

**내부 계약** `0.1.0-draft` · X07·X11 · 첫 공식 지원 버전 미정

[CLI 사용 예제](../api/cli.md#문서-앱의-react-fast-refresh) · [사전 판정](../../plan/x11-react-refresh.md) · [기기와 브라우저 대조](evidence/x11-react-refresh-2026-12-28/README.md)

## 대상과 수명

[개발 컴파일러](../../packages/cli/src/refresh.mjs)는 dev의 문서 앱에만 적용된다. App.jsx의 유일한 선언은 기본 내보내기인 동기 함수 App이다. React에서 이름 그대로 가져온 useState·useReducer·useRef·useMemo·useCallback·useEffect·useLayoutEffect와 상대 경로 PNG의 기본 가져오기를 허용한다. 훅은 함수 본문의 직접 호출 또는 변수 초기화에서만 사용한다. 호출 순서, 변수 패턴, useState·useRef의 첫 인자와 useReducer의 두 번째 인자 소스로 호환 여부를 비교한다. 정적 검사는 조건부 실행이나 임의 JS 부작용에 대한 일반 보증을 제공하지 않는다.

1. [번들러](../../packages/cli/src/bundle.mjs)는 렌더러와 [등록 코드](../../packages/cli/src/refresh/runtime.mjs)를 세션에서 한 번 빌드한다. React 19.2.8과 react-refresh 0.18.0을 사용한다. 모바일 [React 어댑터](../../packages/react/src/document.mjs)는 개발용 문서 루트가 요청한 경우에만 렌더러를 훅에 연결한다.
2. 앱 모듈은 같은 React와 JSX 런타임을 재사용한다. 첫 실행에는 초기화와 앱을 함께 제공한다. JS 교체 때는 앱 부분만 제공하고 원본 소스맵과 같은 행을 유지한다. 빌드 도중 읽은 App.jsx와 실제 변환 입력이 다르면 일반 번들을 선택한다. 빌드·분석·OTA 그래프는 교체 경로를 사용하지 않는다.
3. [변경 처리](../../packages/cli/src/dev.mjs)는 이전과 새 모듈의 훅 구성이 같고 CSS가 유지되며 실행 오류가 없을 때 교체를 시도한다. React에 App을 재등록하고 performReactRefresh로 기존 트리를 갱신한다. 성공 시 상태와 DOM 또는 문서 루트를 재사용하고 이전 효과를 정리한다. 화면의 새 제출 전까지 이전 트리 조회를 무효화한다. CSS만 바뀌면 [스타일 교체](0114-style-reload.md)를 사용한다.
4. 빌드 오류는 기존 화면을 유지한다. 교체에 실패하거나 수락을 확인하지 못하면 새 셸과 JS로 앱을 다시 시작한다. 해당 페이지나 프로세스의 React 상태는 초기화된다. 재시작 후에도 실패하면 새 세대에 실행 오류를 보고한다. 세션 종료는 대기를 중단하고 개발 호스트를 정리한다.

## 웹

- 같은 문서에서 마지막으로 적용한 세대가 전체 재시작 기준보다 오래됐으면 전체 리로드한다. CSS 변경과 JS 변경이 연속되면 최신 CSS와 필요한 최신 모듈을 적용한다. 요청 당시의 세대와 서버의 세대가 다르면 과거 모듈을 반환하지 않는다.
- [웹 클라이언트](../../packages/cli/src/dev.mjs)는 동일 출처 스크립트로 교체 모듈을 읽는다. 3.5초 이내에 버전이 한 번 증가하고 적용 중 오류가 없어야 수락한다. 코드 평가 중의 예외는 교체 실패로 처리한다. 이후 이벤트 처리기와 새 앱의 실행 오류는 [진단](../../packages/cli/src/runtime.mjs)에 전달한다. 다른 탭도 각각 적용하므로 세대 하나에 여러 응답이 있을 수 있다.

## Android와 iOS

- [전송기](../../packages/cli/src/native.mjs)는 앱 전용 trace.txt.js에 SPJ1, 프로세스 번호, 요청 번호, 본문 바이트 수, 본문을 원자적으로 전달한다. 정수 셋은 빅 엔디언 부호 없는 32비트다. PID와 번호는 양수이며 요청 번호는 CSS와 공유한다. 앱 본문은 NUL 없는 UTF-8로 1~8,388,608바이트다.
- [판독기](../../packages/cli/native/document_preview.h)는 앱이 활성화됐을 때 렌더 큐에서만 읽는다. PID·종류가 다르거나 이전 번호, 잘림, 추가 바이트와 NUL이면 적용하지 않는다. [호스트](../../packages/cli/native/app.h)는 현 V8 세션에서 모듈을 실행하고 뷰포트 동기화와 GPU 제출을 다시 수행한다. 호출 동안 버퍼를 유지한다. 파일 조회와 평가에는 개발용 빌드 조건이 필요하다.
- 같은 PID와 요청 번호의 refresh submitted 기록만 인정한다. 실패 응답, 파일 전송 오류 또는 3.5초 내 응답이 없으면 [전체 재시작](0111-mobile-document-preview.md)을 실행한다. 플랫폼 명령 자체의 대기 시간은 별도다. 기기 연결도 끊어졌다면 명령 오류로 반환한다. 제출 후 화면과 보조 기술 트리는 별도로 확인한다.
