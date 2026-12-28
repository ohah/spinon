# X17 · Vue Router의 기록과 링크

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/x17-vue-router.md) · [API](../../../api/router.md#vue-router-연결) · [앱](../../../../packages/cli/examples/incoming-vue-router/App.vue) · [검사기](../../../../packages/cli/scripts/check-incoming.mjs)

Node 24.20.0과 Vue 3.5.48, Vue Router 4.6.5를 사용했다. Vite 8.3.1과 Rspack 2.2.7이 만든 파일의 SHA-256과 맵의 모듈을 확인한다. 두 환경 모두 Vue Router가 있고 웹에서만 @vue/runtime-dom이 있어야 한다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-incoming.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" vue-router
done
node --test packages/cli/test/vue-router.test.mjs packages/router/test/*.test.mjs
```

|대상|Vite|Rspack|관찰|
|---|---|---|---|
|Chrome 159|[직접 진입](vite/web-direct.json) · [복원](vite/web-return.json)|[새로고침](rspack/web-reload.json) · [목록](rspack/web-link.json)|상세 42에서 목록으로 이동하고 브라우저 뒤로 가기로 같은 키를 복원한다. Vue Router가 직전 항목에 추가한 앞으로 갈 주소와 스크롤 원점도 확인한다.|
|Android 37.1 ARM64 AVD|[앵커](vite/android-link.json) · [콜드](vite/android-cold.json)|[중복](rspack/android-repeat.json) · [뒤로](rspack/android-back.json)|앱 링크와 시스템 입력으로 이전 위치에 복귀한다. 동일한 주소를 반복해도 한 번에 돌아온다.|
|iOS 26.2 ARM64 시뮬레이터|[뒤로](vite/ios-back.json) · [미등록](vite/ios-unknown.json)|[부적합](rspack/ios-invalid.json) · [복귀](rspack/ios-final.json)|왼쪽 가장자리에서 스와이프한다. 홈에서 앱 복귀와 미등록·경로 우회 거절 뒤 원래 상세 키를 검사한다.|

두 번들러마다 웹 4단계와 모바일 각 11단계를 비교한다. JSON과 같은 이름의 PNG는 해당 화면이다. [Node 시험](../../../../packages/cli/test/vue-router.test.mjs)은 첫 이동 거절, 가드 중단과 예외, 대기 중 마지막 주소 적용, 종료, ESM 지문이 다를 때 빌드 거절을 확인한다. TypeScript 5.9.3에서 실제 라우터를 전달하는 코드도 strict와 skipLibCheck로 검사했다. 실기기, Vue 앱 플러그인, 스크롤 위치 복원, 다른 버전과 서버 기능은 확인하지 않았다.

## 첫 실패와 재검사

- Android에서 [querySelector 오류](initial/android.txt)가 났다. 고정한 모듈이 document 유무로 브라우저를 판단했다. 두 모바일 빌드에서만 [그 조건을 변환](../../../../packages/cli/src/router-memory.mjs)한다.
- Rspack의 [콜드 시작](initial/rspack-cold.png)에서 [열기 대화상자](initial/rspack-prompt.json)가 남아 [앱 트리](initial/rspack-cold.json)가 비었다. 제거 뒤 다음 Vite 앱을 실행해도 [같은 대화상자](initial/vite-normal.png)가 홈을 가렸다. 축소한 캡처를 보관했다. 첫 탭이 전달되지 않은 정확한 이유는 미확인이다.
- 전용 시뮬레이터에서 대화상자를 취소한 뒤 두 설치 파일을 그대로 사용했다. 앱 이름과 두 버튼, 활성 상태와 위치를 두 번 대조하고 필요할 때 같은 대화상자에 한 번 더 입력한다. Rspack에서 [열기 전](initial/rspack-replay-process-at-open.json)과 [후](initial/rspack-replay-process-after-open.json)의 앱 프로세스와 [상세](initial/rspack-replay-cold.json), Vite의 [상세](initial/vite-replay-cold.json)를 확인했다. 두 경우 모두 iOS 11단계를 통과했다. 표의 결과는 각각 새로 빌드한 실행이다.
