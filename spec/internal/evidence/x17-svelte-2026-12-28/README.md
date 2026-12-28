# X17 · Svelte 컴포넌트의 스토어와 링크

2026-12-28 · 0.1.0-draft · [사전 계획](../../../../plan/x17-svelte-router.md) · [API](../../../api/router.md#svelte-컴포넌트) · [예제](../../../../packages/cli/examples/incoming-svelte/App.svelte) · [검사기](../../../../packages/cli/scripts/check-incoming.mjs)

Node 24.20.0과 Svelte 5.63.0의 프로덕션 빌드를 [Vite 8.3.1](vite/web-build.json)와 [Rspack 2.2.7](rspack/web-build.json)로 각각 실행했다. 각 폴더의 JSON과 같은 이름의 PNG가 한 단계다. 별도의 Chrome 159 세션, Android 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 시뮬레이터를 사용했다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-incoming.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" svelte
done
node --test packages/router/test/*.test.mjs
```

|입력|판정|예시|
|---|---|---|
|Chrome 직접 진입과 새로고침|/feed/42?tab=comments와 같은 history.state 보존|[처음](vite/web-direct.json) · [다시](vite/web-reload.json)|
|실제 앵커 클릭과 브라우저 뒤로 가기|/feed?q=1&q=2#list의 방문 2에서 상세의 방문 1로 복원|[링크](rspack/web-link.json) · [복귀](rspack/web-return.json)|
|앱에서 앵커 탭과 시스템 뒤로 가기|목록에서 홈의 기존 키로 복원|[Android](vite/android-return.json) · [iOS](rspack/ios-return.json)|
|종료 후 OS 주소 수신과 이어지는 링크 두 번|상세에서 이전 버튼 없음, 목록에 한 항목만 추가, 뒤로 가면 원래 상세|[콜드](rspack/android-cold.json) · [웜](vite/ios-warm.json) · [반복](vite/ios-repeat.json)|
|홈 화면에서 미등록 주소, 상위 폴더를 인코딩한 주소|각각 /missing 표시, 뒤로 갈 때마다 상세의 기존 키로 복원|[미등록](vite/android-unknown.json) · [거부](rspack/ios-invalid.json) · [최종](rspack/ios-final.json)|

번들러마다 웹 4단계와 모바일 각 11단계로 52단계를 확인했다. 모바일의 방문 번호는 해당 실행의 첫 조회 순서대로 키에 부여한다. 콜드 시작 시 초기 홈을 거친 상세가 2이고 목록은 3이다. 앱을 새로 시작한 두 실행의 키가 같다는 뜻은 아니다. iOS의 테스트 앱 열기 대화상자는 전용 시뮬레이터에서 해당 앱 이름과 두 버튼을 확인하고 열기를 선택했다.

초기 웹 검사에서 검사 도구에 text=목록을 선택자로 전달해 대기 시간이 초과됐다. 지원하는 --text 옵션으로 바꾸고 경로, 문단 목록과 브라우저 상태까지 확인했다. 스토어 해제·초기 구독 예외·웹 수정 키 예외는 [단위 검사](../../../../packages/router/test/svelte.test.mjs)다. 실기기와 SvelteKit 서버 동작을 확인하지 않았다.
