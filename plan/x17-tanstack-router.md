# X17 · TanStack Router의 기록과 로컬 로더

2026-12-28 · 0.1.0-draft · [기존 라우터 연결](../spec/0006-routing.md#기존-라우터-연결)

- React 19.2.8과 @tanstack/react-router 1.172.1, @tanstack/history 1.162.6의 [메모리·브라우저 기록](https://tanstack.com/router/latest/docs/framework/react/guide/history-types)과 실제 중첩 로더를 사용한다. 브라우저용 컴포넌트가 기대하는 [링크와 DOM 동작](https://tanstack.com/router/latest/docs/framework/react/guide/custom-link)을 조사한다. 설치할 때의 ReactDOM 요구와 모바일 출력의 ReactDOM 포함 여부를 각각 판정한다.
- 기록은 TanStack만 바꾼다. 스피논은 완료된 경로와 로더 결과를 구독해 표시한다. 입력은 등록한 앱 경로만 허용한다. 중복 쿼리, 조각, 콜드 시작, 실행 중 수신, 같은 링크 반복과 뒤로 가기에서 주소·화면·키가 맞아야 한다. 프리패치는 주소를 바꾸지 않아야 한다. 로더 오류와 대기 중 연속 수신, 닫기와 해제도 확인한다. DOM에 의존하는 스크롤 복원과 자동 프리패치는 이 연결에서 제외한다.
- Node 24.20.0에서 고정한 패키지로 시험한다. Vite 8.3.1과 Rspack 2.2.7에서 각각 Chrome 159의 직접 진입·새로고침·링크·뒤로와 Android 37.1 ARM64 AVD·iOS 26.2 시뮬레이터 각 11단계를 비교한다. 두 모바일에서 ReactDOM이 번들에 없어야 하며 앵커 입력, 시스템 뒤로·복귀, 상세 42의 매개변수와 검색 조건, 목록의 두 조건, 거절 후 복원 결과가 같아야 한다. 서버와 실기기는 별도다.
