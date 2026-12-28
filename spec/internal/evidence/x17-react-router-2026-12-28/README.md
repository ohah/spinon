# X17 · React Router와 모바일 앱

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/x17-react-router.md) · [API](../../../api/router.md#react-router-연결) · [예제](../../../../packages/cli/examples/incoming-react-router/App.jsx) · [검사기](../../../../packages/cli/scripts/check-incoming.mjs)

Node 24.20.0, React 19.2.8과 react-router 7.18.4의 RouterProvider를 사용했다. CLI의 고정된 개발 의존성을 시험 프로젝트의 node_modules에 연결했다. Vite 8.3.1과 Rspack 2.2.7이 만든 각 JS와 맵, 문서의 SHA-256을 확인하고 맵에 react-router가 있는지, react-dom은 웹에만 있는지 확인했다. 각 JSON의 입력 결과와 같은 이름의 PNG를 보관했다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-incoming.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" react-router
done
node --test packages/cli/test/react-router.test.mjs packages/router/test/*.test.mjs
```

|대상|Vite|Rspack|실제 입력과 결과|
|---|---|---|---|
|Chrome 159|[직접 진입](vite/web-direct.json) · [복원](vite/web-return.json)|[새로고침](rspack/web-reload.json) · [목록](rspack/web-link.json)|탭 조건이 comments인 상세 42, 중복 검색 조건 1과 2인 목록, 뒤로 이동 후 같은 브라우저 상태|
|Android 37.1 ARM64 AVD|[링크](vite/android-link.json) · [콜드](vite/android-cold.json)|[중복](rspack/android-repeat.json) · [뒤로](rspack/android-back.json)|실제 탭과 시스템 뒤로 가기, 종료 뒤 OS 주소 열기, 실행 중 반복과 백그라운드 복귀|
|iOS 26.2 ARM64 시뮬레이터|[뒤로](vite/ios-back.json) · [미등록](vite/ios-unknown.json)|[부적합](rspack/ios-invalid.json) · [복귀](rspack/ios-final.json)|앵커와 OS 주소 열기, 왼쪽 가장자리 입력, 상위 경로 우회 입력 거절과 원래 상세 복원|

웹 4단계와 모바일 각 11단계를 두 번들러에서 실행했다. 실제 경로 매개변수와 request.url, request.signal, request.method를 검사하는 로컬 로더가 성공해야 제목이 보인다. 모바일에서 첫 로더와 콜드 링크가 겹치면 초기 홈의 렌더링 여부에 따라 상세의 방문 번호가 달라질 수 있다. 같은 실행에서 목록을 두 번 수신한 뒤 키가 유지되고 한 번의 뒤로 가기로 이전 상세 키가 복원되는지를 판정한다.

별도 [Node 검사](../../../../packages/cli/test/react-router.test.mjs)에서는 대기 중 추가 링크를 받은 경우와 종료, 외부 state 거절, 방문 교체, 로더 오류 기록과 복귀, 웹 링크의 예외를 확인했다. TypeScript 5.9.3에서 실제 createMemoryRouter 반환값을 어댑터에 넘기는 예제를 strict와 skipLibCheck로 검사했다. 네트워크 로더, 서버 기능과 실기기 결과는 포함하지 않는다.
