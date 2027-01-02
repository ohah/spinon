# 0001 · 범위와 적합성

**상태:** 제안 · **명세 버전:** `0.1.0-draft`

## 제품 경계

스피논은 같은 앱 작성 소스를 웹 DOM과 모바일 GPU UI 경로로 빌드하는 프레임워크다. 모바일은 브라우저 문서·DOM 전체·Web API 전체를 구현하지 않는다. 대신 Rust UI 트리에 연결하는 제한된 DOM API façade를 제안하며, 후보와 미정 계약은 [모바일 DOM 호환 명세](0007-dom-compatibility.md)에 둔다. Android와 iOS의 일반 UI 노드는 각각의 플랫폼 뷰와 1:1로 대응하지 않는다. WebView는 명시적인 별도 컴포넌트다.

React, Vue, Svelte는 서로 다른 작성 문법과 상태 관리 방식을 가진다. 스피논의 공통 계약은 태그 의미, 지원 CSS, 이벤트, 호스트 명령이다. 첫 적합성 대상은 React·Vite·단일 모바일 번들이다. 다른 프레임워크와 번들러는 각각 별도 적합성 대상이다.

## 지원 표기

**목표 범위**와 **현재 적합성 상태**는 별도 열로 기록한다. 구현 전에 정하는 첫 수직 구현의 포함·제외·미정 범위는 제품의 `지원` 판정이 아니다. 아래 표기는 구현 결과를 판정할 때 사용한다.

| 표기 | 의미 |
| --- | --- |
| `지원` | 지정 버전·플랫폼에서 적합성 시나리오와 실기기 또는 브라우저 증거가 있다. |
| `제안` | 문서가 목표 동작을 기술하는 단계다. 현재 적합성 판정이 아니다. |
| `미검증` | 목표 범위는 정했지만 해당 버전의 구현·진단 결과를 아직 확인하지 않았다. |
| `차이` | 같은 API 이름이나 문법을 쓰되 웹과 다른 관찰 결과가 검증됐다. |
| `미지원` | 해당 버전에서 제공하지 않으며, 빌드 또는 개발 실행에서 위치·항목을 식별할 수 있게 진단한 근거가 있다. |
| `미정` | 계약 자체가 결정되지 않아 지원을 주장할 수 없다. |

일부 CSS 선언이나 이벤트를 조용히 무시한 화면을 `지원`으로 표시해서는 안 된다. 지원표에는 최소한 플랫폼, 프레임워크 어댑터, 엔진·번들 형식 버전, 입력, 기대 결과, 오류, 접근성 결과를 기록한다.

첫 범위 표를 작성할 때는 기능마다 `첫 수직 구현 목표: 포함/제외/미정`과 `현재 적합성: 미검증/지원/차이/미지원/미정`을 분리한다. 제외하기로 결정했어도 진단이 구현되지 않았다면 현재 상태는 `미검증`으로 남기고, 근거 없는 `미지원` 판정을 붙이지 않는다.

## 구현 전 비교 모델

X16 [숫자 제약 세션 재검사](../plan/x16-number-validity.md)는 범위와 간격 판정, 오류 이벤트, 선택자, 실행 회차와 입력 파일을 대조한다.

X16 [숫자 입력 세션 재검사](../plan/x16-number-value.md)는 숫자 문자열과 변환 예외, 종류 변경과 복제 결과, 플랫폼별 실행 기록을 대조한다.

X16 [입력 종류 전환 세션 재검사](../plan/x16-input-modes.md)는 편집값을 속성으로 옮길 때의 관찰, 복제, 예외 및 플랫폼별 실행 기록을 대조한다.

X16 [이메일 입력의 세션 재검사](../plan/x16-email-validity.md)는 주소와 목록의 형식 오류, 속성 대입과 복제, 이벤트 관찰값 및 모바일 실행 기록을 대조한다.

X16 [주소 입력의 세션 재검사](../plan/x16-url-validity.md)는 형식 오류, 복제, 이벤트 관찰값을 비교 코드와 연결하고 양쪽 모바일의 실행 기록을 대조한다.

D03 [파일과 그래프 출력의 중단](../plan/d03-publish-output.md)은 공간 부족과 이름 충돌에서 다른 작업의 결과 보존과 재시도를 확인한다. [저장 단계 대조](internal/evidence/d03-publish-output-2027-01-01/README.md)

D03 [헤더에서 거부한 전송의 종료](../plan/d03-download-entry.md)는 실제 검증기가 응답 종료 전에 거부한 후보에서 연결과 임시 폴더 정리를 확인한다. [분할 전송과 길이를 선언한 입력](internal/evidence/d03-download-entry-2027-01-01/README.md)

D02·D04 [서명된 후보와 앱 진입점](../plan/d04-release-entry.md)은 매니페스트에서 구분되는 후보 오류를 새 객체의 첫 바이트 전에 판정하는지 확인한다. [설치·추출과 C 콜백 대조](internal/evidence/d04-release-entry-2027-01-01/README.md)

X16 [복사한 수집 기록](../plan/x16-copied-collectors.md)은 보관 위치가 달라져도 원본 지문과 실제 관찰을 대조한다.

D06 [이미지 비율 비교 종료](../plan/d06-image-ratio-close.md)는 첫 열기가 실패하거나 관찰이 중단될 때에도 전용 Chrome의 종료를 확인한다. [대역과 실제 Chrome 결과](internal/evidence/d06-image-ratio-close-2027-01-01/README.md)

D06 [종료 회귀 검사](../plan/d06-browser-regression.md)는 개발 검사 전용 세션의 중단 경로를 브라우저 대역으로 검증한다.

D06 [CSS 규칙 검사 종료](../plan/d06-rules-close.md)는 웹 검사 전용 서버와 브라우저의 정상 종료 및 중단 시 정리를 확인한다.

D06 [빈 문서와 파일 선택 검사 종료](../plan/d06-mixed-picker-close.md)는 웹 관찰을 정상 완료하거나 중단할 때 다음 검사 전에 전용 Chrome이 닫혔는지 확인한다.

D06 [버튼 개발 서버 종료](../plan/d06-button-close.md)는 설정별 Chrome 분리와 중단 시 개발 서버·전용 세션의 정리를 접촉 결과와 함께 확인한다.

D06 [JS 호환성 검사 종료](../plan/d06-js-compat-close.md)는 원본 수집과 예제 실행 중 중단, 관찰 실패와 종료 실패, 모바일 단계 전의 전용 Chrome 세션 정리를 비교한다.

X16 [입력 종류별 선택의 세션 재검사](../plan/x16-input-kinds.md)는 Chrome의 선택 범위와 예외, URL 보정 및 복제 관찰값을 두 모바일 플랫폼에서 실행한 비교 코드와 대조한다.

X16 [한 줄 입력의 세션 재검사](../plan/x16-input-values.md)는 Chrome의 관찰 원문과 모바일 비교 스크립트, 실행한 회차와 플랫폼이 빠짐없이 연결되는지 확인한다.

D06 [Vue와 Svelte의 웹 비교](../plan/d06-renderer-close.md)는 모드별 웹 결과와 세션 종료 순서, 중단과 종료 실패 시 모바일 명령의 시작 여부를 대조한다.

D06 [로컬 앱과 브라우저 API 조사](../plan/d06-local-web-close.md)는 화면 복귀·링크 진입과 보안 문서의 열기 및 조회를 중단할 때에도 전용 Chrome 세션을 닫고 종료를 확인하는지 대조한다.

C20·U06 [숫자 입력의 범위와 간격](../plan/c20-number-validity.md)은 속성과 현재 값이 바뀔 때 검사 대상, 범위와 간격 오류, CSS 상태와 invalid 이벤트를 비교한다.

U06 [숫자 입력의 현재 값](../plan/u06-number-value.md)은 숫자 문자열, valueAsNumber와 초기값, 편집 뒤 종류 전환과 복제 상태를 Chrome과 모바일 V8에서 대조한다.

U06 [한 줄 입력의 종류와 선택 범위](../plan/u06-input-kinds.md)는 Chrome에서 종류별 선택과 범위 교체, 주소의 공백과 전환, 선택이 없는 종류의 오류를 확인하고 모바일 V8과 비교한다.

U06 [한 줄 입력의 현재 값과 초기값](../plan/u06-input-default-value.md)은 같은 값 대입과 범위 교체 뒤의 속성·선택·복제·검사 결과를 Chrome 159와 비교한다.

E05 [프레임 신호 집계](../plan/e05-frame-pressure.md)는 차단 중인 JS 작업자와 포화된 명령 대기열에서 직접 제출한 신호 수를 선택·교체·폐기·대기 수, 거절 수와 대조한다.

D06 [외부 링크 비교의 웹 종료](../plan/d06-external-close.md)는 등록한 외부 주소와 내부 이동을 비교할 때 웹 세션의 종료와 Android 포트 예약 순서를 검사한다. 화면 복귀 검사에서는 임시 탭을 닫고 이전 앱의 상태와 입력이 유지되는지 대조한다.

D06 [크기 관찰 기준의 브라우저 종료](../plan/d06-observer-close.md)는 배율별로 Chrome을 닫고 열기·조회·종료 중단 때도 해당 세션만 정리하는지 검사한다.

D06 [빈 문서의 브라우저 종료](../plan/d06-blank-browser.md)는 DOM 배율과 CSS 진단 기준을 수집하다 중단해도 진행 중인 명령이 끝난 뒤 전용 세션을 닫는지 확인한다.

U06·J10 [입력의 현재 값과 속성 사이 전환](../plan/u06-input-modes.md)은 문자 입력에서 버튼·숨김·체크박스·라디오·파일로 종류를 바꿀 때의 값과 속성, 다시 문자로 돌아온 뒤 초기값과 복제 결과를 비교한다.

C20·U06 [이메일 입력의 형식과 주소 목록](../plan/c20-email-validity.md)은 Chrome에서 단일 주소와 목록의 현재 값, 속성 순서에 따른 초기값과 복제, 형식 오류와 선택자, 검사 중 수정을 비교한다.

C20·U06 [URL 입력의 형식 오류](../plan/c20-url-validity.md)는 Chrome에서 주소 종류와 현재 값, 검사 대상 여부에 따른 형식 오류와 메시지, 동기 이벤트 및 선택자를 비교한다.

C20 [앱이 지정한 입력 오류](../plan/c20-custom-validity.md)는 기존 객체에서 읽는 검사 상태와 메시지, 검사 중 오류 해제와 형제 스타일, 문서의 문자열 보유량을 비교한다.

D06 [Chrome 155 CSS 수집 명령의 종료](../plan/d06-css-pinned-close.md)는 여섯 명령에서 버전 확인과 캡처 순서, 중단 뒤 전용 세션과 연결 정리를 대조한다.

D06 [CSS 비교 명령의 Chrome 종료](../plan/d06-css-capture-close.md)는 줄바꿈·글자 변환·스크롤·절대 위치·필터·잘림 경로 검사에서 신호와 실패 뒤 전용 세션 정리 및 기존 자료와의 일치를 대조한다.

D06 [CSS 예제 검사 종료](../plan/d06-css-browser.md)는 열기 중과 스타일 확인 뒤 종료 신호를 보냈을 때 해당 검사만의 브라우저와 서버가 정리되는지 확인한다.

E05 [프레임 신호 교체와 대기 순서](../plan/e05-frame-coalescing.md)는 일반 명령이 계속 들어올 때 프레임의 첫 대기 위치와 마지막 신호의 시간을 독립적으로 대조한다.

D06 [웹 예제 검사에서 여는 브라우저](../plan/d06-example-browsers.md)는 열기와 동작 도중의 종료 신호, 예외와 정상 종료 뒤 전용 세션의 회수를 대조한다. [실행 기록](internal/evidence/d06-example-browsers-2026-12-31/README.md)은 명령 기록기와 Chrome을 구분한다.

X16 [이벤트 처리기 기록 검사](../plan/x16-event-handlers.md)는 세 대상의 이름과 호출·취소, 두 플랫폼의 실행 순서와 회수 결과를 비교한다.

J12 [이벤트 처리기 프로퍼티](../plan/j12-event-handlers.md)는 HTML 요소·문서·전역에서 호출 순서와 값 변경, 취소 및 잘못된 수신자를 Chrome과 대조한다.

D06 [Android 기록 검사 실패 후 종료](../plan/d06-attach-exit.md)는 훼손한 기록을 거절할 때의 진단, 종료 값, 검사 프로세스의 종료 대기와 원본을 복원한 뒤의 재검사를 비교한다.

D06 [개발 서버 검사 중단](../plan/d06-dev-interrupt.md)은 두 개발 검사를 중단했을 때 검사 명령의 종료 신호와 개발 서버의 종료, 해당 실행에서 연 Chrome 세션의 정리를 확인한다.

X16 [HTML과 클릭의 세션 기록](../plan/x16-html-sessions.md)은 Chrome의 관찰값과 기기별 입력 순서, 변경 전후의 Node 검사 결과를 독립적으로 대조한다. 세션의 성공 출력으로 확인할 수 있는 범위를 명시한다.

S08·J12 [터치 중 링크 교체](../plan/s08-link-tap.md)는 접촉 시작과 손을 뗄 때의 요소, 링크 주소, 신뢰된 클릭과 앱 호출·브라우저 이동을 두 번들러와 세 어댑터에서 구분한다.

D06 [남은 전용 세션 재확인](../plan/d06-record-retry.md)은 첫 종료 응답과 실제 종료가 어긋난 경우에 세션 소유권과 재시도 횟수, 원래 오류를 대조한다.

D06 [입력 기준 수집기 종료](../plan/d06-input-close.md)는 필수 여부와 유효성을 기록하는 동안 종료 신호를 보내 세션의 수명과 결과 파일을 확인한다.

D06 [공통 웹 수집기 종료](../plan/d06-record-close.md)는 검사 종료와 신호로 중단된 경우에 해당 실행의 브라우저만 정리했는지 세션 목록과 서버 응답으로 확인한다.

D06 [모듈 교체 검사 종료](../plan/d06-hot-close.md)는 기록 저장에 실패해도 개발 서버와 전용 브라우저 세션을 정리하고 원래 실패를 확인할 수 있는지 검사한다.

D03 [발행기 응답의 UTF-8 원문](../plan/d03-publisher-utf8.md)은 같은 대체 문자로 보이는 정상 이름과 잘못된 바이트를 구별하고 빌드·로컬 실행·수신 단계의 거부와 정리를 대조한다.

D03 [URL 수신 명령 취소](../plan/d03-download-cancel.md)는 CLI에만 종료 신호를 보내고 수신기와 서버의 종료, 경로 공개와 정리, 다시 요청한 결과를 대조한다.

D03 [OTA 수신 중단](../plan/d03-download-stop.md)은 본문이나 검증 도구가 멈췄을 때 먼저 확인한 실패 원인, 중단 범위, 임시 폴더 정리와 같은 경로 재시도를 대조한다.

S11 [Android 문서 앱 표면 재연결 실패](../plan/s11-android-attach.md)는 렌더러 생성 거절과 연속된 표면 변경에서 프레임 요청, 보류한 결과와 버튼 상태를 다음 정상 연결까지 확인한다.

J12와 U06의 [한 줄 편집 이벤트](../plan/j12-editor-input.md)는 같은 앱의 DOM 전파와 편집 중인 값, 선택 요청 직후와 실제 다음 입력을 세 플랫폼에서 비교한다. 직접 만든 이벤트와 OS가 보낸 편집은 구분한다.

D02·D04 [미참조 파일을 삭제하기 전 재검사](../plan/d04-reclaim-check.md)는 기기와 발행 저장소에서 정리 목록을 작성한 뒤 파일 또는 상태가 바뀌면 삭제와 집계에 어떤 영향을 주는지 확인한다.

D04·D06 [설치 파일 동기화와 승인 만료](../plan/d04-install-commit.md)는 객체·그래프·상태 파일 교체 전에 기한을 넘기거나 프로세스가 종료될 때 기존 버전과 재시도 결과를 확인한다.

D04 [서명 앱의 설치 공간 제한](../plan/d04-staging-limit.md)은 같은 서명 파일을 새로 저장하거나 기존 파일을 재사용할 때 전송량, 쓰기 전 검사, 순번 유지와 복구를 대조한다.

J12·U06 [한 줄 입력의 포커스 이동](../plan/j12-editor-focus.md)은 입력 A와 B를 왕복해 이벤트의 순서, 전파, 상대와 현재 활성 입력, 같은 대상의 반복과 편집을 Chrome과 모바일에서 비교한다.

U06 [입력 방향과 편집기 응답](../plan/u06-direction.md)은 범위와 커서만 있는 선택을 나눠 요청 직후, 편집기 응답 뒤, 같은 요청 반복과 다음 글자 입력을 비교한다.

