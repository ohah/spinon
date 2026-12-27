# J02 세션 진단 비교 계획

[HTML의 거절 통지](https://html.spec.whatwg.org/multipage/webappapis.html#notify-about-rejected-promises)와 [Console](https://console.spec.whatwg.org/)을 참고한다. [같은 입력](../spikes/js-compat/diagnostics.js)의 Chrome 159 결과는 debug, log, info, warn, error 순서, 인수 객체의 toString 호출 0회, 미처리 거절 unhandled-a, unhandled-b 두 건이다. 즉시 catch, 같은 마이크로태스크 체크포인트 안의 catch와 후속 체인의 catch를 포함한다.

- 양쪽 내장 V8에서 같은 입력으로 변경 전 누락을 확인하고 변경 후 세 번씩 비교한다. 콘솔은 다섯 메서드에 대해 인수 변환, 사용자 getter나 toString 실행을 하지 않는다. 기본 진단에는 호출 종류와 인수 수만 기록하고 원문을 넣지 않는다.
- 한 작업의 마이크로태스크 처리가 끝난 뒤까지 처리되지 않은 거절 수를 기록한다. 다음 작업에서 붙인 처리기는 이전 보고를 취소하지 않는다. DOM 이벤트 발생과 브라우저 task source 전체를 구현하지 않는다.
- 대기 중인 거절은 64개, 콘솔 기록은 읽기 사이에 16개로 제한한다. 한도를 넘으면 관찰하지 못한 건수를 따로 기록한다. JS throw, 타이머, dispatch, 세션 교체, 진단 한 번 회수와 예외 뒤 복구를 확인한다. 콘솔이나 거절만으로 성공한 작업의 반환 상태를 바꾸지 않는다.
