# X04 · Vue로 변경한 문서와 이벤트

2026-12-28 10:58 KST · [계획](../../../../plan/x04-vue.md) · [범위](../../../api/vue.md)

[같은 소스](../../../../packages/vue/fixture/view.html)를 Vue 3.5.48 컴파일러와 Vite 8.3.1로 개발·프로덕션 각각 빌드했다. [비교 실행](../../../../packages/vue/fixture/verify.mjs)은 agent-browser로 Headless Chrome 159에서 버튼을 클릭하고, 이때의 문서 세 개를 [모바일 검사](../../../../packages/vue/fixture/mobile.mjs)의 기준으로 전달한다. [비교 원문](trace.txt) · [실행기 해시](runners.txt) · [단위·회귀 검사 발췌](tests.txt)

- 초기 확인 0, 비활성 해제와 목록 c,d,a, 클릭 후 확인 1 순서로 아홉 요소와 혼합 텍스트, 속성, 입력값, 유지한 li 객체 동일성을 대조했다. 입력값은 브라우저의 value와 호스트가 받은 문자열을 읽는다. 설정·반응형 갱신·클릭에서 총 세 묶음을 보냈다. 함수만 바꾸면 번호가 그대로였다. 해제 뒤 잘못된 ID로 들어온 입력과 1048577자 문서 변경을 각각 거부했다.
- 초기 비교 중 속성을 변환하기 전에 읽는 결함을 수정했다. 브라우저 도구가 속성 키를 정렬해 반환하므로 양쪽을 같은 키 순서로 기록했다. 브라우저에서 분리된 버튼 참조를 직접 클릭했을 때 교체한 함수가 한 번 더 호출됐다. 모바일에서 분리된 노드 번호는 폐기했다. 이 차이를 별도 검사로 고정했다.
- Node 24.20.0에서 JS 116건과 프로덕션 28건을 통과했다. 빈 문자열 disabled 처리 보완 후 Vue 6건씩과 모바일 네 조합을 다시 검사했다. Android 37.1 ARM64 16 KiB AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 V8의 실제 문서와 노드 dispatch를 사용했다. iOS 의존 객체 일부가 최소 대상 18.0보다 높은 26.2로 빌드됐다는 링크 경고가 있었다. OS 터치·GPU 픽셀과 물리 기기는 검증하지 않았다.

```sh
bun install --frozen-lockfile --ignore-scripts
node --test packages/vue/test/*.test.mjs packages/react/test/*.test.mjs
bash spikes/js-compat/build-engine.sh "$BIN" "$CARGO_TARGET_DIR"
node packages/vue/fixture/verify.mjs "$BIN" "$SPINON_SIM_DEVICE_SET" "$SIM_ID" "$AVD_SERIAL"
```
