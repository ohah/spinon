# U02 · 사용자 속성 변경과 스타일 계산

2026-12-28 · 0.1.0-draft · [입력과 사전 수식](../../../../plan/u02-dynamic-style.md) · [문서 어댑터](../../../api/cli.md#앱-상태와-css-변수) · [스타일](../../../../packages/cli/examples/cascade/App.css)

## 관찰

Node 24.20.0과 Bun 1.4.2에서 Vite 8.3.1과 Rspack 2.2.7의 개발 모드를 실행했다. 각 번들러에서 HeadlessChrome 159의 360×640, Android 17 ARM64 AVD(배율 2.625), iOS 26.2 Simulator(배율 3)를 비교했다. 브라우저는 실제 DOM과 마우스, 모바일은 CLI에서 읽은 GPU 제출 장면과 OS의 버튼 영역을 누른 결과다. 폴더별 build.json에는 원본과 개발 산출물 해시를, 단계별 JSON과 PNG에는 화면과 트리를 남겼다.

| 입력 | 스타일 값 전달 | 검사 결과 |
| --- | --- | --- |
| [React 19.2.8](../../../../packages/cli/examples/cascade/App.jsx) | 부모 style 객체 | [240개 상자와 색 150점](react/results.json) |
| [Vue 3.5.48](../../../../packages/cli/examples/cascade/App.vue) | 부모 :style 객체 | [240개 상자와 색 150점](vue/results.json) |
| [Svelte 5.63.0](../../../../packages/cli/examples/cascade/App.svelte) | 부모·대상·자식에 변수 하나씩 | [240개 상자와 색 150점](svelte/results.json) |

- [초기](react/vite/web/stage-0.json) 부모 폭의 절반 160에 1rem을 더해 176이다. [변수 설정](vue/rspack/ios/stage-1.json)에서 2em이 40이 되어 200이다. CSS만 교체하면 상태와 200을 유지한다. [변수 제거](svelte/vite/android/stage-3.json)에서 새 대체값 1.5rem으로 184가 된다. 다시 설정하면 200으로 돌아온다.
- 첫 레이어 ID의 80px보다 나중 레이어의 클래스 너비가 우선한다. 같은 레이어에서 ID의 배경색이 자식 결합자와 :where보다 우선한다. 앞선 형제의 클래스가 바뀌면 두 중요 선언 중 앞 레이어의 낮은 명시도가 이긴다. 상속한 20px 글꼴의 0.5em인 왼쪽 패딩은 10이다. 대소문자가 다른 --Delta는 순환 변수의 중첩 대체값으로 자식 높이를 24에서 32로 바꾼다. 컨테이너 밖 형제의 너비와 배경은 고정이다.
- 18개 앱과 90단계에서 수식과 브라우저, 모바일의 상자 좌표와 크기 차이는 0이었다. 지정한 색 450점의 채널 차이도 0이었다. 같은 앱의 새 제출을 확인했다. 특정 하위 트리만 다시 계산했다는 판단, 실기기 최종 표시, 넓은 CSSOM 호환성은 포함하지 않는다.

## 실패와 대조

1. 수정 전 [Android Vite](before/android/stage-1-failure.json)는 첫 탭에서 렌더러가 style을 거부했다. [해당 단계](before/android/stage-1.png)를 남겼다. [공용 렌더러](../../../../packages/renderer/src/document.mjs)에 검증과 제거를 추가했다. 잘못된 값과 추가 선언은 거부하고 기존 높이, 같은 값 재설정, 변수 일부와 전체 제거를 [React](../../../../packages/react/test/document.test.mjs), [Vue](../../../../packages/vue/test/document.test.mjs), [Svelte](../../../../packages/svelte/test/document.test.mjs)에서 검사했다.
2. [첫 색 검사](before/overlap.json)는 부모의 가운데가 자식에 가려져 부모 배경과 146 차이가 났다. 중앙은 보이는 색을, 가리지 않은 오른쪽 지점은 부모 배경을 확인했다.
3. Vue의 버튼 문구 변경에서 마지막 텍스트 ID가 변해 최초 검사가 실패했다. [웹](before/vue-web/stage-1.json), [Android](before/vue-android/stage-1.json), [iOS](before/vue-ios/stage-1.json)에서 공통이었다. 버튼은 유지하고 문구가 바뀔 때 텍스트만 교체하는지 다시 검증했다. CSS 교체에서는 이전 ID를 모두 유지한다.

## 재현

[실행기](../../../../packages/cli/scripts/check-css-counter.mjs)에 빈 출력 경로, 번들러, 플랫폼, 기기 ID, idb 소켓, cascade 순으로 전달한다. React는 여기서 끝내고 Vue·Svelte는 마지막에 vue 또는 svelte를 붙인다. 검사는 각 단계를 대조하고 여섯 앱의 번들 해시를 다시 만든다. 저장한 자료만 볼 때는 검사기 명령의 끝에 `--records-only`를 붙인다.

```sh
node packages/cli/scripts/check-css-counter.mjs "$OUT/vite/ios" vite ios "$SIM" "$IDB_SOCKET" cascade vue
node packages/cli/scripts/grid/verify-cascade.mjs spec/internal/evidence/u02-dynamic-style-2026-12-28/vue
```
