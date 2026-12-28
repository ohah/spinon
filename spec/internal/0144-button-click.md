# 0144 · 제출한 문서의 버튼 활성화와 click

2026-12-28 · 0.1.0-draft · J12 일부 · [계획](../../plan/j12-button-click.md) · [실행 기록](evidence/j12-button-click-2026-12-28/README.md) · [리스너 호출 순서](0143-dom-events.md)

## 입력 경계

[세션](../../crates/spinon-runtime/src/session/actor.rs)은 제출한 화면에서 선택한 대상을 처리할 때 현재 문서·변경 번호와 렌더러의 소유권 및 활성 여부를 검사한다. 거부한 대상에는 콜백도 이벤트도 보내지 않는다. 승인한 대상만 [V8 내부 함수](../../native/v8/src/spinon_v8.cc)로 호출한다. 기존 숫자 ID 전송, 입력 문자열, 뷰포트와 JS의 dispatchEvent는 이 함수를 호출하지 않는다. 작업을 설치한 문서 앱에서만 사용하며 V8 세션 종료 시 함수 참조를 해제한다.

[버튼 확인](../../native/v8/src/spinon_dom_events.inc) 뒤 해당 버튼에 bubbles, cancelable, composed와 isTrusted가 참인 Event를 보낸다. isTrusted는 내부 경로가 승인한 입력을 뜻한다. 접근성 API와 가상 기기에서 합성한 플랫폼 입력도 포함하므로 사람의 물리 입력이나 권한 부여를 증명하지 않는다. 링크는 이전 어댑터 경로를 유지한다.

## 콜백

[전파 함수](../../native/v8/src/spinon_abort_facade.inc)는 대상의 비캡처 리스너 뒤에 어댑터를 한 번 호출한다. 문서 캡처에서 전파를 멈추거나 대상 리스너가 즉시 중단을 요청하면 호출하지 않는다. 대상의 preventDefault는 defaultPrevented에 기록한다. 어댑터는 기존 숫자 ID를 받고, 어댑터 오류는 실행 결과로 전달한다. JS로 다시 보낸 이벤트는 신뢰를 잃으며 이 콜백을 실행하지 않는다.

검증한 조합은 React 프로덕션 버튼 본체의 탭과 iOS의 직접 accessibilityActivate 호출이다. 임의 자손에 대한 재지정, 등록 순서에 따른 React 위임 처리 전체, 공개 이벤트 인자, 링크 탐색 취소, 포인터·마우스 세부 값, 키보드와 보조 기술은 아직 다루지 않는다.
