# X17 · Vue Router의 기록과 앱 링크

2026-12-28 · 0.1.0-draft · [기존 라우터 연결](../spec/0006-routing.md#기존-라우터-연결)

- Vue 3.5.48과 Vue Router 4.6.5를 사용한다. 모바일은 [메모리 기록](https://router.vuejs.org/guide/essentials/history-mode.html#Memory-Mode)에서 초기 위치를 직접 설정하고 웹은 브라우저의 실제 위치를 읽는다. 기존 라우터가 경로·검색·조각과 기록을 맡는다. 별도 앱 스택 없이 이전 화면 유무와 방문 식별자를 보존한다.
- 고정 경로에서 동적 매개변수와 중첩 route 일치 결과를 확인한다. 같은 주소 반복, 뒤로 가기, 대기 중 마지막 수신, 실행 중 앱 링크, 구독 해제와 [내비게이션 실패](https://router.vuejs.org/guide/advanced/navigation-failures.html) 뒤의 기록을 검사한다. CLI의 단일 파일 script setup에서 직접 연결하며 네이티브 번들에 runtime-dom을 넣지 않는다.
- Node 24.20.0, Vite 8.3.1과 Rspack 2.2.7의 Chrome 159·Android 37.1 ARM64 AVD·iOS 26.2 시뮬레이터에서 웹 4단계와 모바일 각 11단계를 반복한다. 첫 화면, 새로고침, 링크의 중복 검색 조건과 조각, 시스템 뒤로 가기, 종료 뒤 딥링크, 앱 복귀, 미등록·인코딩 거부와 원래 키 복원을 대조한다. 외부 주소, 서버 렌더링, 실기기와 브라우저 스크롤 복원은 별도다.
