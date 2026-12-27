# J05 취소 신호 비교 계획

[DOM 표준의 취소 모델](https://dom.spec.whatwg.org/#aborting-ongoing-activities)과 Chrome 159를 기준으로 [공통 입력](../spikes/js-compat/abort.js)을 모바일 두 세션에 실행한다. 같은 취소 사유 객체, 최초 호출 우선, 기본 예외, throwIfAborted, AbortSignal.any의 중복·중첩·이미 취소된 신호·중간 재진입, 모든 파생 신호가 원본 이벤트 전에 취소되는지를 비교한다. 리스너 중복·제거·once·객체·onabort·실행 도중 변경·다른 신호에 의한 제거와 전파 중단도 포함한다.

timeout(0)은 마이크로태스크 뒤에 실행하고 최초 사유와 TimeoutError를 확인한다. 모바일에서는 J02의 보류 중에 만료된 신호가 복귀 때 한 번만 취소되는지, 예약 번호로 일반 타이머처럼 삭제할 수 없는지, 세션 종료 뒤 남지 않는지를 따로 검사한다. 실제 플랫폼의 활성 시간, 네트워크 취소나 노드 이벤트 전파, DOM 전체의 호환성을 판정하지 않는다.
