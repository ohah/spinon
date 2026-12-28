# X17 · React Router 방문 기록과 호스트

2026-12-28 · 0.1.0-draft · [기존 라우터](../spec/0006-routing.md#기존-라우터-연결)

- 잠금 파일의 React Router 7.18.4와 React 19.2.8을 사용한다. 모바일은 [createMemoryRouter](https://reactrouter.com/api/data-routers/createMemoryRouter)와 [RouterProvider](https://reactrouter.com/api/data-routers/RouterProvider)의 react-router 진입점을 사용한다. 웹은 같은 화면과 React Router의 브라우저 기록을 사용한다. 앱의 npm 의존성으로 설치하며 모바일 결과에 ReactDOM이 들어오면 실패한다.
- 별도 스택을 만들지 않는다. 주소·키와 이전 화면 가능 여부는 해당 라우터의 위치와 각 방문의 state에서 읽는다. 어댑터가 맡은 고정 경로의 링크, push·replace·뒤로 가기, 같은 주소 재수신과 정리 뒤 수신자 해제를 검사한다. 대기 중 다른 이동, 미등록 주소, 잘못된 경로와 로더 오류를 확인한다. 호스트 수신은 시작·실행 중을 구분한다.
- 기존 Svelte 검사의 웹 4단계와 모바일 각 11단계를 두 번들러에서 반복한다. 각 화면이 실제 로컬 데이터 로더의 Request와 검색 매개변수를 사용하도록 하여 같은 경로 주소를 그대로 표시하는 것으로 통과하지 않도록 한다. 두 번들러의 Android 37.1 AVD, iOS 26.2 시뮬레이터와 Chrome 159에서 브라우저 새로고침, 실제 링크, 시스템 뒤로 가기, 콜드·웜 링크, 중복, 미등록·부적합 경로를 대조한다. 서버 연동·리다이렉트·제출·스크롤 복원, 다른 라우터 제품과 실기기는 별도다.
