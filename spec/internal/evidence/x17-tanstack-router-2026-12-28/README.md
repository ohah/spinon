# X17 · TanStack Router의 메모리 기록과 중첩 로더

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/x17-tanstack-router.md) · [API와 제한](../../../api/router.md#tanstack-router-연결) · [앱](../../../../packages/cli/examples/incoming-tanstack-router/App.jsx)

Node 24.20.0, React 19.2.8과 [고정한 의존성](../../../../packages/cli/package.json)을 사용한다. [검사기](../../../../packages/cli/scripts/check-incoming.mjs)는 Vite 8.3.1과 Rspack 2.2.7의 각 파일 SHA-256과 맵에서 @tanstack/react-router, router-core와 history를 확인한다. ReactDOM은 웹에만 있다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-incoming.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" tanstack-router
done
node --test packages/cli/test/tanstack-router.test.mjs packages/router/test/*.test.mjs
```

|대상|Vite|Rspack|비교 기준|
|---|---|---|---|
|Chrome 159|[직접 진입](vite/web-direct.json) · [뒤로](vite/web-return.json)|[새로고침](rspack/web-reload.json) · [앵커](rspack/web-link.json)|상세 42 → 목록 → 상세 42와 같은 history.state, 중복 q와 조각|
|Android 37.1 ARM64 AVD|[첫 진입](vite/android-normal.json) · [콜드](vite/android-cold.json)|[중복](rspack/android-repeat.json) · [뒤로](rspack/android-back.json)|로컬 로더의 제목, 시스템 뒤로 가기와 방문 키, OS 링크의 추가와 교체|
|iOS 26.2 ARM64 시뮬레이터|[가장자리 입력](vite/ios-back.json) · [복귀](vite/ios-restored.json)|[미등록](rspack/ios-unknown.json) · [최종](rspack/ios-final.json)|앱 복귀와 미등록·상위 경로 거절 뒤 상세의 방문 키 유지|

웹 4단계와 각 모바일 11단계의 JSON 및 같은 이름의 PNG를 기록했다. 콜드 링크 도착과 첫 홈 게시의 순서에 따라 첫 상세의 방문 번호가 1 또는 2였다. 한 실행에서 상세 → 목록 → 같은 목록 → 시스템 뒤로의 마지막 키를 처음 상세와 비교했다.

첫 Vite Android 빌드는 [앱 트리](initial/android-normal.json)에 제목이 없고 [화면](initial/android-normal.png)이 검었다. [JS 예외](initial/error.txt)는 router-core의 모바일에서도 실행되는 개발 도구 등록에서 발생했다. 고정한 ESM에서 해당 구문을 제외한 뒤 검사했다. TanStack의 기본 검색 조건 직렬화는 중복 키를 배열로 인코딩하므로 두 환경에서 같은 변환을 사용했다.

[Node 시험](../../../../packages/cli/test/tanstack-router.test.mjs) 7개로 사전 로드, 필터링한 앵커 입력, 오류 복귀, 지연된 결과 폐기, 기록 소유권, 직렬화와 ESM 변조 거절을 확인했다. TypeScript 5.9.3에서 실제 createRouter의 반환값을 넘기는 예제도 strict와 skipLibCheck로 검사했다. 실기기, 자동 스크롤 복원과 프리패치, DOM 전용 컴포넌트는 범위 밖이다.
