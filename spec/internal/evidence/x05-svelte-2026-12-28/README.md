# X05 · Svelte 컴파일 결과와 문서 이벤트

2026-12-28 11:05 KST · [비교 계획](../../../../plan/x05-svelte.md) · [API](../../../api/svelte.md) · [모바일 실행기](runners.txt)

[입력](../../../../packages/svelte/fixture/View.svelte)을 Svelte 5.63.0과 Vite 8.3.1로 웹과 모바일에 각각 컴파일했다. [실행 도구](../../../../packages/renderer/fixture/verify.mjs)는 Headless Chrome 159의 실제 버튼 클릭을 포함한 문서 세 개를 뽑아 [세션의 Rust 문서](../../../../packages/renderer/fixture/mobile.mjs)와 대조한다. [Svelte 결과](svelte.txt)와 공통 검사 분리 뒤 다시 실행한 [Vue 결과](vue.txt)를 따로 보관했다.

- Android 37.1 ARM64 16 KiB AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 개발·프로덕션 양쪽에 확인 0→1, 조건부 p, 편집값, 비활성 해제, c 항목 동일성과 c,d,a 순서를 대조했다. 변경은 세 묶음이며 처리기만 바꿀 때는 명령을 추가하지 않았다. 해제 후 입력을 무시하고 1048577자 변경이 거절될 때 이전 문서를 유지했다. 브라우저에서 분리된 참조를 클릭하면 Svelte에서는 새 호출이 없었고 Vue에서는 한 번 더 호출했다.
- [검사 결과 발췌](tests.txt)는 Node 24.20.0에서 122개, 프로덕션에서 34개가 통과했다. 첫 전체 검사에서 서버용 렌더러가 선택돼 실패했다. [단위 검사](../../../../packages/svelte/test/document.test.mjs)에서 어댑터를 읽기 전에 svelte-custom-renderer 조건을 설정하고 두 모드를 다시 실행했다. 공통 비교 도구를 분리할 때 빠진 Vue assert 가져오기도 복원해 재실행했다.
- 모바일 입력은 세션 dispatch다. OS 터치, 실제 기기와 픽셀은 다루지 않았다. iOS 링크 시 최소 대상 18.0보다 높은 26.2로 빌드된 의존 객체 경고가 있었다.

```sh
bun install --frozen-lockfile --ignore-scripts
node --test packages/svelte/test/*.test.mjs
bash spikes/js-compat/build-engine.sh "$BIN" "$CARGO_TARGET_DIR"
node packages/svelte/fixture/verify.mjs "$BIN" "$SPINON_SIM_DEVICE_SET" "$SIM_ID" "$AVD_SERIAL"
node packages/vue/fixture/verify.mjs "$BIN" "$SPINON_SIM_DEVICE_SET" "$SIM_ID" "$AVD_SERIAL"
```