U06 [한 줄 입력의 선택 이벤트](../plan/u06-selection-events.md)는 같은 범위의 재요청, 연속 변경, 편집기의 위치 이동과 다음 입력을 구분한다. 이벤트의 대상·횟수와 전파, 비동기 실행 순서와 마지막 선택을 Chrome과 두 모바일에서 비교한다.

U06 [한 줄 입력의 선택 조회](../plan/u06-selection-read.md)는 Chrome의 선택 위치와 OS 편집기에서 실제로 교체한 부분을 비교한다. 글자를 바꾸지 않고 이동한 커서, 입력 콜백이 읽은 위치, 앱이 새로 요청한 범위를 구분한다. [X16](../plan/u06-selection-read.md#x16에-연결하기-전)은 같은 장면의 JS 표시와 두 편집기의 원본을 독립적으로 확인한다.

U06 [사용자 입력 길이 제한](../plan/u06-max-length.md)은 한 줄 입력의 편집 전 값과 선택, UTF-16 여유 길이, 실제 편집 뒤의 값·커서·앱 호출을 대조한다. 앱에서 쓴 값과 IME 조합 중인 문자열, 선택 교체와 여러 글자 삽입을 나누어 확인한다. 실제 클립보드 경로는 별도로 둔다.

J12·R01 [스크립트로 호출한 클릭](../plan/j12-script-click.md)은 신뢰 여부와 포인터 속성, 비활성 상태, 중첩 전파와 취소를 Chrome에 대조한다. 플랫폼이 승인한 입력과 앱 처리기는 별도로 확인한다.

R01·J10·J11 [링크 관계 목록과 본문](../plan/r01-link-relations.md)은 같은 링크의 relList와 classList가 독립적으로 변경되는지, text 대입이 자손에 미치는 영향과 문서 어댑터의 갱신을 검사한다.

R01·J10·J05 [링크와 이미지 주소](../plan/r01-link-address.md)는 분리된 HTML 문서의 주소 원문과 부분 변경을 Chrome과 대조한다. 기본 이동과 자원 요청은 판정을 분리한다.

R01·J10 [첫 HTML 요소의 속성](../plan/r01-html-attributes.md)은 속성 원문과 타입별 읽기, 변환 실패와 렌더러가 다시 쓴 값을 확인한다.

R01·J10 [첫 HTML 요소의 DOM 타입](../plan/r01-element-types.md)은 생성·복제·가져오기와 렌더러의 기존 노드가 반환하는 타입을 Chrome에서 관찰한 결과와 대조한다.

U06·J10 [입력 속성 읽기와 쓰기](../plan/u06-input-properties.md)는 HTML 요소의 상속 관계, 프로퍼티와 원래 속성 사이의 양방향 변환을 Chrome과 대조한다. 렌더러의 갱신은 같은 객체로 읽으며 DOM에서 권한 없이 덮어쓸 수 없어야 한다.

U06·J10 [한 줄 범위 교체](../plan/u06-range-text.md)는 Chrome의 UTF-16 값·선택 위치와 예외를 같은 입력에서 대조한다. Rust 문서에는 두 변경이 함께 반영되거나 모두 거부되어야 한다.

U06 [앱이 지정하는 한 줄 선택](../plan/u06-input-range.md)은 Chrome의 UTF-16 위치와 두 모바일 편집기가 다음 글자로 교체한 범위를 비교한다. 값 변경과 선택 요청의 순서, 조합 중 보류와 동일 요청의 반복을 구분한다. [X16 재검사](../plan/x16-input-range.md)는 호출 표시와 다음 편집 결과, 편집기에서 읽은 범위를 따로 대조한다.

X03 [Vue 모듈의 설치 위치와 번들 순서](../plan/x03-vue-module-order.md)는 런타임과 로더의 정렬 순서가 달라져도 같은 입력의 코드, 원본 맵과 진단이 일치하는지 확인한다.

J12 [내부 링크와 버튼의 앱 이벤트](../plan/j12-routed-click.md)는 Chrome과 모바일에서 문서 리스너의 취소·전파 중단이 프레임워크의 호출과 앱 라우터 이동에 미치는 영향을 비교한다. Svelte는 첫 문서 승인과 onMount에서의 링크 조회 순서, 승인 실패와 재마운트도 확인한다.

J10 [HTML 속성 이름과 조회](../plan/j10-html-attribute-names.md)는 Chrome 159의 문자별 쓰기·조회·삭제와 값 변환 순서를 기준으로 이름공간, 사용자 데이터, 복제와 렌더러 권한을 함께 비교한다. [X16 재검사](../plan/j10-html-attribute-names.md#x16에서-확인할-조건)는 변경 전 실패와 앱 입력을 훼손한 경우를 구별한다.

J10 [일반 요소의 이름과 생성 옵션](../plan/j10-element-names.md)은 유니코드와 ASCII 대소문자, 옵션의 변환 순서, 잘못된 이름을 같은 환경의 이름공간 생성과 비교한다.

J10 [HTML 이름공간의 생성과 조회](../plan/j10-create-element-ns.md)는 혼합 대소문자와 일반 생성, 태그·유형 검색, 부모 변경과 예외를 Chrome 및 모바일 앱에서 대조한다.

X02 [한글 폴더에서 지연 스타일을 소유한 모듈](../plan/x02-vite-panel-path.md)은 HFS+와 APFS에서 같은 소스 파일을 식별하고 내보낸 CSS와 지연 청크의 연결을 확인한다.

X07 [한글 프로젝트 이름과 파일시스템](../plan/x07-volume-paths.md)은 두 볼륨에서 개발 빌드의 소스 경로, 파일 감지와 충돌 직후 원본 보존을 대조한다.

E05 [화면 기록의 크기와 누른 위치](../plan/e05-tap-window.md)는 같은 버튼을 계속 누르는 동안 문서 전체 256·257노드와 버튼 이동에 따른 허용·거부, 이후 호출 수와 제출 원문을 대조한다.

E05 [렌더 단계의 탭 거절 사유](../plan/e05-tap-reasons.md)는 같은 위치의 버튼 교체, 같은 노드의 이름 변경과 폭 변경을 구분하고 UI 요청과 JS 접수, 장면 제출을 대조한다.

D03 [서명할 메타데이터의 바이트 수](../plan/d03-metadata-bytes.md)는 기준·후보 매니페스트와 JSON 이스케이프를 마친 서명 본문을 실제 Rust 로더의 한도와 대조한다.

S08 [표준 글꼴 대조](../plan/s08-font-default.md)는 고정 HTML의 계산값 중 어느 곳이 브라우저 설정에 따라 달라지는지 두 배율에서 검사한다.

S08 [웹 문서 앱의 터치 대상 보존](../plan/s08-button-taps.md)은 같은 버튼의 정상 입력과 접촉 도중 교체된 버튼의 호출을 구분하고 브라우저 기본 동작을 함께 기록한다.

U06 [읽기 전용 입력](../plan/u06-readonly.md)은 같은 입력란에서 선택·사용자 입력 차단·앱의 값 변경·다시 편집하기를 Chrome과 두 모바일 편집기에서 대조한다. X16은 같은 계획에 따라 편집기 원본과 검증 사본, 과거 기록의 출처와 잠금 전후 값을 별도로 확인한다.

U06 [제어 입력의 값과 선택](../plan/u06-selection.md)은 편집 도중 앱이 돌려준 값과 선택 범위, 조합 종료와 다음 입력을 Chrome 및 모바일 편집기에서 대조한다.

U06 [한 줄 입력의 조합 종료](../plan/u06-composition-end.md)는 OS 편집기에서 글자를 추가하지 않고 조합을 끝낸 경우와 직후 다시 입력한 경우를 나눠 앱 상태와 대조한다.

C21 [명시한 Grid 영역과 크기 기준](../plan/c21-grid-containers.md)은 배치 전 미정인 상자와 배치한 내용 크기 및 자손의 계산을 구별한다.

C21 [한쪽 선과 상대 범위](../plan/c21-grid-lines.md)는 고정 트랙 안에서 생략된 선, 음수 번호와 숫자 span이 가리키는 영역과 암시 트랙의 경계를 비교한다.

C21 [반복한 고정 트랙](../plan/c21-grid-repeat.md)은 정수 횟수 반복과 같은 칸을 나열한 경우의 선 번호, 간격과 상대 단위 크기를 대조한다.

C21 [고정 길이의 암시 트랙](../plan/c21-grid-auto-tracks.md)은 자동으로 정한 칸과 직접 지정한 영역에서 배치와 자손의 상대 단위를 대조한다.

J12 [크기 관찰 묶음의 변경](../plan/j12-resize-batches.md)은 앞선 콜백이 바꾼 다른 관찰자의 전달 대상과 재등록을 Chrome과 비교한다.

J12 [임계값 정밀도와 옵션 변환](../plan/j12-observer-options.md)은 10% 경계의 위아래에서 교차 알림이 발생하는 시점과 옵션 조회 순서를 대조한다.

D08 [기록 원본 연결](../plan/d08-archive-links.md)은 기록을 담은 커밋의 파일과 행 범위를 기본·버전별 문서에서 생성한 주소에 대조한다.

D08 [고지 원문 보관](../plan/d08-notice-snapshot.md)은 저장소의 다섯 원본과 초안 사이트가 제공하는 파일을 비교한다.

D08 [모바일 Rust 의존성](../plan/d08-rust-inventory.md)은 일반 앱과 서명 앱에서 선택한 패키지의 버전, 출처와 선언을 대상별로 대조한다.

D05 [두 그래프의 변경 검토](../plan/d05-ota-review.md)는 객체 전송량과 별도로 실행 경로·자원의 변경 전후와 잘못된 입력의 거부를 확인한다.

D01 [로컬 안내문과 플랫폼 WebView](../plan/d01-local-web.md)는 화면 삽입·변경·제거·복귀를 두 OS의 접근성 관찰과 화면 캡처, 별도 웹 프레임에 대조한다.

S11 [iOS의 지연된 접근성 동작](../plan/s11-accessibility-lifetime.md)은 터치와 구분한 시험 호출로 이전 객체의 수명과 새 버튼·링크 처리 횟수를 다시 확인한다.

X16 [조합 종료 재검사](../plan/x16-composition-end.md)는 변경 전과 수정 후의 편집 횟수와 화면 값, 기존 키보드 표시 자료를 함께 대조한다.

X16 [속성 조회와 제거 재검사](../plan/x16-attribute-namespace.md)는 내장 V8의 초기 실패 기록과 수정 후 두 번의 탭을 함께 확인한다.

X16 [키보드와 이름공간 재검사](../plan/x16-input-namespace.md)는 자료와 비교기 누락 시 성공 판정을 제거하고 독립 행을 계속 검사한다.

X16 [DOM 구조 복제와 CSSOM 묶음](../plan/x16-dom-style.md)은 12개 입력의 새 실행과 이전 판정의 재현 범위를 구분한다.

D06 [OTA 프로세스 종료](../plan/d06-ota-process.md)는 묶음 설치와 시험 실행 중 종료 위치에 따라 시작 출처·원문·최고 순번·중단 보고를 다시 연 저장소에서 대조한다.

D06 [전용 가상 기기 회귀](../plan/d06-mobile-regression.md)는 새 앱과 저장한 결과를 구분해 화면·입력·업데이트 복구와 장시간 실행 기록을 비교한다.

D03 [발행 전 전송량 검사](../plan/d03-publish-wire.md)는 실제 묶음보다 1바이트 작은 경우의 저장소 보존과 정확한 길이에서 재시도한 결과를 비교한다.

D03 [전송량과 재사용 크기](../plan/d03-transfer-sizes.md)는 실제 전송 파일과 두 그래프에서 읽은 원문 크기를 저장 전 결과에 대조한다.

D03 [수신 중단 시점의 크기](../plan/d03-download-size.md)는 HTTP 길이 선언과 실제로 확인한 본문 일부를 구분하고 중단과 재시도 결과를 대조한다.

J10 [이름공간을 구별하는 속성 조회와 제거](../plan/j10-attribute-namespace.md)는 HTML 속성의 정확한 철자와 빈 값, 인수 변환에 따른 변경을 Chrome과 비교한다.

J10 [이름공간 검색](../plan/j10-namespace.md)은 같은 HTML 태그에서 로컬 이름의 대소문자와 별표, 목록의 갱신과 순서를 Chrome과 대조한다.

J10 [접근성 속성의 읽기와 쓰기](../plan/j10-aria-reflection.md)는 Chrome에서 확인한 문자열 접근자와 속성 사이의 변경을 대조한다.

D06 [문서 예제의 V8 실행](../plan/d06-bootstrap-v8.md)은 시험 이름·검사 수·예외·파일별 전역 객체와 실패 종료를 대조한다.

D06 [문서 예제 시험 종료](../plan/d06-bootstrap-process.md)는 같은 시험 목록과 검사 수, 오류 전파, 프로세스 종료 상태를 함께 대조한다.

C20 [조건에 맞는 형제 중 순번](../plan/c20-filtered-position.md)은 Chrome과 같은 문서에서 조건 변경 전후의 순번, 스타일과 형제 배치, 선언의 명시도를 비교한다.

C20 [탭과 :active](../plan/c20-tap-state.md)는 승인된 단일 탭과 포인터 취소·비활성 버튼을 구분해 이벤트 도중의 조회와 별도 스타일 변경, 해제를 비교한다.

C20·U06 [한 줄 입력의 유효성](../plan/c20-validity.md)은 필수 입력에서 값이 비었을 때의 선택자, 같은 객체로 읽는 상태, invalid 이벤트와 처리 중 변경, 편집 뒤의 표시를 Chrome과 양쪽 모바일에서 비교한다.

C20 [필수 입력과 선택 입력](../plan/c20-required.md)은 required 속성을 지원하는 입력 종류와 단순히 속성이 있는 요소를 구분해 Chrome의 선택자 결과와 모바일 문서의 속성 변경, 형제 스타일을 대조한다.

C20 [편집 가능 여부와 안내 문구](../plan/c20-editor-eligibility.md)는 한 줄 입력의 값과 읽기 전용·비활성 속성을 바꾸며 편집 중 조회와 CSS 표시를 Chrome과 대조한다.

C20 [편집기 포커스 상태](../plan/c20-editor-state.md)는 두 입력 사이에 남는 공통 조상과 포커스가 문서에서 빠지는 경우를 구별해 이벤트 중 선택자 조회와 CSS 표시를 비교한다.

D06 [문서 호스트 회귀](../plan/d06-document-host.md)는 현재 Rust 코드의 활성 입력 조회를 직접 실행해 보관한 화면만으로 찾을 수 없는 실패와 빈 실행을 구분한다.

D06 [복구 뒤 표시한 내용](../plan/d06-recovery-screens.md)은 한도 거절·복구·중단·후속 갱신의 문구와 위치를 이전에 수집한 독립 화면과 대조한다. 다른 단계의 PNG로 지문까지 함께 바꾼 경우도 거절한다.

D06·D04 [OTA 전송·설치 한도 복구](../plan/d06-ota-recovery.md)는 앱 8개의 한도 거절·재시도·복구와 화면 192개를 대조한다. 새 수집의 설치물 검사와 기기 없는 보관 기록 재검사를 분리한다.

D06 [저장소 회귀 검사](../plan/d06-host-regression.md)는 자동 실행과 보관한 모바일 증거, 실제 기기에서의 검증을 구분한다.

X16 [자동 크기와 스크롤 창 비교](../plan/x16-dom-clips.md)는 27종 731행의 앱 162개와 직전 다섯 묶음의 대조를 분리한다.

X16 [이름 검색, 접근성 속성과 고정 Grid](../plan/x16-dom-grid.md)는 입력 41종과 과거 9개 묶음, 웹 접근성 이름 원문과 배율별 관측을 비교한다.

X16 [문서 안의 복사와 분리, 사용자 정의 이벤트, 표시 유형과 교차 임계값](../plan/x16-dom-observer-options.md)은 36종 954행과 여덟 묶음의 재검사, 누르는 도중 교체한 버튼의 기각과 iOS의 취소 및 중복 종료 기록을 대조한다.

X16 [세로축과 Grid, 크기 관찰 취소](../plan/x16-dom-observer-delivery.md)는 32종 856행과 기존 기록의 독립 재현을 대조한다.

X16 [삽입과 자손 검색을 포함한 비교](../plan/x16-dom-collections.md)는 29종 788행을 세 플랫폼에서 다시 실행한다.

X16 [속성과 지정 루트를 포함한 비교](../plan/x16-dom-attributes.md)는 22종 583행과 앱 132개의 입력 전후를 대조한다.

X16 [상자 계산과 관찰자의 앱 비교](../plan/x16-dom-observers.md)는 19종의 Chrome 입력과 두 번들러의 앱 114개를 대조한다.

X16 [일괄 편집과 상자 크기 조건 비교](../plan/x16-dom-containers.md)는 Chrome 입력 14종을 두 번들러의 앱 84개에서 비교한다.

J12 [특정 요소에 대한 교차 관찰](../plan/j12-observer-root.md)은 지정 루트, 중간 잘림과 화면 바깥, 경계 접촉 및 임계값을 대조한다.

J12 [내용 영역의 기기 픽셀 수](../plan/j12-device-pixels.md)는 CSS 크기와 모서리별 반올림, 관찰 기준별 변경 횟수를 Chrome과 비교한다.

R01 [이미지 크기와 원본 변경](../plan/r01-image-dimensions.md)은 분리된 요소의 정수 대입과 속성 반영, 자연 크기와 표시 크기, CSS 변경과 같은 노드의 PNG 교체·복원을 비교한다.

R01 [숨긴 이미지와 빈 상자](../plan/r01-image-boxes.md)는 장면에 그리지 않은 PNG라도 배치에 사용한 원본 치수와 내용 크기를 읽을 수 있는지 비교한다.

C29 [기준 상자 선언 유지](../plan/c29-group-fields.md#앱-비교에서-확인한-선언-손실)는 다른 속성을 대입할 때 컨테이너의 이름·종류와 단위를 보존하고 너비 조건을 다시 적용하는지 대조한다.

C29 [컨테이너 조건과 범위의 세부 조회](../plan/c29-group-fields.md)는 Chrome의 규칙별 이름·질의·선택자와 읽기 전용 속성, 목록의 수명과 컨테이너 너비 변경을 두 모바일에서 대조한다.

C29 [HTML style의 매체 조건](../plan/c29-element-media.md)은 속성 재대입과 시트 목록 편집의 차이, 분리 뒤 참조, 화면·인쇄와 너비 조건별 계산 너비를 Chrome과 두 모바일에서 대조한다.

C29 [생성 시트와 문서 적용](../plan/c29-constructed-sheets.md)은 Chrome의 동기·비동기 교체, 매체 조건, 목록의 중복·순서와 실패할 때 남는 상태, 문서 연결 전후의 너비를 두 모바일 환경에서 대조한다.

C29 [중첩 규칙과 그룹](../plan/c29-nested-rules.md)은 Chrome의 부모와 시트 연결, 상대 선택자, 중첩 선언, 삽입·삭제의 예외와 두 단계 아래의 규칙을 바꾼 후의 너비를 두 모바일 환경에서 대조한다.

C29 [스타일 규칙의 선언과 선택자](../plan/c29-rule-declaration.md)는 Chrome의 선언 목록, 이름공간과 규칙 수명, 우선순위 및 선택자 교체에 따른 앱의 너비를 두 모바일 환경에서 대조한다.

C29 [최상위 규칙 편집](../plan/c29-rule-edit.md)은 원문과 규칙 객체의 독립성, 삽입 순서에 따른 제출 너비, 삭제·비활성화·재연결과 잘못된 입력, 번호 변환 도중 바뀐 목록을 Chrome 및 두 모바일 환경에서 대조한다.

C29 [문서 스타일시트와 규칙의 수명](../plan/c29-stylesheet-list.md)은 Chrome의 연결 순서와 분리한 시트의 규칙, 조상 재연결과 같은 원문 대입 전후의 참조를 제품 V8 문서와 React 앱에서 대조한다.

C29 [글꼴 목록의 조회와 변경](../plan/c29-font-family.md)은 브라우저의 이름 직렬화와 상속, 글꼴 목록을 바꿨다가 되돌린 값, 긴 이름과 다른 배치 조회의 독립성을 비교한다.

C29 [계산 스타일 이름과 번호](../plan/c29-computed-indices.md)는 Chrome의 longhand 열거 순서와 번호별 조회·오류를 비교한다.

C21·C06.6b [세로로 배분한 Flex 항목](../plan/c21-column-containers.md)은 항목에 배분한 높이와 자손의 조건 및 상대 길이를 비교한다.

C21·C06.6b [Flex 항목의 크기로 계산하는 조건과 길이](../plan/c21-flex-containers.md)는 실제 배치와 자식의 조건 및 상대 길이를 함께 비교한다.

C21·C06.6b [크기가 격리된 블록의 자동 높이](../plan/c21-size-contained-height.md)는 자식이 넘칠 때의 실제 크기, 세로 조건과 단위를 비교한다.

C21·C06.6b [일반 블록을 거친 크기 계산](../plan/c21-block-ancestors.md)은 비율 기준과 컨테이너 단위의 조회 대상을 구별해 Chrome과 비교한다.

J12 [교차 관찰 시 뷰포트 여백](../plan/j12-viewport-margin.md)은 같은 대상의 뷰포트 여백과 조상 잘림을 분리해 Chrome과 비교한다.

C21·C06.6b [테두리와 제약이 있는 기준 상자](../plan/c21-content-box.md)는 배율과 상한·하한을 적용한 뒤의 내용 크기 및 비율 기준을 비교한다.

C21·C06.6b [상자의 크기를 기준으로 한 조건과 길이](../plan/c21-container-size.md)는 크기가 확정된 조상과 이름, 축별 단위 및 변경 후 재계산을 Chrome과 대조한다.

J10 [태그와 클래스 검색](../plan/j10-descendant-collections.md)은 문서 순서와 변경 뒤의 라이브 목록을 Chrome과 대조한다.

J10 [문서의 name 검색](../plan/j10-document-names.md)은 빈 값과 부재, 이름이 바뀔 때의 문서 순서와 같은 목록의 수명을 대조한다.

J10 [요소 안팎의 삽입](../plan/j10-adjacent.md)은 기존 노드 이동과 텍스트 생성, 인수 변환·실패 뒤의 상태를 대조한다.

J10·J11 [속성 순서와 반영](../plan/j10-attribute-order.md)은 이름 순서, 값 갱신과 삭제·재삽입, 복제·비교, 오류와 원자적 복구를 분리한다.

J10 [문자열과 노드의 일괄 편집](../plan/j10-child-methods.md)은 기준 형제와 중복 이동, 인수 변환, 한도와 실패 뒤 원자성을 대조한다.

J10 [같은 문서의 노드 가져오기와 인수](../plan/j10-document-nodes.md)는 사본의 독립성과 기존 노드의 연결 해제, 객체와 리스너 유지를 비교한다.

J10 [노드 복제와 동등성](../plan/j10-clone.md)은 속성과 자손 구조, 원본과 사본의 독립성, 실패 시 문서 수명을 대조한다.

C29 [배치용 변환과 display 조회](../plan/c29-computed-display.md)는 인라인과 목록의 계산값을 내부 배치 방식과 구분해 검사한다.

C29 [계산 스타일의 키워드와 숫자](../plan/c29-computed-keywords.md)는 장면 변경과 복원, 개별 속성의 열거와 축약형을 대조한다.

X13 [키워드와 글꼴 굵기](../plan/x13-inspect-keywords.md)는 앱이 읽는 48개 개별 속성과 5개 축약형을 CLI·MCP·Chrome에서 대조한다.

X13 [선택한 요소의 CSS 값](../plan/x13-resolved-style.md)은 두 상자 모델의 단일 노드와 선택 조회를 CLI·MCP·기준 브라우저에서 비교한다.

X13 [모바일 조사와 JS 대기열](../plan/x13-queue.md)은 두 앱 설정의 버튼 입력과 실제 큐 계수, CLI·MCP 조회 결과를 비교한다.

S08 [접근성 전환과 탭 프레임의 일괄 재검사](../plan/s08-catalog-transitions.md)는 수정 전 관찰, 수정 후 조건과 미검증 입력을 분리한다.

S08 [Android의 버튼 이름 전환](../plan/s08-android-accessibility-transitions.md)은 최초 조회의 단계와 이름을 함께 판정하고 캐시 상태에 따른 후속 값을 구별한다.

S08 [iOS 터치 취소와 중복 종료](../plan/s08-ios-cancel.md)는 UIKit의 취소와 시험 코드의 종료 재전달을 구분해 호출 수와 장면 변화를 대조한다.

S08 [Android 터치 취소와 중복 종료](../plan/s08-android-cancel.md)는 실제 표면에 도착한 취소와 시험용 종료 재전달을 구분해 선택과 호출 수를 대조한다.

S08 [iOS의 보류 탭과 중복 종료](../plan/s08-ios-pending-taps.md)는 이미 끝난 접촉의 종료를 한 번 더 전달한 경우와 대기 중 취소·드래그가 발생한 경우의 보존 및 폐기 순서, 버튼 선택과 제출을 대조한다.

S08 [Android의 묶음 이동과 보류 취소](../plan/s08-android-batched-motion.md)는 시작점으로 돌아온 터치가 중간에 이동 한계를 넘었는지 확인하고, 대기 중인 탭과 중복 종료가 겹친 경우의 선택과 제출을 대조한다.

S08 [연속 탭 사이의 제출 장면](../plan/s08-tap-frames.md)은 초기 버튼 ID와 실제로 선택한 노드, 장면 순번, GPU 표면 프레임을 각각 비교한다. [교체한 버튼의 입력](../plan/s08-replaced-frame.md)은 제어 순번과 기각 시점의 제출 수를 함께 확인한다.

E05 [iOS에서 연속 탭과 JS 접수](../plan/e05-ios-tap-counters.md)는 시뮬레이터의 실제 버튼 결과, UIKit에서 인식한 탭과 대기열 계수를 대조한다.

E05 [Android 보류 탭의 거절과 만료](../plan/e05-android-tap-counters.md)는 UI의 최대 깊이와 입력별 처리 건수를 같은 앱의 JS 접수와 대조한다.

E05 [Android 연속 입력과 JS 통계](../plan/e05-android-input-counts.md)는 OS 명령 수와 V8가 받은 명령 수, 클릭 결과를 같은 장면에서 대조한다.

E05 [Android의 보류 입력 기한](../plan/e05-android-tap-expiry.md)은 느린 입력 처리 중 기한이 지난 세 건과 새 입력을 구분한다.

E05 [명령 출처와 포화 관측](../plan/e05-task-sources.md)은 대기 중인 작업과 선택 횟수를 호출자 기록과 JS의 실제 처리 순서에 대조한다.

C29 [제출한 상자의 여백과 배경 조회](../plan/c29-resolved-box.md)는 클래스 변경·복원 전후의 계산값과 읽기 권한을 브라우저와 대조한다.

C29 [인라인 선언의 읽기와 쓰기](../plan/c29-inline-style.md)는 Chrome의 선언과 권한별 변경 결과를 고정 Stylo와 두 모바일 세션에서 검사한다.

X16 [DOM 적합성 묶음](../plan/x16-dom-matrix.md)은 9개 입력과 세 시나리오에서 보관 기록의 재검사와 전용 기기의 새 앱 실행을 구분한다.

J12 [JS로 보내는 키보드와 포인터 이벤트](../plan/j12-input-events.md)는 Chrome의 생성·전파·취소·재전송 결과를 웹과 두 모바일 V8에서 대조한다.

S03.3 [반복 검사와 실제 회수의 비용](../plan/s03-repeat-scan.md)은 같은 문서·루트의 반복 입력과 해제에서 전체 계산 결과와 두 모바일의 소유자 CPU 시간을 비교한다.

S03.3 [문서 회수 버퍼 할당 실패](../plan/s03-collection-allocation.md)는 두 모바일 V8의 루트·회수 목록 확장이 거절된 단계와 다음 안전 지점의 문서·핸들 계수를 대조한다.

J10 [자식 교체와 텍스트 분할·병합](../plan/j10-dom-editing.md)은 실제 Chrome의 참조·순서·부분 문자열·예외와 두 모바일 V8의 원자적 변경을 비교한다.

E05 [두 Isolate의 소유권과 지연](../plan/e05-isolates.md)은 한 실행 스레드를 공유할 때 다른 문서의 긴 작업이 미치는 영향과 취소·재개·종료 격리를 대조한다.

E03 [입력과 화면 이동](../plan/e03-editing.md)은 키보드 선택과 교체, 화면 밖 변경, 복귀와 초기화에서 편집기와 GPU·접근성 트리를 대조한다.

E02 [같은 픽셀의 글자와 그림](../plan/e02-gpu-sharing.md)은 글리프 아틀라스와 이미지 업로드를 줄였을 때 배치·색·잘림과 자원 수명을 대조한다.

E01 [기본 HTML의 부분 배치](../plan/e01-partial-layout.md)는 같은 입력의 전체 배치와 계산 생략, 형제 이동과 제거 뒤의 절대 좌표·오류·장면을 대조한다.

U12 [목록·검색·이미지·긴 글과 계산](../plan/u12-expanded.md)은 네 구현의 화면과 탭 후 관측값을 같은 가상 기기에서 대조한다.

R04 [작은 화면과 세 비교 앱](../plan/r04-counter.md)은 두 버튼을 같은 순서로 누르고 값과 행, 터치 영역과 접근성 정보를 대조한다.

D08 [로컬 버전별 문서](../plan/d08-version-site.md)는 생성 HTML의 경로와 검색, 상태 대장 원본과 격리된 로드맵을 확인한다.

C13 [일반 문서의 clip](../plan/c13-document-clip.md)은 넘친 내용의 그림·입력과 바깥 스크롤 범위를 축별로 비교한다.

J12 [스크롤 여백 비교](../plan/j12-scroll-margin.md)는 관찰자별로 바깥 루트와 중간 창의 교차 영역을 측정한다.

X13 [형제와 요소 종류에 따른 선언 대조](../plan/x13-structural-selectors.md)는 순방향과 역방향 조건이 선택한 선언을 실제 앱에서 확인한다.

E07 [Android 스레드 표본](../plan/e07-android-threads.md)은 세 장시간 실행의 전체 스레드 수와 ID, 이름, 구간 중앙값을 대조한다.

E07 [동작 중 바뀐 문단](../plan/e07-moving-content.md)은 같은 버튼을 누른 동안의 연속 제출 수와 잠깐 다른 대상이었던 경우를 대조한다.

E07 [Android 개발 장면 읽기](../plan/e07-android-tree.md)는 회전으로 사라진 제출과 읽기·통신 실패를 분리한다.

E07 [iOS 연속 탭 비교](../plan/e07-ios-burst.md)는 회전, 렌더 큐 지연과 보류 입력의 거절·만료를 구별한다.

E07 [Android 연속 탭 비교](../plan/e07-android-burst.md)는 렌더 큐 지연과 수명 변경을 분리해 화면의 입력·타이머·프레임 수를 검사한다.

E05 [작업 선택 기회 비교](../plan/e05-weighted-session.md)는 큐 선택을 기존 독립 모델과 대조하고 실제 V8의 접수·거절·실행 순서를 검사한다.

X13 [제출 장면의 접근성 컨트롤 조사](../plan/x13-mobile-semantics.md)는 문자열 전달 없이 모바일 컨트롤의 의미를 CLI·MCP와 OS 화면에서 대조한다.

E07 [모바일 반복 실행과 오류 복구](../plan/e07-lifecycle.md)는 기기별 반복 입력·회전·복귀의 세션 일관성, 메모리 변화와 결함 주입 후 재실행을 확인한다.

E08 [번들 사전 변환과 V8 시작 비용](../plan/e08-startup.md)은 같은 React 입력의 축소·코드 캐시·스냅샷 효과, 준비 비용과 호환성 실패를 분리한다.

E06 [중첩 드래그](../plan/e06-nested-drag.md)는 동작 중의 대상 교체, 관성·취소와 다음 동작에서의 대상 선택을 대조한다.

E04 [스크롤과 제출](../plan/e04-document-frames.md)은 이동하지 않은 입력, 한 번에 바뀌는 표시와 실제 이동의 제출 수를 분리한다.

U04 [문단 방향과 인라인 텍스트](../plan/u04-document-type.md)는 글꼴 대체·줄 수·다국어와 이모지의 실제 픽셀을 대조한다.

U05 [원격 PNG와 캐시](../plan/u05-remote-png.md)는 HTTP 요청 수, 응답 거부와 복구, 그림 교체 순서와 표시 픽셀을 대조한다.

U07 [목록 측정과 React 갱신의 순서](../plan/u07-row-scheduler.md)는 작업이 늦게 시작되는 경우의 행 교체와 폐기한 관찰자에서 온 응답을 분리한다.

U07 [화면에서 잰 행 높이](../plan/u07-measured-rows.md)는 고정한 추정값에서 시작해 관찰한 행의 높이와 클릭·스크롤 뒤의 배치를 대조한다.

U02 [앱 상태와 사용자 속성](../plan/u02-dynamic-style.md)은 변수를 바꾸고 제거한 뒤 형제 선택자·상속·우선순위·단위와 실제 배치·색을 비교한다.

U01 [문서 빌드의 CSS 규칙과 생성 유틸리티](../plan/u01-css-analysis.md)는 원본 CSS·두 파서·번들별 분석과 실제 화면 관찰을 구분한다.

U03 [문서 앱의 Flex 재배치](../plan/u03-document-flex.md)는 축·줄 반전과 성장·수축·최소 크기·분수 배치를 수식, Chrome과 모바일 제출·화면으로 비교한다.

J10은 [노드와 DOM 예외의 상수·트리 순서](../plan/j10-node-order.md)를 별도 Chrome 문서와 두 모바일·웹의 실제 앱에서 대조한다.

X07 [React 개발 소스맵 경로 비교](../plan/x07-refresh-map.md)는 같은 프로젝트를 다른 깊이에 두고 두 번들러의 내부 모듈 이름과 산출물 해시를 비교한다.

X09 [문서 앱의 Grid 측정](../plan/x09-document-grid.md)은 외부·내부 Flex, 자동 행의 문단과 실제 탭·스타일 교체 뒤의 재배치를 수식과 Chrome으로 비교한다.

X12는 [개발 디버거 비교](../plan/x12-inspector.md)에서 두 모바일 앱의 원본 중단점, 콘솔, 프로필과 연결 수명·빌드 격리를 확인한다.

X16의 [프레임워크 출석 기록 비교](../plan/x16-frameworks.md)는 Vue와 Svelte로 같은 앱을 빌드해 기존 HTML 입력과 OS 관찰값을 대조한다.
X07 [하위 컴포넌트 비교](../plan/x07-nested.md)는 실제 모듈의 오류 좌표와 화면 표시, 실패 전 입력과 복구 뒤 장면을 구분해 검증한다.
X07은 [Vue·Svelte 개발 입력](../plan/x07-frameworks.md)으로 CSS 교체와 컴포넌트 전체 재시작, 컴파일 오류 복구를 비교한다.
X03은 [Rspack용 프레임워크 비교](../plan/x03-frameworks.md)에서 같은 입력과 판정으로 Vite 결과를 대조한다.
J18은 [세 프레임워크의 의존성 대조](../plan/j18-frameworks.md)로 SC-HTML-001의 여섯 환경씩 총 18개 비개발 빌드와 다섯 실행 단계를 확인한다.
각 조합은 CLI와 같은 별도 프로세스에서 다시 빌드하고 JS·원본 맵·셸의 해시가 해당 실행 기록과 일치해야 한다.
J08은 [사용자 구간 기록](../plan/j08-user-timing.md)의 공통 입력을 Chrome과 두 모바일 지속 세션에서 비교한다.
같은 입력에서 사용자 데이터의 별명·순환과 쓰기 이후 복사본, 실패 원자성도 확인한다.
J16은 [브라우저 전역 비교](../plan/j16-browser-apis.md)로 출력의 이름 참조, 앱 권한 선언, V8과 브라우저의 노출 및 정적 경고를 따로 확인한다.
C02·X01 [가져온 CSS와 로컬 글꼴](../plan/c02-import-font.md)은 CSS 원문 순서와 글꼴을 선언한 파일의 그래프 연결을 대조한다. 서명한 로컬 앱은 복구 전후의 글꼴 픽셀과 전송된 객체도 확인한다.

X01의 [내장 스타일 비교](../plan/x01-graph-css.md)는 여백만 바꾼 두 빌드의 객체 해시, 세 환경의 버튼 좌표·탭과 모바일 복귀를 대조한다.
X01은 [앱 내장 그래프 계획](../plan/x01-embedded.md)에 따라 청크 무결성과 실제 버튼을 통한 지연 평가를 따로 검증한다.
[X01 PNG 주소 비교](../plan/x01-png-urls.md)는 경로가 같은 이미지 교체 전후의 JS·객체 변화와 세션별 픽셀을 대조한다.
[J13 서명된 모듈 검사](../plan/j13-signed-graph.md)는 같은 순환 참조, 지연 평가, 예외와 모듈 캐시를 웹·로컬 V8·업데이트 후의 새 프로세스에서 대조한다.
[J07 바이트 읽기](../plan/j07-byob.md)는 BYOB의 버퍼 이전·잠금·경계와 폼 송수신 결과를 브라우저, 모바일과 로컬 서버에서 대조한다.
[J05 문서 앱의 기본 API](../plan/j05-document.md)는 문자·주소·취소 215행과 입력값을 전달한 뒤 복구 동작을 확인한다.

[J06·J07 점진적 HTTP 송신](../plan/j07-http-send.md)은 서버가 첫 바이트를 받은 뒤 남은 본문을 공급하고 조기 응답·중단과 크기 한도를 확인한다.
[J06·J07 점진적 HTTP 수신](../plan/j07-http-receive.md)은 첫 바이트를 읽은 앱의 다음 요청을 기다린 뒤 서버가 남은 응답을 보낸다.

[J07 응답 생산 스트림](../plan/j07-response-stream.md)은 분할 읽기·잠금·복제·오류·취소를 Chrome과 두 모바일 문서 앱에서 대조한다.

[J03 React 작업 양보와 전환](../plan/j03-react-renderer.md)은 두 번들러로 만든 문서 앱에서 스케줄러 모듈과 전환 대기 중 별도 입력을 검증한다.

[J02 비동기 오류 전달](../plan/j02-events.md)은 세 환경에서 콜백 예외와 거절 이벤트의 원본·취소·지연 처리·재진입을 비교한다.

[J09 일반 설정 저장소](../plan/j09-settings.md)는 두 사용자의 같은 키를 세 환경에서 저장하고 재시작·삭제·한도 초과 뒤의 값을 확인한다.
J06은 [전송 호스트 비교 계획](../plan/j06-network-host.md)으로 출처·헤더·상태·취소·세션 수명과 모바일의 실제 요청 및 표시를 구분한다.
J04는 [모바일 문서의 프레임 예약](../plan/j04-gpu-frames.md)으로 OS 신호가 필요한 동안만 요청을 유지하고 새 문서를 그리는지 비교한다.
J02는 [모바일 문서의 타이머](../plan/j02-gpu-timer.md)가 다른 입력 없이 새 장면과 접근성 트리에 반영되는지 확인한다.
같은 입력을 쓰는 이전 결과는 보존한 종합 기록과 당시 검사기 원문을 함께 대조한다. 새 실행은 현재 검사기 원문을 사용한다.

X05의 [Svelte 문서 비교](../plan/x05-svelte.md)는 브라우저용과 모바일용으로 각각 컴파일한 한 컴포넌트의 상태와 문서 명령을 대조한다.

X04의 [Vue 문서 비교](../plan/x04-vue.md)는 같은 템플릿의 브라우저 문서와 모바일 V8 세션의 Rust 문서, 반응형 변경 순서와 클릭 결과를 대조한다.

D03의 [발행 저장소 정리 비교](../plan/d03-publisher-storage.md)는 모든 채널의 기준과 이력을 합쳐 보호하고 이전 버전부터 단계별 수신 결과를 대조한다.

D04 [복구 저장소 다시 열기](../plan/d04-store-release.md)는 잠금 파일의 복제본을 보관한 채 소유자를 닫았을 때 후속 호출의 배타성과 상태 원문을 비교한다.

D04 [복구 상태 교체 직전 확인](../plan/d04-state-commit.md)은 시작·확정·실패·보고 확인 도중 다른 상태가 저장될 때의 원문과 재시작 결과를 비교한다.

D04의 [설치 용량과 정리 비교](../plan/d04-storage.md)는 보호할 버전의 원문과 순번, 삭제 전후 파일 목록과 복구 결과를 대조한다.

D03 [대상 이름이 중복된 이력](../plan/d03-channel-names.md)은 정리 도구의 기존 판정과 원본을 대조하고, JSON 이스케이프를 풀면 같은 이름인 경우에도 발행·수신이 저장소와 출력 경로를 보존하는지 확인한다.

D03 [발행 도구의 결과 판정](../plan/d03-publisher-reports.md)은 프로세스 종료와 명령별 응답이 일치하는지, 도구 실패와 저장소 오류를 구별하고 민감한 출력과 재실행을 막는지 확인한다. Cargo가 같은 경로의 파일을 교체할 때 실행 중인 명령이 처음 읽은 도구를 유지하는지도 확인한다.

D03 [발행기를 준비할 때의 복사](../plan/d03-publisher-copy.md)는 원본 경로의 일시적인 부재와 지속적인 오류를 구분한다. 임시 사본의 생성과 정리, 빌드·실행 횟수와 원문 노출을 실제 CLI에서 대조한다.

D03 [수신 검증기의 출력 크기](../plan/d03-download-report.md)는 한 바이트 HTTP 본문과 별도인 도구 응답을 동기 명령의 출력 한도 전후로 비교한다. 수신 도중의 출력 초과, 진단과 재시도를 확인한다.

D03 [OTA 입력 JSON](../plan/d03-ota-input-json.md)은 기준과 후보 매니페스트, 앱 공개 설정을 같은 원문으로 읽어 중복 이름과 숫자 표기, 문자열 처리, 오류 후 재시도를 Rust 발행기와 대조한다.

D03 [복구 승인 저장 실패](../plan/d03-sign-output.md)는 서명 파일 충돌·쓰기 중단·동시 실행 전후의 이름과 내용, 같은 순번의 재시도를 대조한다.

D03 [저장 전 묶음 측정](../plan/d03-measure.md)은 같은 서명 입력의 실제 SPU1 파일 길이와 비교하고 출력 없는 실행과 초과량을 검증한다.

D03·D04의 [묶음별 전송량 상한](../plan/d03-wire-budget.md)은 SPU1 실제 길이와 정확히 같은 경우, 1바이트 초과, 고정 길이와 분할 전송을 대조한다.

D04 [수신 경로 선검사](../plan/d04-download-destination.md)는 기존 파일과 폴더, 끊어진 링크에서 요청 횟수를 세고 수신 중 생긴 경로를 보존하는지 확인한다.

D04 [서명 앱의 전송량 설정](../plan/d04-preview-limit.md)은 같은 서명과 원본을 두 방식으로 인코딩해 거부 후 순번 보존과 재시도를 확인한다.

D04의 [설치 핸들 전송량 제한](../plan/d04-wire-limit.md)은 실제 전송 길이와 종료 확인, 초과 시 읽은 양과 재시도 후 상태를 대조한다.

D03·D04의 [변경 객체 전송 비교](../plan/d04-stream.md)는 동일한 서명 그래프를 로컬에서 설치했을 때와 전송·복구했을 때의 바이트와 순번을 대조한다.

[로드맵의 체크 행 대조](../plan/roadmap-checklist.md)는 상태 대장의 체크 행과 브라우저에서 표시한 집계·검색 결과를 비교한다.

[명세와 구현 근거 연결](../plan/docs-repository-links.md)은 저장소의 실제 파일과 문서 사이트 빌드 결과를 대조한다.

X07 모바일 오류 화면은 [원본 위치와 복구 판정](../plan/x07-mobile-errors.md)에 따라 기존 입력, 실패한 첫 제출과 복구 뒤의 화면을 비교한다.

X07은 [스타일 교체 전 판정](../plan/x07-style-reload.md)에 따라 앱 상태와 색, 화면 번호를 세 플랫폼에서 대조한다.

X13은 [문서 앱 조사 전 판정](../plan/x13-document-tree.md)에 따라 제출한 박스와 OS 트리, CLI·MCP의 세대·조회 범위와 오류를 대조한다.

U07은 [긴 문서 목록의 판정](../plan/u07-document-list.md)에 따라 전체 행의 순차 합과 화면 주변의 렌더 범위, 세 플랫폼의 스크롤과 클릭을 대조한다.

X07·X11은 [모바일 문서 개발 실행](../plan/x11-mobile-document.md)에서 셸·JS 변경과 복구를 같은 웹 앱과 대조한다.

X02·X03·X07은 [웹 문서 개발 서버 비교](../plan/u06-document-controls.md#x02x03x07-웹-문서-개발-서버-비교)에서 입력·스타일·에셋을 바꿔 이전 세대와 오류 복구를 확인한다.

D03은 [발행·수신 판정](../plan/d03-local-publisher.md)에 따라 동시 발행, 기준 불일치, 객체 재사용과 기존 복구 모듈의 순차 설치를 확인한다.

U05~U09·U11 문서 앱은 [양방향 입력 사전 판정](../plan/u06-document-controls.md)에 따라 같은 React 화면의 웹 동작과 OS 편집·스크롤·접근성 및 GPU 출력, 로컬 이미지와 회전 전후의 검색·상세 상태를 대조한다.

S05·S06은 [React 문서의 GPU 연결](../plan/s05-react-gpu.md)에 따라 같은 앱의 Chrome 상태 변화와 양쪽 모바일의 터치 전후 화면을 비교한다.

D02·D04는 [오프라인 시작 복구](../plan/d04-offline-recovery.md)의 내장·정상·후보 세 그래프에서 실행한 JS, 서명과 복구 순번, 실패 기록 및 재시작 결과를 비교한다.

모든 기능 구현과 동작 수정은 코드를 바꾸기 전에 비교 모델을 정한다. 비교 모델은 구현 결과가 맞는지 판별하는 독립된 기준이다. 작업 단위마다 다음 항목을 기록한다.

1. **기준:** 고정 버전의 기준 구현(예: Chromium 또는 플랫폼 기본 동작), 표준·명세에서 도출한 예상값, 또는 골든 결과 중 무엇을 oracle로 쓸지 정한다. 구현 코드 자신을 유일한 기대값 원본으로 삼지 않는다.
2. **재현 입력:** fixture·초기 상태·기기/OS·빌드·엔진 버전·viewport·글꼴·타이밍 등 결과를 바꾸는 조건을 고정한다.
3. **관찰값:** 결과를 비교할 수 있도록 DOM/CSS 값, 좌표, 이미지, 이벤트 순서, 로그, 오류, 파일·바이트 등 기능에 맞는 값을 정한다.
4. **판정 규칙:** 정확 일치 여부, 허용 오차와 차이 분류, 실패 조건을 결과를 보기 전에 정한다. 평균 점수로 필수 조건 실패를 감추지 않는다.
5. **독립 확인:** 기존 기준 구현을 쓸 수 없으면 명세에서 만든 예상 결과, 불변 조건 또는 별도 구현과 대조하는 대체 oracle을 기록하고 그 한계를 공개한다.

비교 모델·fixture가 준비되지 않은 구현 작업은 제품 지원 완료로 판정하지 않는다. 새 기능이나 수정이 이 모델을 바꾸면 입력·기대값·판정 기준도 함께 갱신한다. 기능별 시각·레이아웃 비교의 세부 측정은 [CSS 호환 명세](0008-css-compatibility.md)를 따른다.

C23.2에서 변환한 상자는 [비교 계획](../plan/c23-2-root-html-turned-boxes.md)에 따라 Chrome의 픽셀·스크롤 범위·입력과 대조한다. [회전한 목록](../tests/fixtures/css/c23/root-html-turned-scroll.html)은 Android와 iOS에서 가로로 끌어 상자 안의 세로 위치와 화면에서 색의 경계가 움직인 거리를 따로 잰다.

C23.3은 [색상 필터 비교 계획](../plan/c23-3-root-html-color-filters.md)에 따라 겹친 자손과 필터 순서, 투명한 영역, 입력과 고정 위치를 검사한다. Chrome에서 두 상태의 색을 먼저 읽고 같은 좌표를 앱과 대조한다.

C23.4는 [도형 비교 계획](../plan/c23-4-root-html-clip-path.md)에 따라 직사각형과 둥근 모서리, 원과 타원으로 잘린 영역의 색과 입력 대상을 Chrome에서 측정한다. 같은 위치에서 두 앱의 색을 확인한다.

C24.1은 [전환 비교 계획](../plan/c24-1-root-html-transitions.md)에 따라 멈춰 놓은 Chrome의 전환에서 같은 시각의 계산값과 상자를 읽는다. 시작과 취소, 되돌리기를 같은 시각에 일으켜 비교하고, 가운데 값에서 멈춘 화면의 색을 두 앱과 대조한다.

C24.2는 [전환 이벤트 비교 계획](../plan/c24-2-transition-events.md)에 따라 전환을 실제 시간으로 흘려보내며 Chrome이 보낸 이벤트의 순서와 내용을 기록한다. Chrome이 순서를 정하지 않는 경우는 전환마다 나누어 비교한다.

R11은 [변환 실험의 사전 판정 기준](../plan/r11-css-build-path-verification.md)에 따라 Lightning CSS 1.33.0의 AST와 버전 1 JSON, Rust 소비자 좌표를 대조한다. 혼합 선언, 구문 오류, 경고, 쓰기 중단과 입력 경로 보호를 따로 확인한다.

R12와 J01은 [JS 호환 비교 계획](../plan/r12-js-compat.md)에 따라 같은 React 카운터의 웹·모바일 번들, 작업 큐 선택과 Android·iOS의 내장 V8 기준선을 구분한다.

J02는 [런타임 타이머 비교 계획](../plan/j02-runtime-timers.md)에 따라 Chrome과 내장 V8의 타이머·마이크로태스크 순서를 대조하고 Rust 소유 스레드의 대기·중단·오류를 확인한다.

S05.2와 S04.10의 [카운터 앱 비교](../plan/s05-counter-app.md)는 두 플랫폼에서 OS 캡처로 확인한 프레임과 터치로 변경한 React 문서를 대조한다.

S07과 U08은 [카운터 접근성 비교](../plan/s07-counter-accessibility.md)에서 웹 버튼 이름과 모바일 OS의 역할·이름·영역을 실제 화면과 대조한다.

S06은 [카운터 개발 빌드](../plan/s06-counter-build.md)에서 두 빌드 모드의 단일 스크립트와 브라우저 DOM·모바일 문서·화면을 대조한다.

S08은 [카운터 실행 자료 재검사](../plan/s08-counter-replay.md)에서 저장한 OS 화면·입력 순서와 다시 생성한 웹·모바일 스크립트를 대조한다.

S13·S12는 [새 프로젝트 실행 계획](../plan/s13-developer-cli.md)에서 생성·빌드·실행·변경 복구를 세 대상에서 비교한다.

S12의 [개발 진단 대조](../plan/s12-preview-diagnostics.md)는 원본 코드 위치, 오류 후 저장 복구와 비개발 산출물 분리를 확인한다.

R01과 S05는 [첫 HTML 대상의 React 문서 대조](../plan/r01-react-document.md)에서 Chrome과 모바일 HostDocument의 태그, 텍스트, 자식 순서, 속성, 변경 수명을 확인한다.

U10·D06은 [웹 기록 쓰기 취소](../plan/u10-history-write.md)에서 Chrome이 저장한 주소와 방문 키를 기준으로 새 항목·교체의 취소, 재시도와 중첩 호출을 판정한다. 저장되지 않은 위치를 구독자에게 보내면 실패다.

U10은 [위치와 기록 대조](../plan/u10-location-history.md)에서 웹 URL과 두 모바일 호스트의 방문 키, 검색 조건, 교체와 복귀를 확인한다.

X03의 [번들러 대조](../plan/x03-rspack-cli.md)는 Vite와 Rspack의 단일 번들, 원본 위치와 세 대상의 동작을 비교한다.

J17은 [앱 전역 참조 검사](../plan/j17-host-boundary.md)에서 원본 위치와 브라우저·모바일 실행 결과를 대조한다.

X15는 [로컬 MCP 비교](../plan/x15-local-mcp.md)에서 동일한 프로젝트와 기기 세션에 대한 CLI·MCP 결과 및 접근 범위를 검사한다.

S05.2는 [React 버튼 비교 계획](../plan/s05-react-button-host.md)에 따라 같은 문서를 읽는 DOM과 렌더러의 변경 권한, 커밋 원자성, 핸들러 교체와 해제를 확인한다.

S04.10과 S05.2의 [버튼 입력 비교](../plan/s04-confirmed-button-input.md)는 확인된 프레임 선택과 후속 문서 연결 검사를 분리한다.

J04의 [시각 중복 재현](../plan/j04-repeat-timestamp.md)은 Android에서 연이어 온 동일한 프레임 시각을 기록하고 세션 거부와 호스트 재예약을 분리해 확인한다.

J07의 [기본 읽기 스트림 계획](../plan/j07-streams.md)은 독자 잠금, 취소, 공급 순서와 본문 소비 상태를 대조한다.

J07의 [바이너리와 폼 계획](../plan/j07-binary.md)은 메모리 조각의 복사·형식·슬라이스와 폼 직렬화를 확인한다.

J08의 [난수 API 계획](../plan/j08-random.md)은 값 자체를 저장하지 않고 뷰 범위·오류·UUID 형식과 플랫폼 난수 호출 경로를 확인한다.

J06의 [요청·응답 비교](../plan/j06-fetch-objects.md)는 전송과 분리한 헤더·본문·복제·소비·오류를 확인한다.

J05의 [취소 신호 계획](../plan/j05-abort.md)은 최초 사유, 파생 신호의 순서, 등록 해제와 타이머 보류를 확인한다.

J05의 [주소 비교 계획](../plan/j05-url.md)은 상대 주소·실패·구성 요소 갱신과 쿼리의 양방향 연동을 확인한다.

J05의 [문자열 변환 계획](../plan/j05-encoding.md)은 Chrome과 두 내장 V8의 분할 입력·오류·부분 쓰기 결과를 대조한다.

J04의 [프레임 요청 계획](../plan/j04-frame-requests.md)은 같은 JS의 취소·중첩·예외 순서와 OS 신호의 보류·복귀를 대조한다.

J03·J08의 [스케줄러 시계 계획](../plan/j03-scheduler-clock.md)은 벽시계 변화, 양보와 후속 작업의 실행 순서를 세 환경에서 대조한다.

J02의 [타이머 보류 계획](../plan/j02-timer-lifecycle.md)은 호스트가 보류한 동안 만료된 타이머의 재개와 취소·종료 경계를 비교한다.

J02의 [세션 진단 계획](../plan/j02-runtime-diagnostics.md)은 같은 JS 입력으로 Chrome과 두 내장 V8의 거절 처리와 콘솔 인수 변환 유무를 비교한다.

S05.2의 [비동기 접수 계획](../plan/s05-button-queue.md)은 JS 실행을 기다리지 않는 접수, 포화·종료, 실제 Rust 문서의 연결 키 변환을 검증한다.

2026-10-23 C11.4 auto-repeat fixed `calc()` minimum의 구현 전 판정은 [계획](../plan/c11-4-auto-repeat-calc-minimum.md), [6-scene fixture](../tests/fixtures/css/c11/grid-auto-repeat-calc-minimum-c114.html), [Chrome 156 관찰과 규범 독립 계산](internal/evidence/c11-4-auto-repeat-calc-minimum-precomparison-2026-10-23/README.md)에 고정한다. 적용 범위는 positive finite absolute-length calc가 최소값인 `minmax(calc(),1fr)`이며, percent/zero/intrinsic·일반 CSS admission은 제외한다. 이는 계획 oracle이며 Spinon 구현 결과가 아니다.
2026-10-24 C11.4 fixed-repeat + auto-repeat 혼합의 구현 전 oracle, 9개 columns/rows scene, 200px axis 계산, Chrome 156 관찰 및 허용 오차는 [계획](../plan/c11-4-auto-repeat-fixed-repeat.md)과 [사전 비교 근거](internal/evidence/c11-4-auto-repeat-fixed-repeat-precomparison-2026-10-24/README.md)에 고정한다. Stylo computed AST에서 finite nonnegative `LengthPx`로 정규화되는 1~2개 track을 scope로 삼으며, constant absolute `calc()`도 이 type으로 정규화되면 포함한다. 현재 Spinon 지원 결과가 아니며 계획/oracle 단계다.
2026-10-25 C11.4 `height:max-content` row-axis cyclic percentage auto-repeat은 [Chrome 156 관측 및 독립 계산](internal/evidence/c11-4-cyclic-row-percentage-auto-repeat-precomparison-2026-10-25/README.md)에서 target의 1개 row `[8px]`, definite 40px control의 `[20px,20px]`를 고정한다. target의 `repeat(auto-fill, minmax(0px, 50%))`는 final percentage 해소 뒤 재확장되지 않는다. 이는 Spinon runtime 결과가 아니며 opt-in runtime/Simulator 판정은 미완료다.

2026-11-01 C11.4 anonymous Grid direct-text `text-transform:capitalize` Unicode 후속은 [Chrome 156 Agent Browser 관측, CSS Text와 Unicode 17 독립 기대값 및 차이 분류](internal/evidence/c11-4-anonymous-grid-text-transform-unicode-precomparison-2026-11-01/README.md)에 고정한다. 기준은 direct `lang="en"`, UAX #29 word segmentation, full titlecase mapping과 UTF-16 source-range 보존이며, Chrome 156이 `ß`를 그대로 두는 관측은 Unicode `SpecialCasing.txt`의 `Ss` 기대값과 별도 cohort다. 이 기록은 계획/oracle이며 Spinon 구현·일반 CSS 지원 결과가 아니다.

2026-11-04 기본 parsed Root HTML `RuntimeRootHtmlTextPaintV1` Grid의 direct-text item numeric `aspect-ratio:2/1` 후보는 [계획](../plan/c11-root-html-grid-text-aspect-ratio.md)과 [Chrome 156 Agent Browser 사전 비교·독립 산술](internal/evidence/c11-root-html-grid-text-aspect-ratio-precomparison-2026-11-04/README.md)에 고정한다. definite width/height 두 방향과 no-ratio controls에서 네 scene geometry를 비교하며 C11.4 opt-in fixture profile과 구분한다. 이 자료는 계획/oracle 단계로 default app support나 C11 completion을 뜻하지 않는다.

C04 runtime CSS→Taffy 작업의 구현 전 oracle, 입력 hash, computed value와 CSS px 좌표 기준은 [runtime style-layout 비교 근거](internal/evidence/css-c04-runtime-style-layout-precomparison-2026-10-09.md)에 고정했다. 이는 Chromium 출력 기준이며 Spinon 구현 결과를 포함하지 않는다.

S03.3 세션 종료 검증은 [종료 경합 사전 비교 모델](internal/evidence/s03-shutdown-precomparison-2026-10-05.md)에 고정했다. 이 검증은 Rust 세션의 `Closing` 전환, 실행 중 V8 취소, 대기 명령의 종료 오류, 이후 접수 거부와 소유 스레드 종료를 대상으로 한다. raw C ABI 세션 포인터에 대한 동시 `free`는 기존 계약에서 금지하므로 시험하지 않는다.

R06 우선순위 공정성 후보 비교의 동일 입력·정책 매개변수·판정 기준은 [R06 공정성 정책 비교 모델](internal/evidence/r06-priority-policy-comparison-2026-10-08.md)에 기록한다. 이 모델은 선택 규칙만 비교하는 결정론적 내부 fixture이며 제품 동작이나 사용자 API를 정하지 않는다.

R06 큐 포화·복구 검증의 구현 전 기준과 사전 판정값은 [큐 포화·복구 비교 모델](internal/evidence/r06-queue-saturation-precomparison-2026-10-08.md), 작업 분해와 미해결 경계는 [R06 큐 포화 계획](../plan/r06-queue-saturation.md)에 기록한다. 이는 현재 내부 queue admission의 관찰 기준이며 제품 역압력 계약이 아니다.

C13.3 normalized wheel runtime의 고정 입력, Chrome 155 oracle, 축별 사전 판정값과 Simulator 검증 경계는 [wheel delta routing 계획](../plan/c13-3-wheel-delta-routing.md)에 기록한다. 입력은 opt-in fixture가 CSS px로 정규화한 sample이며 OS native wheel/trackpad adapter 또는 공개 `WheelEvent`를 검증하지 않는다.

C11.4 anonymous Grid text `hyphens:none|manual`의 Chrome 156 geometry, Ahem 독립 계산, 21-case 후보 matrix와 구현 전 제한은 [사전 비교 기록](internal/evidence/c11-4-anonymous-grid-text-hyphens-precomparison-2026-11-01/README.md) 및 [계획](../plan/c11-4-anonymous-grid-text-hyphens.md)에 둔다. 이 fixture는 자동 사전·glyph paint·일반 CSS 지원을 검증하지 않으며 제품 구현은 시작하지 않았다.

C11.4 Grid track sizing의 구현 전 Chrome 155 oracle 26개, Ahem/image resource hash, fixed WPT source revision·file hash와 미검증 경계는 [사전 비교 기록](internal/evidence/c11-4-grid-track-sizing-precomparison-2026-10-19/README.md)에 둔다. C14.3 image 입력은 재사용 대상이다. Rust는 in-flow direct Grid text/replaced leaf의 Taffy intrinsic-size callback 출처·조건·revision trace도 기록한다. 별도 opt-in 후속 fixture는 한 단계 nested Grid의 Ahem text와 natural PNG image를 함께 입력해 parent contribution을 분리한다. 세 고정 scene에서만 nested Grid contribution `MinContent=98px`(span 1/2) 및 definite flex `Minimum=0px`(span 2), inner tracks `70/24px`를 Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 확인했다. [혼합 text/image 계획](https://github.com/ohah/spinon/blob/main/plan/c11-4-nested-grid-replaced-item.md) · [Chrome 156 사전 비교](internal/evidence/c11-4-nested-grid-replaced-item-precomparison-2026-10-21/README.md) · [Android/iOS 실행·화면·artifact 경계](internal/evidence/c11-4-nested-grid-replaced-item-2026-10-21/README.md). 이는 고정 한 단계 topology의 opt-in fixture이며 arbitrary nested Grid, subgrid, 일반 HTML admission, image async replacement, WPT 또는 전체 track-sizing support를 뜻하지 않는다. anonymous Grid text, automatic minimum의 전체 행렬, 전체 Grid algorithm도 계속 미완료다. C11.4와 공식 완료 수 72/213은 유지한다. [기존 nested text 후속](../plan/c11-4-nested-grid-intrinsic.md) · [PR #442](https://github.com/ohah/spinon/pull/442). opt-in auto-repeat은 각 track list에 최대 하나의 repeat component와 제한 fixed-minimum pattern을 보존한다. 2026-10-20 fixed-neighbor 후속은 한 축의 repeat 앞뒤에 유한·0 이상 fixed `px` explicit neighbor를 허용했다. 같은 날 이어진 양축 후속은 columns와 rows에 하나씩 auto-repeat을 독립 허용하고 `auto-fill`/`auto-fit`, repeat range, repeat count와 collapse를 분리했다. 그 당시 line names와 template areas는 이 slice의 범위가 아니었다. 2026-10-23에는 authored name과 named placement의 제한 subset을 추가했다. template areas 결합은 아래 별도 2026-10-23 후속에서 제한 구현한다. 비-`px` neighbor, 한 list 안의 복수 repeat 및 integer-repeat 혼합은 계속 거부한다. Chrome 155 사전 비교 12개와 Android API 37 ARM64 AVD·iPhone 17 Pro/iOS 26.2 Simulator 각 33/33 scene에서 axis별 track, collapse, root/item frame, trace와 draw/present를 확인했다. overflow 장면 item x=86은 root width 40을 넘고 root 경계 및 item color 표본은 두 simulator에서 각각 4/4 exact다. 이는 border-stroke 비교가 아니다. WPT, 실기기, Android hardware GPU 및 iOS compositor 이후 surface는 검증하지 않는다. [양축 후속 계획](../plan/c11-4-two-axis-auto-repeat.md) · [Chrome 12-case 사전 비교](internal/evidence/c11-4-two-axis-auto-repeat-precomparison-2026-10-20/README.md) · [Android/iOS 실행·화면·hash](internal/evidence/c11-4-two-axis-auto-repeat-2026-10-20/README.md) · [구현 검토 20개](internal/evidence/c11-4-two-axis-auto-repeat-2026-10-20/implementation-review-20.md). [내부 계약 0059](internal/0059-c11-grid-layout.md).


2026-10-22 C11.4 cyclic `minmax(calc())` cross-axis span groups fixed opt-in runtime: 네 고정 scene의 source-order, item별 text intrinsic contribution, 두 축 track/frame과 draw/present를 Android API 37 ARM64 AVD 및 iPhone 17 Pro/iOS 26.2 Simulator에서 각각 4/4 확인했다. intrinsic 차이는 1/64 CSS px 안이다. definite overflow 표본은 AVD PixelCopy와 compositor 제출 전 iOS Metal drawable에서 각 4/4 exact다. 기본 release FFI archive에는 신규 scene ID/fixture entry marker가 없고 opt-in archive에는 있다. [계획](../plan/c11-4-cyclic-minmax-calc-cross-axis-span-groups.md) · [실행·화면·artifact·한계](internal/evidence/c11-4-cross-axis-span-groups-runtime-2026-10-22/README.md) · [구현/runtime 검토 20개](internal/evidence/c11-4-cross-axis-span-groups-runtime-2026-10-22/implementation-runtime-review-20.md). 이 제한 fixture는 전체 C11.4 완료를 뜻하지 않는다. WPT, 실기기/Android hardware GPU 및 iOS compositor 이후 화면은 미검증이며 공식 집계 `72/213`도 유지한다.

2026-10-23 C11.4 auto-repeat named-line slice는 authored outer/repeated line groups와 symbolic start/end/span placement를 확장 후 Taffy가 해석하도록 연결했다. positive·bare·negative occurrence, named span, auto-fit collapse, fixed neighbors, merged boundary와 row axis의 8 scene을 Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 각각 8/8 확인했고, PixelCopy 및 제출 전 Metal drawable 표본은 각 29/29 exact다. 이 제한 profile은 missing-name implicit fallback, template-areas, 임의 repeat grammar, WPT, 실기기 또는 전체 C11.4를 지원하지 않는다. [계획](../plan/c11-4-auto-repeat-named-lines.md) · [사전 비교](internal/evidence/c11-4-auto-repeat-named-lines-precomparison-2026-10-23/README.md) · [실행·artifact 경계·화면](internal/evidence/c11-4-auto-repeat-named-lines-runtime-2026-10-23/README.md). C11.4 checkbox와 `72/213`은 유지한다. 구현 PR [#530](https://github.com/ohah/spinon/pull/530)은 Rebase and merge로 776810ad5b4bc097d3d18c1871161471fed07974에 병합됐다.

2026-10-23 C11.4 양 축 auto-repeat + `grid-template-areas` 후속은 `RuntimeBlockFlexGridTrackSizingV1`에서만 기존 12 dual-axis controls, 13 single-axis area scenes, 신규 9 dual-axis area scenes를 결합한다. area dimension이 repeat 확장보다 큰 두 축도 Taffy 0.15.0에 전달하며 추가 explicit track에는 fixture의 fixed `grid-auto-columns:16px`/`grid-auto-rows:12px`를 사용한다. Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 각 34/34 frame·track·trace·draw/present를 확인했다. `area-added-both` root 바깥 item과 host 표본은 Android PixelCopy 및 제출 전 iOS Metal drawable에서 각각 4/4 exact다. [계획](../plan/c11-4-two-axis-template-areas.md) · [Chrome 156 oracle](internal/evidence/c11-4-two-axis-template-areas-precomparison-2026-10-23/README.md) · [Simulator·screenshots·한계](internal/evidence/c11-4-two-axis-template-areas-runtime-2026-10-23/README.md). Current-source default/product FFI archive negative control, 최종 APK/IPA fixture exclusion, WPT, 실기기·hardware GPU, border stroke, iOS compositor 이후 pixels와 전체 C11.4는 미검증이다. 내부 contract `0.1.0`, C11.4 checkbox와 공식 `72/213`을 유지한다.

C14.1 live V8 image measurement의 고정 Chrome 155 PNG oracle, V8 JS 생성 입력, actor-owned HostDocument snapshot, source/revision identity와 CSS px frame 판정은 `plan/c14-1-live-v8-image-measurement.md`에 기록한다. Android/iOS Simulator opt-in report는 실제 V8 변경 문서 snapshot을 기존 decoder/layout adapter에 연결하는 내부 evidence이며, product resource loader·async replacement·image paint 또는 공개 CSS 지원을 판정하지 않는다.

C18.1은 같은 제한 PNG fixture를 live V8→WGPU 실제 image paint로 연결해 Android API 37 AVD PixelCopy와 iPhone 17 Pro/iOS 26.2 Simulator Metal drawable에서 visible border-overpaint/overflow 및 hidden padding-edge clip 표본을 검사한다. 이는 고정 opaque natural-size PNG 하나의 opt-in 내부 profile이며, 제품 image loader·공개 HTML/CSS 지원·C14/C18/U05 전체를 완료로 표시하지 않는다. 계약은 [0064](internal/0064-c18-1-image-paint.md), 실행·artifact 근거는 [C18.1 evidence](internal/evidence/c18-1-image-paint-artifact-boundary-2026-10-16/README.md)에 둔다.

C18.2는 고정 RGBA8 PNG의 alpha 0/128/255 수직 띠를 불투명 `#112233` 위에 natural size로 그리는 내부 fixture profile이다. Agent Browser Chrome `155.0.8059.85`의 80×40 DPR 1 oracle를 Android API 37 ARM64 AVD PixelCopy와 iPhone 17 Pro/iOS 26.2 Simulator Metal drawable에서 10/10 exact로 비교했고, 두 Simulator 전체 화면 대응 sample 10/10과 fixture 밖 anchor 4/4도 확인했다. 구현과 fixture-only interface는 [계획](../plan/c18-2-static-alpha-image-compositing.md)·[내부 계약 0065](internal/0065-c18-2-alpha-image-compositing.md), 원본과 제한은 [사전 비교](internal/evidence/c18-2-alpha-precomparison-2026-10-16/README.md)·[Android 근거](internal/evidence/c18-2-alpha-image-android-api37-2026-10-16/README.md)·[iOS 근거](internal/evidence/c18-2-alpha-image-ios-simulator-2026-10-16/README.md)에 둔다. 이는 제품 image loader, 일반 surface format 전체, C18/U05/C14 또는 공개 HTML/CSS 지원을 완료 처리하지 않는다.

C19.1은 Stylo computed color의 원본 색 공간·missing bit, 매핑 전 sRGB 변환, CSS Color 4 Local MINDE 결과와 Chrome 155 sRGB/unorm8 compatibility 출력을 구분한다. 비-system fixture 37개는 Agent Browser 기준과 exact 일치하지만, 네 system-color 값은 Stylo Servo palette로만 검증하며 macOS system palette 동등성을 주장하지 않는다. runtime mount의 합성 body 상속을 별도로 검사했지만, 이 내부 carrier는 실제 GPU surface, opacity/group compositing, text glyph, hit-test 또는 contrast를 검증하지 않는다. [계약 0068](internal/0068-c19-1-computed-color.md) · [Chrome 사전 비교](internal/evidence/c19-1-computed-color-precomparison-2026-10-16/README.md) · [호환성 차이 분류](internal/evidence/c19-1-computed-color-compatibility-triage-2026-10-16.md)

C15 사전 비교는 Agent Browser Chrome `155.0.8059.85` / macOS `26.5.1 ARM`, locale `ko-KR`, 320×480 CSS px, DPR 1을 쓴다. public-domain Ahem line fixture와 hash-pinned OFL Roboto variable fixture의 Range/element geometry를 고정하며, 같은 글자 수 `iiii`/`WWWW`가 서로 다른 shaped advance를 내야 한다. 이 결과는 Chrome DOM oracle이고 Spinon runtime·Android/iOS Simulator 앱 검증이 아니다. [C15 계획](https://github.com/ohah/spinon/blob/main/plan/c15-inline-text-layout.md) · [사전 비교·font hash·screenshot](internal/evidence/c15-inline-text-precomparison-2026-10-17/README.md). C15.1에는 Parley 기반 내부 shaping과 Taffy measure adapter를 구현했으며 spinon-text-layout 11개, spinon-layout 144개 테스트와 Clippy/rustfmt/build/artifact-boundary 확인 로그를 보존했다. C15.2a는 두 단계 nested span, fixed px border/padding, line별 fragment와 Blink baseline metric quantization을 추가했다. C15.2b는 inline run별 font family/size/line-height와 direct Block child 주변 anonymous paragraph flow를 내부 Taffy geometry에 연결했고, focused 결과는 spinon-text-layout 17/17와 spinon-layout C15 16/16이다. [C15.2b 근거와 fixture 한계](internal/evidence/c15-2b-mixed-baseline-anonymous-flow-2026-10-17/README.md)에 기록한다. C15.2a/b는 layout geometry만 제공하고 runtime style projection, renderer/glyph paint, Android/iOS Simulator 앱 화면, overflow ink를 검증하지 않는다. C15 parent는 미완료다. [내부 계약 0070](internal/0070-c15-1-inline-text-layout.md) · [C15.1 실행 근거](internal/evidence/c15-1-inline-text-layout-2026-10-17/README.md) · [구현 실패 관점 20개](internal/evidence/c15-1-inline-text-layout-2026-10-17/implementation-review-20.md) · [plain span Chrome 관찰](internal/evidence/c15-inline-text-precomparison-2026-10-17/plain-inline-fragment-observation.md). C15.3는 Hangul·CJK strict line break·combining mark·ligature·Arabic/Bidi·emoji ZWJ, Block/Flex/Grid intrinsic sizing, overflow/paint-order/hit-test의 Chrome 155 DOM 사전 oracle을 추가했으며 actual glyph paint와 Android/iOS Simulator 앱 경로는 아직 확인하지 않았다. [C15.3 사전 비교와 한계](internal/evidence/c15-3-unicode-shaping-precomparison-2026-10-17/README.md) · [C15.3 계획 검토 20개](internal/evidence/c15-3-unicode-shaping-plan-review-20-2026-10-17.md). 다음 C15.3 제한 slice의 Chrome DOM 사전 기준은 `scrollLeft=3`, `scrollTop=18`, nested offset 합 `4+5`에서 text range 이동과 고정 scrollport clip을 기록하며, 구현 통과나 시뮬레이터 결과로 세지 않는다. [scroll-transform oracle와 해시](internal/evidence/c15-3-text-scroll-transform-precomparison-2026-10-17/README.md)


2026-10-23 C11.4 auto-fit과 area-expanded track 조합의 제한 runtime slice는 구현 PR [#549](https://github.com/ohah/spinon/pull/549)로 병합됐다. 기존 RuntimeBlockFlexGridTrackSizingV1 profile의 7개 신규 layout case와 Android API 37 ARM64 AVD·iPhone 17 Pro/iOS 26.2 Simulator 회귀를 고정했다. 선택된 41 scene은 각 플랫폼에서 41/41 frame·track·draw/present를 통과했고, 29 area scene의 PixelCopy/제출 전 Metal 표본은 각 116/116 exact다. 이는 일반 CSS admission, WPT, 실기기, hardware GPU, iOS compositor 이후 pixels 또는 전체 C11.4 지원을 뜻하지 않는다. C11.4 checkbox는 미완료이고 공식 집계는 72/213이다. [계획](https://github.com/ohah/spinon/blob/main/plan/c11-4-auto-fit-area-expansion.md) · [실행 근거](./internal/evidence/c11-4-auto-fit-area-expansion-runtime-2026-10-23/README.md) · [집계 정정 근거](internal/evidence/c11-4-auto-fit-area-expansion-status-correction-2026-10-23/README.md) · ![Android AVD auto-fit area span](./internal/evidence/c11-4-auto-fit-area-expansion-runtime-2026-10-23/android-avd-c114-auto-fit-area-expansion-android-avd-20261023T062601431Z-2f9bedaa/template-area-repeat-two-axis-fit-fit-area-span.png).
2026-10-25 C11.4 교차축 fixed-repeat + auto-repeat + `grid-template-areas` 제한 runtime candidate는 `RuntimeBlockFlexGridTrackSizingV1` opt-in fixture profile로만 구현했다. 11개 고정 장면을 CRD 기대값 및 Chrome 156 관측과 대조했고 Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 각각 11/11 scene, PixelCopy/Metal drawable 35/35 exact를 확인했다. [집중 계획](../plan/c11-4-cross-axis-fixed-auto-repeat-areas.md) · [독립 CRD 계산·Chrome 156 관측](internal/evidence/c11-4-cross-axis-fixed-auto-repeat-areas-precomparison-2026-10-25/README.md) · [Android/iOS 실행·화면·hash 및 검증 한계](internal/evidence/c11-4-cross-axis-fixed-auto-repeat-areas-runtime-2026-10-25/README.md). 이 제한 candidate는 일반 CSS 지원, WPT 또는 전체 C11.4를 의미하지 않으며 공식 집계 `72/213`은 유지한다.

2026-10-25 C11.4 직교 Ahem text intrinsic 입력 일반화는 고정 opt-in runtime 후보에서만 확인했다. Ahem 10px `vertical-rl`/mixed 단일 text source에 ASCII 영숫자와 U+0020으로 된 다섯 입력을 적용해 min/max logical size와 horizontal Grid row의 inline-axis contribution을 비교했다. Chrome 156 Agent Browser의 대상 10개와 이미지 없는 공백 control 2개는 12/12였고, Android API 37 ARM64 16 KB AVD와 iPhone 17 Pro/iOS 26.2 Simulator의 대상 10개 및 회귀 장면 12개는 각각 22/22 frame·track·contribution trace·draw/present matcher를 통과했다. 기본 product static archive에서 신규 fixture marker와 export 부재, fixture-test positive control에서의 존재를 source-bound hash로 확인했다. Block pair는 기존 `TextIntrinsicLogicalSizes` API 결과로만 확인하며 CSS min-content block size를 뜻하지 않는다. [계획과 입력 범위](https://github.com/ohah/spinon/blob/main/plan/c11-4-orthogonal-text-intrinsic-generalization.md) · [Chrome 사전 비교](internal/evidence/c11-4-orthogonal-text-generalization-precomparison-2026-10-25/README.md) · [screenshots 및 source-bound archive 경계](internal/evidence/c11-4-orthogonal-text-generalization-runtime-2026-10-25/README.md). 이 결과는 일반 CSS admission, WPT, pixel equality, APK/IPA fixture exclusion 또는 전체 C11.4 적합성을 판정하지 않는다. C11.4는 미완료이고 공식 집계 `72/213`을 유지한다. 구현 PR [#630](https://github.com/ohah/spinon/pull/630)은 2026-10-25 Rebase and merge로 `6ac7cb1a7ea2826f29905eb2caa71080ed85e4a9`에 병합됐다.

2026-10-26 C11.4 generic direct element-text intrinsic input은 fixed Ahem profile과 fixture-test gate 안에서만 구현했다. HTML Grid item의 direct Text source와 computed paragraph style을 HostDocument collector로 모아 여섯 Chrome 156 target 및 독립 Ahem 입력을 다루고, one-item legacy route와 fail-closed controls를 Rust tests에 보존한다. 첫 별도 30관점 PR review에서 direct text 두 개와 Grid 직속 `<img>` sibling을 함께 둔 경우 collector가 이미지를 놓치는 경계를 찾아 commit `f45596b8b0b8a4d35807028bac30314a5dceaaab`에서 거부하도록 수정했다. 빈 HTML block sibling 허용은 유지한다. Rust generic collector 9/9, 관련 `c11_4` 34/34·`c114` 19/19, FFI scene source test 1/1, fmt 및 targeted Clippy가 통과했다. Canonical `generic-root-normal` 한 scene은 최신 commit-bound run에서 Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator를 각각 통과했다. [계획](../plan/c11-4-generic-direct-text-intrinsic-input.md) · [Chrome 사전 비교](internal/evidence/c11-4-generic-direct-text-intrinsic-precomparison-2026-10-26/README.md) · [빌드·실행·screenshots·hash·범위](internal/evidence/c11-4-generic-direct-text-intrinsic-runtime-2026-10-26/README.md). Screenshot은 layout boxes/surface만 보여주며 glyph paint는 검증하지 않는다. 나머지 다섯 positives, rejection controls, 13개 legacy fallback scene, 제품 CSS admission, WPT 및 Release APK/IPA fixture exclusion은 미검증이며 C11.4와 공식 완료 `72/213`은 유지한다.

2026-10-27 C11.4 WPT `grid-auto-fit-columns-001.html` 제한 opt-in runtime slice · 구현 PR [#695](https://github.com/ohah/spinon/pull/695)은 Rebase and merge로 `d6dd9fd15d2897804142e6bb119149a633952a9b`에 병합됐다. pinned WPT 35 scene·37 direct item을 Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 각각 35/35 draw/present까지 확인했고, 여섯 overflow scene의 PixelCopy 및 compositor 제출 전 Metal drawable 표본은 플랫폼별 24/24 exact다. 화면의 scene 07은 root border 밖 item을 보여준다. static FFI archive 경계는 product/fixture 조합 negative·positive control이다. GitHub status check은 보고되지 않았다. 일반 CSS admission, full WPT, physical device/hardware GPU, iOS compositor 이후 pixels는 포함하지 않으며 C11.4 checkbox와 공식 `72/213`은 유지한다. [집중 계획](../plan/c11-4-grid-auto-fit-columns-wpt.md) · [실행·한계](internal/evidence/c11-4-grid-auto-fit-columns-runtime-2026-10-27/README.md) · [구현/runtime 검토 20개](internal/evidence/c11-4-grid-auto-fit-columns-runtime-2026-10-27/implementation-runtime-review-20.md) · [PR diff 검토 32개](internal/evidence/c11-4-grid-auto-fit-columns-runtime-2026-10-27/pr-diff-review-32.md).

2026-10-28 C11.4 WPT `fit-content-track-sizing.html` 세 번째 assertion의 `fit-content(40px)` auto-minimum floor를 opt-in runtime fixture로 검증했다. Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 main/control 각 2/2 scene, Rows `[10,100]px`/`[10,40]px`, same-revision frame·trace·draw/present를 확인했다. Android PixelCopy와 iOS compositor 제출 전 Metal drawable sample은 각각 4/4·5/5 RGBA exact다. production `c04-runtime-gpu` release `spinon-ffi` archive에는 신규 marker가 없고 opt-in positive control에는 fixture marker와 symbols가 있다. 이는 WPT runner 전체 pass, 일반 CSS admission, APK/IPA exclusion, 실기기/hardware GPU, iOS compositor 이후 pixels 또는 전체 C11.4 적합성을 뜻하지 않는다. [계획](../plan/c11-4-fit-content-auto-minimum-floor.md) · [pinned WPT·CRD 사전 비교](internal/evidence/c11-4-fit-content-auto-min-floor-precomparison-2026-10-28/README.md) · [simulator·screenshot·archive evidence](internal/evidence/c11-4-fit-content-auto-min-floor-runtime-2026-10-28/README.md) · [구현/runtime 검토 20개](internal/evidence/c11-4-fit-content-auto-min-floor-runtime-2026-10-28/implementation-review-20.md). C11.4 checkbox와 공식 `72/213`은 유지한다.

PR [#764](https://github.com/ohah/spinon/pull/764)는 2026-10-28T14:30:20Z Rebase and merge됐으며 merge SHA는 db9b51c6ae72328c408b2a0ed15d602a90938d47다. 해당 merge commit의 combined status rollup은 비어 있었으므로 CI 통과로 해석하지 않는다. C11.4와 공식 72/213은 미완료로 유지한다.

2026-10-29 C11.4 single-track overflow automatic minimum은 14개 opt-in fixture scene으로 양 축의 visible/clip/hidden/auto/scroll과 specified-item/zero-track controls를 비교한다. Columns는 고정 Ahem text, Rows는 natural 10×10 PNG를 사용한다. Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 각각 14/14 frame·track·minimum-source trace·draw/present를 확인했다. PixelCopy와 compositor 제출 전 Metal 표본은 row visible scene에서 root 바깥 PNG red와 item 아래 black을 확인한다. 이 결과는 clipping/scroll, 일반 CSS admission, 실기기, 전체 WPT 또는 전체 C11.4 지원을 뜻하지 않는다. [계획](../plan/c11-4-overflow-auto-minimum-runtime.md) · [실행 근거](internal/evidence/c11-4-overflow-auto-minimum-runtime-2026-10-29/README.md).

PR #765는 2026-10-28T16:52:08Z Rebase and merge됐고 merge SHA는 31103049d4a99a70fb97d3dfc58c96ac67cb173c다. merge 당시 head의 check run과 status context는 없었고 main required status checks도 설정되지 않아 CI 통과로 기록하지 않는다. C11.4 checkbox와 공식 72/213은 유지한다.


2026-10-29 C11.3.3 area-dimension implicit-track 구현은 PR [#807](https://github.com/ohah/spinon/pull/807)의 `RuntimeBlockFlexGridTemplateV1` 제한 profile candidate다. PR #807은 2026-10-29T13:54:24Z Rebase and merge로 병합됐고 merge SHA는 `ee824922ecff07f2dc0b79ba02cf865a51d45bb4`다. GitHub check run은 보고되지 않아 CI 통과로 적지 않는다. Chrome 154 기존 26 scene과 Chrome 156 보충 5 scene으로 고정한 31 scene·90 node oracle를 Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 각각 geometry 오차 0 CSS px로 확인했다. Android SwiftShader PixelCopy와 iOS Metal drawable 표본은 각 2/2 exact이며 iOS readback은 compositor 제출 전이다. 이 opt-in fixture 결과는 Spinon WPT 적합성, 실기기·hardware GPU, 전체 CSS Grid 또는 공개 CSS 지원을 뜻하지 않는다. [계획과 남은 경계](../plan/c11-3-3-template-area-implicit-tracks.md) · [Android 실행 근거](internal/evidence/c11-3-3-grid-template-areas-runtime-2026-10-29/android-avd-c1133-matrix-20261029T132906693Z-b13baf02/README.md) · [iOS 실행 근거](internal/evidence/c11-3-3-grid-template-areas-runtime-2026-10-29/ios-simulator-c1133-ios-matrix-20261029T131950859Z-f6d1bd47/README.md) · [PR #807 적대 검토](internal/evidence/c11-3-3-area-auto-tracks-implementation-2026-10-29/pr-review-30.md). C11.3.3 candidate와 공식 `72/213` 집계는 유지한다.

2026-11-10 C11.4의 제한 구현 PR [#1331](https://github.com/ohah/spinon/pull/1331)은 parsed Root HTML six-row single-fit repeated-text row-span의 authored fit-content positions 4–6에 span text `min-height:auto`를 연결했고 `4b4f48ea67ab4383954cc89cc21e1a71bdb29732`로 Rebase and merge됐다. Chrome 157 사전 비교 baseline/candidate 각 4,320 scene(4,320 pairs, 총 8,640 scenes)와 독립 verifier는 12,240 eligible item occurrence에서 content-floor/visible overflow 0, source-order 및 non-auto stretch 차이 0 CSS px를 확인했다. 고정 RuntimeSession matrix 4,320쌍/8,640 observations와 기존 positions 1–3 회귀, focused failure/recovery 검증도 통과했다. Android/iOS light/dark 앱 화면은 visual smoke로만 확인했으며 surface readback·compositor parity·실기기·hardware GPU·WPT는 검증하지 않았다. PR checks는 보고되지 않았다. 이 결과는 해당 bounded runtime profile에만 적용하며 일반 CSS Grid admission이나 C11.4/C11 완료를 뜻하지 않고, 공식 `78/214`와 internal numeric contract `0.1.0`을 유지한다. [계획 및 구현 결과](../plan/c11-4-root-html-repeated-text-row-span-positions-4-6-auto-minimum.md) · [Chrome 사전 비교](internal/evidence/c11-4-root-html-repeated-text-row-span-positions-4-6-auto-minimum-precomparison-2026-11-10/README.md) · [RuntimeSession·플랫폼 근거](internal/evidence/c11-4-root-html-repeated-text-row-span-positions-4-6-auto-minimum-runtime-2026-11-10/README.md)

2026-12-08 C11.4 Root HTML `minmax(calc(), max-content)`는 네 고정 scene의 구현 후보로 기본 RuntimeSession 및 Android API 37 AVD/iOS 26.2 Simulator에서 비교했다. Chrome 158/CRD 기대값, final used track과 frame, same-session recovery가 실행 근거에 있다. 이 관측은 arbitrary CSS Grid·WPT 적합성·내부 intrinsic/final phase 순서 또는 pixel parity 판정이 아니며 C11.4/C11 완료를 바꾸지 않는다. [실행 근거](internal/evidence/c11-4-root-html-minmax-calc-minimum-runtime-2026-12-08/README.md) · [구현/runtime 검토 20개](../plan/c11-4-root-html-minmax-calc-minimum-implementation-review-20.md).

X01·D02의 [로컬 그래프 검증](../plan/x01-local-graph.md)은 R15의 참조 규칙, 호스트가 제공한 호환 정보와 Node가 독립 계산한 파일 해시를 기준으로 한다.

D03은 [기능별 순방향 대조](../plan/d03-graph-diff.md)로 공유 청크와 자원 변경에 따른 영향 기능 및 새 객체 집합을 확인한다.

X02·X03은 [프로젝트 경로 별칭 대조](../plan/x02-project-realpath.md)에서 같은 소스의 진단 위치와 빌드 산출물 해시를 확인한다.

X01·C02는 [빌드 산출물 대조](../plan/x01-bundler-graph.md)에서 두 번들러의 실제 바이트와 기능별 참조가 로컬 그래프에서도 같은지 확인한다.

C02 [동적 기능 진입점](../plan/c02-feature-entries.md)은 명시한 원본과 번들러 소속, 최종 동적 요청, 기능별 자원과 첫 화면의 스타일을 각각 대조한다.

C02 [모듈 기준 PNG 주소](../plan/c02-png-address.md)는 브라우저의 기본 URL 해석과 두 웹 빌드의 요청·픽셀, 모바일 기본 가져오기와 지연 이미지의 소속 및 교체 단위를 대조한다.

C02 [프로젝트 JS 요청과 출력 소속](../plan/c02-project-graph.md)은 원본 위치와 중복, 실제 해석 대상, 제외된 모듈과 최종 ESM 참조를 두 번들러의 웹·모바일에서 비교한다. 스타일 내부의 원본 위치와 순환 참조로 생긴 진입 파일의 소스맵도 따로 대조한다.

X20은 [분석 결과 대조](../plan/x20-analysis.md)에서 원본 파일과 빌드별 보고서의 바이트 수, 해시, 소스맵과 시간 단위를 비교한다.

J13·X01은 [동일 입력의 ESM 실행](../plan/j13-v8-modules.md)으로 검증한 바이트의 출처, 정적 연결·동적 평가 순서, 모듈 동일성과 실패 격리를 확인한다.

X01·X02·X03의 [CLI 그래프 출력](../plan/x01-cli-graph.md)은 같은 React 앱의 Chrome 입력 이력과 두 플랫폼의 V8 세션을 비교하고, 최종 ESM 참조와 로컬 객체를 대조한다.

X20의 [다중 청크 분석](../plan/x20-chunk-analysis.md)은 실제 저장된 JS 객체와 소스맵의 크기·해시를 별도 프로세스에서 대조한다.

X20의 [문서 앱 분석](../plan/x20-document-analysis.md)은 HTML에 포함된 스타일과 JS에 삽입한 PNG의 위치·크기를 출력 파일과 원본 입력 양쪽에 대조한다.

X11 [모듈 수명 비교](../plan/x11-hot-leaves.md)는 모듈 교체의 정리와 재평가, 수락, 상태 유지 및 실패 후 전체 리로드를 대조한다.

X01·X20 [문서 글꼴과 청크 분석](../plan/x01-graph-fonts.md)은 Ahem 글꼴의 화면 폭과 새 장면에서의 유지, 별도 CSS·폰트 객체 연결 및 실제 출력 파일 크기와 해시를 비교한다. C16은 글꼴 없는 대조군에서 시스템 글꼴 대체와 고정 레지스트리의 누락 오류를 구분한다.

X02·X03 [독립 플러그인과 청크 개발](../plan/x02-x03-plugin-builds.md)은 직접 실행한 두 번들러의 리소스 및 참조와 CLI 출력을 대조하고 개발 중 구문 오류와 새 세대의 동적 실행을 확인한다. 지연 모듈의 콘솔 좌표를 같은 세대의 소스맵에서 검증한다.

X01·D04 [GPU 앱의 서명 갱신](../plan/x01-ota-gpu.md)은 바이너리 고정 기준에서 앱 전용 저장소의 후보를 시작하고 실제 화면과 동적 모듈, 정상 확정, 실행 오류와 중단 다음의 오프라인 복구를 대조한다.
X11의 [React 상태 보존 비교](../plan/x11-react-refresh.md)는 JS 변경 뒤 화면·처리기·입력값과 전체 재시작 조건을 대조한다.

X11의 [여러 컴포넌트 대조](../plan/x11-refresh-components.md)는 JSX와 TSX 파일 간 변경에서 부모·자식 상태와 처리기 교체를 확인한다.

X11의 [사용자 정의 훅 대조](../plan/x11-refresh-hooks.md)는 중첩한 훅 내부 변경에 따른 기존 상태와 재시작을 비교한다.

X19 [화면 조건 비교](../plan/x19-media.md)는 창 크기와 경계값이 달라질 때 조건이 꺼진 선언, 미일치와 승자, 재선택 결과를 대조한다.
X19 [상속 근거 비교](../plan/x19-inherited.md)는 같은 장면에서 선택한 문단과 조상들의 계산값, 직접 선언 여부와 교체 후 위치를 대조한다.
X19 [복합 선택자 비교](../plan/x19-complex-selectors.md)는 여러 조건과 결합자의 실제 일치, 명시도, CSS 교체 뒤 재선택 결과를 CLI와 MCP에서 대조한다.
X19의 [개발 노드 위치 대조](../plan/x19-source-locations.md)는 JSX·TSX 시작 태그와 실행 중인 CLI·MCP에서 조회한 파일·행·열을 비교한다.
X19의 [JS·TS 호출 위치 비교](../plan/x19-create-element.md)는 React 가져오기의 범위와 실제 선택 결과를 원본 문자열과 대조한다.
X19의 [개발 화면 선택 비교](../plan/x19-pick.md)는 실제 터치와 웹 요소 판정, 처리기의 부작용 및 소스 위치를 비교한다.
X13·X19의 [스타일과 박스 모델 비교](../plan/x19-box-model.md)는 Chrome의 계산값과 모바일의 배치에 사용한 사방 값, CSS 교체 전후의 선택 결과를 대조한다.
X19의 [선택 규칙 비교](../plan/x19-css-rules.md)는 일치한 선택자와 선언 우선순위, 최종 계산값을 CSS 교체 전후로 대조한다.
X16·R01의 [여섯 빌드 반복 실행](../plan/x16-html-matrix.md)은 동일한 예제와 검사기의 다섯 단계 및 플랫폼별 역할을 검사한 뒤에만 종합 결과를 기록한다.
X16·R01의 [아홉 요소 입력 비교](../plan/x16-html-flow.md)는 프로덕션 빌드의 웹 DOM, 가상 기기의 OS 입력과 표시 상태를 단계별로 검증한다.
U13의 [외부 링크](../plan/u13-external.md)는 허용 주소, 거절과 취소, OS 전환 및 로컬 서버 수신을 분리해서 확인한다.
U10의 [화면 제목](../plan/u10-title.md)은 이동·교체·복귀한 화면과 웹·모바일 접근성 제목을 대조한다.
U10·U13의 [앱으로 들어오는 링크](../plan/u13-incoming.md)는 웹 새로고침과 모바일 OS 시작·재진입의 경로, 중복, 미등록과 뒤로 가기를 비교한다.
U13의 [iOS 가장자리 비교](../plan/u13-ios-back.md)는 화면 중앙과 가장자리, 길이와 활성 상태에 따른 이동 결과를 대조한다.
U10·U13의 [Android 뒤로 가기 비교](../plan/u13-android-back.md)는 활성 버튼 하나의 처리와 루트의 OS 기본 이동을 실제 키로 대조한다.
U08 [다른 요소를 가리키는 이름](../plan/u08-labelled-by.md)은 같은 제출의 ID 참조 순서와 이름 변경·제거·복구를 Chrome, Android와 iOS에서 대조한다.

U08 [컨트롤의 빈 이름](../plan/u08-control-names.md)은 링크·그림·입력기의 이름을 속성 변경 단계별로 Chrome과 두 모바일에서 비교한다.

U08·X16의 [모바일 목록 비교](../plan/u08-accessible-lists.md)는 저장과 초기화 전후의 목록·행과 기존 컨트롤의 노출을 확인한다.
U08·X16의 [Android 접근성 링크 비교](../plan/u08-android-inline-link.md)는 OS가 돌려주는 텍스트 범위와 그 범위를 통한 실제 활성화를 확인한다.
R03·C15의 [변경 원자성 대조](../plan/document-change-journal.md)는 전체 사본을 쓰는 기존 계산과 변경 전후 상태·번호·오류를 대조한다.
C15의 [긴 문서 초기화 비교](../plan/initial-document-index.md)는 문서 변경 묶음과 문자열 한도를 지키면서 긴 문단의 20초 제한과 색인 동등성을 확인한다.

## 시나리오 카탈로그

첫 적합성 시나리오의 필드와 제안 목록은 [0009 적합성 시나리오 카탈로그](0009-conformance-scenarios.md)에 둔다. 첫 일곱 제안 중 [혼합 자식과 동기 조회](internal/evidence/s08-ui-2026-12-28/README.md)는 세 플랫폼에서 실행했고 [위치 지정 진단](internal/evidence/s08-css-diagnostic-2026-12-28/README.md)은 세 플랫폼 대상의 개발 명령으로 확인했다. 개별 판정으로 공개 API의 지원 상태를 바꾸지 않는다. 플랫폼별 실행 근거가 갖춰지면 결과를 분리해 기록하고, `지원` 표기는 이 문서의 조건과 구현 상태 대장에 따라 별도로 판정한다.

## 적합성의 최소 단위

- **화면:** 텍스트 내용, 노드 순서, 크기·위치, 이미지 실패 표시와 접근성 이름을 확인한다. 웹과 모바일의 폰트 픽셀 차이는 별도로 기록한다.
- **입력:** 터치·키보드·보조 기술 활성화가 해당 이벤트를 내고, 제거된 핸들러가 다시 호출되지 않는지 확인한다.
- **비동기:** JS 호출, 호스트 콜백, 마이크로태스크, 커밋과 화면 표시의 순서를 구분한다.
- **수명:** 회전·백그라운드 복귀·표면 재생성 뒤 노드·콜백·GPU 자원이 일관된지 확인한다.
- **진단:** 미지원 태그·속성·CSS·API의 위치와 이유를 개발자가 알 수 있다.

## 미정

시각적 허용 오차, 브라우저 기본 스타일과의 차이 허용치, 공개 명세·번들의 정식 버전 정책, 플랫폼별 최소 OS 버전은 첫 실기기 수직 구현 전에 정한다. 내부 인터페이스의 미출시 숫자 버전은 [내부 계약 버전 규칙](internal/README.md)에 따른다. 이 값이 없으면 `100% 웹 호환` 또는 `성능 우위`를 주장하지 않는다.

X18 [사전 빌드 개발 호스트](../plan/x18-preview-host.md)는 모바일 두 환경에서 같은 바이너리를 재사용하고 개발 URL의 대상과 세대, 무결성, 입력과 전체 리로드, 빌드·실행 오류와 종료 후 자원 수명을 비교한다.

X17 [Svelte 스토어와 링크](../plan/x17-svelte-router.md)는 같은 방문 기록의 구독 수명과 경로·검색·조각, 실제 앵커 입력, 시스템 뒤로 가기, 딥링크와 방문 키를 대조한다.

X17 [React Router 연결](../plan/x17-react-router.md)은 외부 라우터의 기록 소유권, 로컬 데이터 로더와 쿼리, OS 링크와 뒤로 가기, 종료 후 수신자 수명을 두 번들러와 세 환경에서 비교한다.

X17 [Vue Router 연결](../plan/x17-vue-router.md)은 기존 라우터의 메모리·웹 기록과 첫 위치, 선택된 중첩 경로, OS 입력, 거부와 종료 후 구독 수명을 검사한다.

X17 [TanStack Router 연결](../plan/x17-tanstack-router.md)은 기록과 로더, 중첩 경로와 검색, 명시적 사전 로드, 앵커 입력과 시스템 복귀, ReactDOM 의존과 번들 모듈을 구분해 검사한다.

J14 [플랫폼 상태 구독](../plan/j14-platform-state.md)은 최초 읽기와 등록 해제, 브라우저 가시성, OS가 확보한 안전 영역과 앱 표면의 실제 위치, 키보드·앱 전환 순서를 비교한다.

U06 [iOS 입력기 화면](../plan/u06-keyboard-screen.md)은 키를 보내기 전부터 한 줄 입력의 포커스, 화면과 입력기 키의 동작을 따로 확인한다.

U06 [Enter 키 표시](../plan/u06-enter-key.md)는 입력 모드와 독립적인 표시 힌트의 변경·제거와 편집기 속성을 비교한다.

U06 [한 줄 입력의 키보드 힌트](../plan/u06-input-mode.md)는 값 형식과 키보드 요청을 구별하고 같은 입력란의 전환·제거·편집을 대조한다.

J14·U06 [키보드 표시 뒤 편집기 수명](../plan/j14-platform-state.md#키보드-표시-뒤-편집기-수명)은 컨트롤을 아직 읽을 수 없는 경우와 빈 배열, 실패를 구분하고 같은 입력란에 73을 입력한 뒤 JS와 OS 양쪽의 값과 키보드 상태를 확인한다.

X08 [문서 앱 모듈 계약 비교](../plan/x08-module-bindings.md)는 기본 모듈과 확장의 등록, 생성한 선언과 호출, 변경 전후의 빌드 거부를 대조한다.

X08·J15 [C++ 확장 모듈](../plan/j15-native-module.md)은 바인딩과 바이너리 일치, 작업 스레드와 JS 전달, 취소와 회수, 플랫폼별 구현과 웹 미지원 판정을 비교한다.

J14 [카메라 권한과 촉각 버튼](../plan/j14-platform-actions.md)은 등록 여부별 설치 파일, 실제 버튼 탭과 OS 응답, 비활성·해제·거절·복귀 경로를 대조한다.

C02·C18·C22 [로컬 PNG 배경](../plan/c02-background-png.md)은 같은 2×2 원본에서 웹 참조와 두 모바일 그래프의 자원 연결 및 변경 단위를 검사한다. 고유 크기, 반복·위치와 반투명 합성의 독립 기준은 Chrome의 픽셀이다. 그래프 생성과 GPU의 실제 픽셀은 따로 판정한다.

C02 [정적 JS와 전역 CSS](../plan/c02-js-style.md)는 실제 모듈 연결의 순서와 첫 원본 위치를 검사한다. 같은 선언이 충돌하는 세 파일을 직접 연결한 Chrome 화면과 두 웹 빌드의 색·좌표·크기를 대조한다. 모바일은 두 대상의 파일별 해시와 참조 순서를 확인한다. [비교 결과](internal/evidence/c02-js-style-2026-12-30/README.md)는 모바일 화면, CSS Modules와 동적 스타일의 적합성까지 보장하지 않는다.

C02 [CSS Modules의 기본 객체와 이름별 내보내기](../plan/c02-style-modules.md)는 두 파일의 같은 키를 별도 요소에 적용한다. 한 파일의 여백만 고쳐 두 번째 요소의 위치와 크기·색이 유지되는지, [서명 묶음](internal/evidence/c02-style-modules-2026-12-30/README.md)에 해당 CSS 본문만 포함되는지 확인한다.

X01·C02 [로컬 스타일 가져오기](../plan/x01-style-import.md)는 파일별 해시와 참조 순서, 웹 요청과 검증한 모바일 객체, 중첩 규칙의 안쪽 여백과 지연 모듈 실행 횟수를 대조한다. [서명한 업데이트와 복구](../plan/x01-style-import.md#서명한-업데이트와-복구)는 기준과 같은 JS·부모 스타일을 재사용하고 객체 하나로 화면이 바뀌는지 확인한다. [단일 파일의 외부 자원 검사](../plan/x01-style-import.md#단일-파일의-외부-자원-검사)도 병행한다.

J06 [모바일 HTTPS 전송](../plan/j06-mobile-tls.md)은 공개 의존성 메타데이터, 잠금 파일, 자체 서명한 로컬 서버의 TLS 연결과 HTTP 요청 수, 웹과 모바일 화면을 대조한다.

J07 [메모리 본문과 폼 크기](../plan/j07-body-budget.md)는 조각·항목과 바이트 한도, UTF-8과 줄바꿈, 반복자 종료, 변경 실패 뒤 폼 보존과 전송 한도 분리를 대조한다.

J07 [사용자가 선택한 파일](../plan/j07-file-picker.md)은 OS 선택과 취소, 바이트와 크기 대조, 권한 수명과 폼 왕복을 검사한다.

J07 [모바일 세션의 본문 합계](../plan/j07-session-bodies.md)는 여러 고정 본문·폼·수신과 복제 조각의 합계, 경계 실패와 재사용을 검사한다.

X10 [세 프레임워크의 JS 호스트 통합](../plan/x10-integrated-host.md)은 18개 앱에서 사용자 입력, 비동기 순서, 통신·취소와 설정, 실제 앱 전환 후의 복원을 검사한다.

X10의 Vite 내장 모듈 이름은 [원본 위치 대조](../plan/x10-integrated-host.md#vite의-내장-모듈-원본-위치)에 따라 두 출력에 같은 경로를 사용한다.

S11 [문서 앱 회전과 백그라운드 복귀](../plan/s11-document-rotation.md)는 OS 입력과 실제 화면의 방향, JS 상태, 프로세스, 세대 및 노드 ID를 대조한다.

S10·U09 [안전 영역과 반응형 카운터](../plan/s11-document-rotation.md#안전-영역과-반응형-카운터)는 휴대폰 회전 시 앱 좌표, DPR, 안전 영역과 실제 제출 상자를 비교하고 Chrome에서 599·600px 경계를 확인한다.

S11·U08 [이전 접근성 동작](../plan/s11-accessibility-lifetime.md)은 타이머로 교체한 노드의 이전·현재 iOS 접근성 객체를 각각 호출해 반환값과 새 버튼·링크의 JS 누계를 확인한다.

S06·S10 [같은 카운터의 단일 번들과 CSS](../plan/s10-css-counter.md)는 실제 개발 세션에서 Chrome DOM의 계산값과 모바일 제출 장면, 제한된 동기 문서 조회와 비활성 입력을 대조한다.

J11 [문서의 자식 컬렉션과 검색](../plan/j11-dom-collections.md)은 혼합 자식 순서와 목록의 실시간 변경·객체 정체성·검색·오류를 Chrome과 두 모바일 앱에서 비교한다.

J11·R01 [사용자 데이터 속성](../plan/j11-data-attributes.md)은 이름 변환과 열거, 반영, 잘못된 입력과 프레임워크 소유 범위를 비교한다.

J11 [class 속성과 토큰 목록](../plan/j11-class-list.md)은 원문과 토큰, 동기화, 순서·변환·오류 뒤 상태를 비교한다.

J10 [textContent 대입](../plan/j10-text-content.md)은 자식의 원자적 교체, nullable 문자열, 입력 변환 재진입과 모바일 묶음·예약 한도를 검증한다.

J11 [Stylo를 통한 앱 문서 검색](../plan/j11-selectors.md)은 조회 루트·선택자·결과 순서·정적 목록·오류를 Chrome과 두 모바일에서 대조한다.

X07 [새 입력 파일의 첫 변경](../plan/x07-watch-initial-sample.md)은 생성 통지와 첫 파일 상태 확인의 순서가 바뀔 때 마지막 변경이 유지되는지 검사한다.

X07 [macOS 개발 입력 감지](../plan/x07-macos-watch.md)는 파일 알림 지연 추적과 알림 차단 아래 CSS·PNG·JS 재빌드와 실패 복구를 검사한다.

J11 [제출한 장면의 위치와 계산 스타일](../plan/j11-layout-read.md)은 상태 변경 전후 같은 계산 스타일 객체와 두 사각형을 대조하고 모바일의 제출 전 조회를 구분한다.

J12 [사용자 정의 이벤트와 취소](../plan/j12-custom-event.md)는 detail의 객체 동일성, 초기화 전후의 상태와 부모 전파를 대조한다.

J12 [문서 노드의 이벤트 전파와 리스너 수명](../plan/j12-dom-events.md)은 기준 브라우저와 두 모바일의 전파 순서, 변경·취소·해제 및 실제 V8의 분리 트리 회수를 비교한다.

J12 [제출한 화면에서 선택한 버튼의 click](../plan/j12-button-click.md)은 실제 탭, JS가 만든 이벤트, 비활성·캡처 중단·취소와 기존 어댑터의 호출 횟수를 비교한다.

J12 [중첩 스크롤과 교차 영역](../plan/j12-nested-intersection.md)은 안팎의 잘림, 경계 접촉, 임계 구간과 이동 전후의 좌표를 대조한다.

J12 [제출한 장면의 크기와 뷰포트 교차 관찰](../plan/j12-observers.md)은 같은 앱의 프레임·크기·교차 순서, 해제와 재등록, 장면이 고정된 동안의 요청 수를 대조한다.

S08 [SC-UI-001 혼합 자식과 원자적 거부](../plan/s08-ui.md)는 빈 문서에서의 동기 조회와 두 오류 전후의 트리·변경 번호, 앱에서의 분리된 트리를 대조한다.

S08 [SC-DIAG-001 위치 지정 진단](../plan/s08-css-diagnostic.md)은 원본 선언과 프로필별 지원 차이, 행·열·진단 수와 종료 상태를 대조한다.

S08 [SC-A11Y-001 버튼 이름과 단일 실행](../plan/s08-button-name.md)은 브라우저 접근성 트리와 키보드, 두 모바일의 플랫폼 접근성 동작을 구분해 검사한다.

S08 [SC-INPUT-001 터치 중 대상 교체](../plan/s08-touch.md)는 탭을 시작한 화면과 지점을 보존하고 교체·취소 후 잘못 실행한 횟수와 이후 정상 탭을 확인한다.

S08 [웹 입력과 Chrome 프레임 기록](../plan/s08-web-presentation.md)은 입력 전 그리기와 표시 기록을 포인터 대상 및 버튼의 실제 호출 수와 대조한다.

S08 [웹 터치 취소와 중복 종료](../plan/s08-web-terminal.md)는 Chrome이 실제 전달한 클릭과 종료 뒤 콜백에 직접 넣은 시험 입력을 구분한다.

S08 [웹 버튼의 터치 재지정 검사](../plan/s08-web-touch.md)는 실제 Chrome의 교체 중 클릭을 먼저 기록하고 명시적으로 설치한 경우와 해제 후 결과를 구별한다.

S08 [SC-ASYNC-001 입력 처리와 제출](../plan/s08-async.md)은 문서의 동기 조회와 거부, 취소한 작업, 마이크로태스크, 프레임 콜백 및 개발 장면의 변경 번호를 대조한다.

S08 [표준 글꼴과 상속](../plan/s08-standard-font.md)은 브라우저와 표준 글꼴을 맞춘 경우, 다른 이름, 미지정 상태의 계산값과 표면을 별개로 대조한다.

S08 [SC-CSS-001 블록 배치와 불투명 표본](../plan/s08-block.md)은 고정된 Chrome 154 기준 및 두 배율의 장면·표면을 별도로 대조한다.

S08·S11 [SC-LIFE-001 표면 교체와 제출](../plan/s08-surface.md)은 이전 제출 예약의 거부를 장면 번호와 독립적으로 확인하고 Home 복귀 전후 문서와 표본을 대조한다.

S08·X16 [초기 적합성 기록의 일괄 재검사](../plan/s08-catalog.md)는 보관 자료의 무결성과 검사기 재현, 명세 적합 여부를 별도로 판정한다.

C02 [한 파일의 클래스 조합](../plan/c02-style-composes.md)은 고정한 Vite의 CSS Modules에서 선언 순서와 중복을 먼저 읽었다. 실제 출력에서는 클래스 바인딩과 CSS 규칙, 독립 HTML을 기준으로 한 화면을 각각 비교한다.

C02 [선택자 안의 범위](../plan/c02-style-scope.md)는 Vite가 내보내는 로컬 이름과 전역 클래스의 보존을 기준으로 한다. 독립 HTML의 전역 상태 변경 전후를 두 웹 청크 화면과 대조한다.

C02 [다른 CSS 모듈의 조합](../plan/c02-compose-files.md)은 Vite의 키 확장과 독립 화면의 선언 순서를 따로 비교한다. 중복된 의존성은 이름 목록과 파일 적용 횟수를 구분한다.

C02 [로컬 PNG의 URL 표기](../plan/c02-png-urls.md)는 Chrome의 CSSOM 직렬화와 별도 기준 화면을 비교한다. 원문 표기를 보존하는 웹과 참조를 통일하는 두 모바일 그래프를 구분한다.

C02 [지연 청크의 공유 스타일](../plan/c02-shared-styles.md)은 먼저 적용한 CSS와 지연 모듈이 처음 가져오는 CSS를 구분한다. 첫 참조 위치, 화면 전환 뒤의 적용 횟수, 두 모바일 그래프의 소유 청크를 대조한다.

C02 [웹의 지연 스타일](../plan/c02-web-lazy-css.md)은 첫 화면, 응답 대기, 평가 시점, 실패와 재시도에서 CSS와 JS의 순서 및 자원 소유를 비교한다.

C02 [모바일 지연 스타일](../plan/c02-mobile-lazy-css.md)은 지연 청크 소유, V8 평가 이전의 문서 변경, 첫 화면과 반복 클릭, 잘못된 연결과 실패 시 기존 상태 보존을 대조한다.

C02 [로컬 CSS 주소 표기](../plan/c02-import-addresses.md)는 웹 원문과 실제 요청, 중첩한 스타일의 적용 순서와 모바일의 기존 표기별 객체 일치를 대조한다.

C02 [그림과 글꼴의 상대 경로](../plan/c02-asset-paths.md)는 프로젝트 하위 파일을 가리키는 원본 주소, 클릭 전후의 관찰, 웹 출력 경로와 모바일 자원 소유·재사용을 대조한다.

C02 [하위 폴더의 스타일 가져오기](../plan/c02-style-folders.md)는 원본 파일별 상대 참조와 동명 파일의 구분, 진입·지연 시점의 스타일, 모바일 매니페스트와 하위 선언 하나의 변경 전송을 비교한다.
